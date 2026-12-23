//! Structured NeoForge 1.21.1 API dictionary used as the target-side porting reference.
//!
//! This complements the versioned Forge source dictionary. Entries record the
//! target method signature, semantic contract and JavaDoc class page. Signatures
//! intentionally cover the overload used by the converter; callers still need
//! to inspect source call sites where overload resolution is ambiguous.

use serde::Serialize;
use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TargetApiMethod {
    pub minecraft_version: String,
    pub loader: String,
    pub owner: String,
    pub method: String,
    pub signature: String,
    pub category: String,
    pub semantic_contract: String,
    pub documentation_url: String,
    pub legacy_aliases: Vec<String>,
}

#[derive(Debug, Clone, Copy)]
struct Definition {
    owner: &'static str,
    method: &'static str,
    signature: &'static str,
    category: &'static str,
    contract: &'static str,
    docs: &'static str,
    aliases: &'static str,
}

macro_rules! t {
    ($owner:literal, $method:literal, $signature:literal, $category:literal, $contract:literal, $docs:literal, $aliases:literal) => {
        Definition {
            owner: $owner,
            method: $method,
            signature: $signature,
            category: $category,
            contract: $contract,
            docs: $docs,
            aliases: $aliases,
        }
    };
}

const DEFINITIONS: &[Definition] = &[
    // Item lifecycle, interaction, tooltip and durability.
    t!("Item", "use", "InteractionResultHolder<ItemStack> use(Level, Player, InteractionHand)", "item_interaction", "Return both the interaction result and the resulting stack; preserve client prediction and hand selection.", "net/minecraft/world/item/Item.html", "Item#onItemRightClick; ItemFood#onItemRightClick"),
    t!("Item", "useOn", "InteractionResult useOn(UseOnContext)", "item_interaction", "UseOnContext carries level, player, hand, stack, clicked position, face and hit location.", "net/minecraft/world/item/Item.html", "Item#onItemUse"),
    t!("Item", "inventoryTick", "void inventoryTick(ItemStack, Level, Entity, int, boolean)", "item_lifecycle", "Inventory tick is not the dropped ItemEntity tick; preserve slot and selected state.", "net/minecraft/world/item/Item.html", "Item#onUpdate"),
    t!("Item", "finishUsingItem", "ItemStack finishUsingItem(ItemStack, Level, LivingEntity)", "item_lifecycle", "Return the resulting stack; consumption, remainder and effects belong in this hook.", "net/minecraft/world/item/Item.html", "Item#onItemUseFinish; ItemFood#onEaten; Item#onEaten; ItemFood#onFoodEaten; ItemFood#onItemUseFinish"),
    t!("Item", "releaseUsing", "void releaseUsing(ItemStack, Level, LivingEntity, int)", "item_lifecycle", "The final int is remaining use time; preserve charge duration and use-animation timing.", "net/minecraft/world/item/Item.html", "Item#onPlayerStoppedUsing"),
    t!("Item", "onUseTick", "void onUseTick(Level, LivingEntity, ItemStack, int)", "item_lifecycle", "Receives remaining use duration; avoid reversing countdown-based source conditions.", "net/minecraft/world/item/Item.html", "Item#onUsingTick"),
    t!("Item", "hurtEnemy", "boolean hurtEnemy(ItemStack, LivingEntity, LivingEntity)", "combat", "The boolean reports whether the item handled durability/attack behavior; translate attacker and target separately.", "net/minecraft/world/item/Item.html", "Item#hitEntity"),
    t!("Item", "mineBlock", "boolean mineBlock(ItemStack, Level, BlockState, BlockPos, LivingEntity)", "tool", "Preserve block state, position, mining entity and stack damage semantics.", "net/minecraft/world/item/Item.html", "Item#onBlockDestroyed"),
    t!("Item", "interactLivingEntity", "InteractionResult interactLivingEntity(ItemStack, Player, LivingEntity, InteractionHand)", "item_interaction", "Use a typed result and preserve hand, target and client-side prediction.", "net/minecraft/world/item/Item.html", "Item#itemInteractionForEntity"),
    t!("Item", "appendHoverText", "void appendHoverText(ItemStack, Item.TooltipContext, List<Component>, TooltipFlag)", "tooltip", "Build Components, not legacy formatted Strings; preserve tooltip order and flag-dependent content.", "net/minecraft/world/item/Item.html", "Item#addInformation"),
    t!("Item", "getName", "Component getName(ItemStack)", "localization", "Return a stack-sensitive Component; custom names and translation keys remain distinct.", "net/minecraft/world/item/Item.html", "Item#getItemStackDisplayName"),
    t!("Item", "isFoil", "boolean isFoil(ItemStack)", "rendering", "The query is stack-sensitive; constant foil can often use ENCHANTMENT_GLINT_OVERRIDE.", "net/minecraft/world/item/Item.html", "Item#hasEffect"),
    t!("Item", "isBarVisible", "boolean isBarVisible(ItemStack)", "durability", "Controls durability bar visibility independently of width and color.", "net/minecraft/world/item/Item.html", "Item#showDurabilityBar"),
    t!("Item", "getBarWidth", "int getBarWidth(ItemStack)", "durability", "Return the 0-13 bar width; convert legacy normalized remaining-durability fractions.", "net/minecraft/world/item/Item.html", "Item#getDurabilityForDisplay"),
    t!("Item", "getBarColor", "int getBarColor(ItemStack)", "durability", "Return packed RGB color; preserve source hue interpolation.", "net/minecraft/world/item/Item.html", "Item#getRGBDurabilityForDisplay"),
    t!("Item", "getUseAnimation", "UseAnim getUseAnimation(ItemStack)", "item_presentation", "Map legacy EnumAction to UseAnim while retaining stack-dependent animation.", "net/minecraft/world/item/Item.html", "Item#getItemUseAction; ItemFood#getItemUseAction"),
    t!("Item", "getUseDuration", "int getUseDuration(ItemStack, LivingEntity)", "item_presentation", "The target query is stack/entity-sensitive; preserve legacy duration and charge logic.", "net/minecraft/world/item/Item.html", "Item#getMaxItemUseDuration; ItemFood#getMaxItemUseDuration"),
    t!("Item", "getDestroySpeed", "float getDestroySpeed(ItemStack, BlockState)", "tool", "Preserve stack-sensitive mining speed and block-state conditions.", "net/minecraft/world/item/Item.html", "Item#getStrVsBlock"),
    t!("Item", "isCorrectToolForDrops", "boolean isCorrectToolForDrops(ItemStack, BlockState)", "tool", "Translate harvest-level logic to Tool rules and tags rather than a single numeric tier.", "net/minecraft/world/item/Item.html", "Item#canHarvestBlock; Block#getHarvestLevel"),
    t!("Item", "onCraftedBy", "void onCraftedBy(ItemStack, Level, Player)", "item_lifecycle", "Preserve crafting context and item stack initialization.", "net/minecraft/world/item/Item.html", "Item#onCreated"),
    t!("IItemExtension", "getBurnTime", "int getBurnTime(ItemStack, RecipeType<?>)", "fuel", "Recipe-type-aware and stack-aware burn time; do not collapse custom fuel logic into a single global integer.", "net/neoforged/neoforge/common/extensions/IItemExtension.html", "Item#getItemBurnTime; IFuelHandler#getBurnTime"),
    t!("IItemExtension", "getMaxStackSize", "int getMaxStackSize(ItemStack)", "stacking", "Preserve conditional ItemStack-sensitive limits from legacy getItemStackLimit(ItemStack) overrides; static values belong in Item.Properties#stacksTo(int).", "net/neoforged/neoforge/common/extensions/IItemExtension.html", "Item#getItemStackLimit"),
    // Common Item.Properties mappings used by legacy Item setters.
    t!("Item.Properties", "stacksTo", "Item.Properties stacksTo(int maxStackSize)", "item_properties", "Static legacy stack limits map to the registered item's Item.Properties; durability items remain non-stackable.", "net/minecraft/world/item/Item.Properties.html", "Item#setMaxStackSize"),
    t!("Item.Properties", "durability", "Item.Properties durability(int maxDamage)", "item_properties", "Static legacy max damage becomes the item's initial MAX_DAMAGE and DAMAGE components; durability automatically enforces a stack size of one.", "net/minecraft/world/item/Item.Properties.html", "Item#setMaxDamage"),
    t!("Item.Properties", "craftRemainder", "Item.Properties craftRemainder(Item craftingRemainingItem)", "crafting", "Use a static crafting remainder for fixed container items; stack-sensitive remainders still need IItemExtension#getCraftingRemainingItem.", "net/minecraft/world/item/Item.Properties.html", "Item#setContainerItem"),
    t!("Item.Properties", "setNoRepair", "Item.Properties setNoRepair()", "repair", "Disable anvil and crafting-grid repair for items whose legacy constructor called setNoRepair.", "net/minecraft/world/item/Item.Properties.html", "Item#setNoRepair"),
    t!("IItemExtension", "getCraftingRemainingItem", "ItemStack getCraftingRemainingItem(ItemStack)", "crafting", "The stack-aware extension supports dynamic container items; static remainders use Item.Properties#craftRemainder.", "net/neoforged/neoforge/common/extensions/IItemExtension.html", "Item#getContainerItem; Item#hasContainerItem"),
    t!("IItemExtension", "getDefaultAttributeModifiers", "ItemAttributeModifiers getDefaultAttributeModifiers(ItemStack)", "attributes", "Build modern attribute entries with equipment slots, operations and stack-sensitive conditions.", "net/neoforged/neoforge/common/extensions/IItemExtension.html", "Item#getItemAttributeModifiers; Item#getAttributeModifiers"),
    t!("IItemExtension", "getEnchantmentValue", "int getEnchantmentValue(ItemStack)", "enchanting", "Use the stack-sensitive extension for item enchantability.", "net/neoforged/neoforge/common/extensions/IItemExtension.html", "Item#getItemEnchantability"),
    t!("IItemExtension", "getArmorTexture", "ResourceLocation getArmorTexture(ItemStack, Entity, EquipmentSlot, ArmorMaterial.Layer, boolean)", "armor", "Preserve equipment slot, material layer and inner-model selection.", "net/neoforged/neoforge/common/extensions/IItemExtension.html", "Item#getArmorTexture"),
    t!("IItemExtension", "doesSneakBypassUse", "boolean doesSneakBypassUse(ItemStack, LevelReader, BlockPos, Player)", "item_interaction", "The modern hook has read-only level and stack-aware arguments.", "net/neoforged/neoforge/common/extensions/IItemExtension.html", "Item#doesSneakBypassUse"),
    t!("IItemExtension", "onItemUseFirst", "InteractionResult onItemUseFirst(ItemStack, UseOnContext)", "item_interaction", "Runs before normal block interaction; preserve PASS versus terminal results.", "net/neoforged/neoforge/common/extensions/IItemExtension.html", "Item#onItemUseFirst"),
    t!("IItemExtension", "onEntityItemUpdate", "boolean onEntityItemUpdate(ItemStack, ItemEntity)", "item_lifecycle", "True means the dropped item update is handled; preserve cancellation semantics.", "net/neoforged/neoforge/common/extensions/IItemExtension.html", "Item#onEntityItemUpdate"),
    t!("IItemExtension", "onLeftClickEntity", "boolean onLeftClickEntity(ItemStack, Player, Entity)", "combat", "The boolean controls/cancels normal left-click entity processing; preserve attacker context.", "net/neoforged/neoforge/common/extensions/IItemExtension.html", "Item#onLeftClickEntity"),
    t!("IItemExtension", "getEntityLifespan", "int getEntityLifespan(ItemStack, Level)", "item_entity", "The value is stack- and level-sensitive; preserve per-stack dropped item lifetime.", "net/neoforged/neoforge/common/extensions/IItemExtension.html", "Item#getEntityLifespan"),
    t!("IItemExtension", "hasCustomEntity", "boolean hasCustomEntity(ItemStack)", "item_entity", "Pair with createEntity; preserve custom dropped item entity detection.", "net/neoforged/neoforge/common/extensions/IItemExtension.html", "Item#hasCustomEntity"),
    t!("IItemExtension", "createEntity", "Entity createEntity(Level, Entity, ItemStack)", "item_entity", "Return a replacement entity or null to keep the original ItemEntity.", "net/neoforged/neoforge/common/extensions/IItemExtension.html", "Item#createEntity"),
    t!("IItemExtension", "getFoodProperties", "FoodProperties getFoodProperties(ItemStack, LivingEntity)", "food", "The returned properties are stack/entity-sensitive; represent nutrition, saturation, effects and always-edible behavior.", "net/neoforged/neoforge/common/extensions/IItemExtension.html", "ItemFood#getHealAmount; ItemFood#getSaturationModifier"),
    t!("IItemExtension", "canPerformAction", "boolean canPerformAction(ItemStack, ItemAbility)", "tool", "Use item abilities for tool actions instead of legacy tool-class strings.", "net/neoforged/neoforge/common/extensions/IItemExtension.html", "Item#isItemTool; Item#canItemEditBlocks"),

    // Block behavior, shape, placement, redstone and block entities.
    // Construction-time block properties with direct 1.21.1 equivalents.
    t!("BlockBehaviour.Properties", "strength", "BlockBehaviour.Properties strength(float destroyTime, float explosionResistance)", "block_properties", "Preserve the legacy -1 destroy-time sentinel for unbreakable blocks; keep explosion resistance independent from mining hardness.", "net/minecraft/world/level/block/state/BlockBehaviour.Properties.html", "Block#setBlockUnbreakable; Block#setHardness; Block#setResistance"),
    t!("BlockBehaviour.Properties", "randomTicks", "BlockBehaviour.Properties randomTicks()", "block_updates", "Opt the block into server random ticks; this is separate from scheduled ticks and does not translate the source randomTick callback body.", "net/minecraft/world/level/block/state/BlockBehaviour.Properties.html", "Block#setTickRandomly"),
    t!("BlockBehaviour.Properties", "lightLevel", "BlockBehaviour.Properties lightLevel(ToIntFunction<BlockState>)", "block_properties", "NeoForge expects emitted light as an integer from 0 through 15; scale legacy setLightLevel fractions from 0.0 through 1.0.", "net/minecraft/world/level/block/state/BlockBehaviour.Properties.html", "Block#setLightLevel"),
    t!("BlockBehaviour.Properties", "sound", "BlockBehaviour.Properties sound(SoundType)", "block_properties", "Translate the legacy step/sound profile into the target SoundType while retaining the distinction between different sound profiles.", "net/minecraft/world/level/block/state/BlockBehaviour.Properties.html", "Block#setStepSound; Block#setSoundType"),
    t!("BlockBehaviour.Properties", "requiresCorrectToolForDrops", "BlockBehaviour.Properties requiresCorrectToolForDrops()", "block_properties", "Require an appropriate tool for drops; preserve the source tool class and harvest-level tags separately.", "net/minecraft/world/level/block/state/BlockBehaviour.Properties.html", "Block#setHarvestLevel"),
    t!("Block", "use", "InteractionResult use(BlockState, Level, BlockPos, Player, InteractionHand, BlockHitResult)", "block_interaction", "Translate right-click behavior to UseOnContext-like hit data and typed interaction results.", "net/minecraft/world/level/block/Block.html", "Block#onBlockActivated"),
    t!("Block", "getStateForPlacement", "BlockState getStateForPlacement(BlockPlaceContext)", "block_state", "Build the placement state from the hit context and preserve the old metadata-to-property conversion when adapting legacy placement callbacks; getStateFromMeta itself is a separate metadata decoder.", "net/minecraft/world/level/block/Block.html", "Block#onBlockPlaced; Block#getStateForPlacement"),
    t!("Block", "onPlace", "void onPlace(BlockState, Level, BlockPos, BlockState, boolean)", "block_lifecycle", "Called when the new state is placed; distinguish from chunk-load restoration.", "net/minecraft/world/level/block/Block.html", "Block#onBlockAdded"),
    t!("Block", "onRemove", "void onRemove(BlockState, Level, BlockPos, BlockState, boolean)", "block_lifecycle", "Called for state replacement/removal; compare old and new states before tearing down block entities.", "net/minecraft/world/level/block/Block.html", "Block#breakBlock"),
    t!("Block", "setPlacedBy", "void setPlacedBy(Level, BlockPos, BlockState, LivingEntity, ItemStack)", "block_lifecycle", "Runs after placement with placer and item stack context.", "net/minecraft/world/level/block/Block.html", "Block#onBlockPlacedBy"),
    t!("Block", "neighborChanged", "void neighborChanged(BlockState, Level, BlockPos, Block, BlockPos, boolean)", "block_updates", "Preserve neighbor source position and update ordering.", "net/minecraft/world/level/block/Block.html", "Block#onNeighborBlockChange"),
    t!("Block", "entityInside", "void entityInside(BlockState, Level, BlockPos, Entity)", "block_interaction", "Runs when an entity intersects the block; preserve per-tick and logical-side behavior.", "net/minecraft/world/level/block/Block.html", "Block#onEntityCollidedWithBlock"),
    t!("Block", "stepOn", "void stepOn(Level, BlockPos, BlockState, Entity)", "block_interaction", "Runs when an entity walks on the block; preserve contact timing and velocity changes.", "net/minecraft/world/level/block/Block.html", "Block#onEntityWalking"),
    t!("Block", "fallOn", "void fallOn(Level, BlockState, BlockPos, Entity, float)", "block_interaction", "Preserve fall distance and damage semantics.", "net/minecraft/world/level/block/Block.html", "Block#onFallenUpon"),
    t!("Block", "tick", "void tick(BlockState, ServerLevel, BlockPos, RandomSource)", "block_updates", "Scheduled ticks run on the server; preserve delay and state transitions.", "net/minecraft/world/level/block/Block.html", "Block#updateTick"),
    t!("Block", "randomTick", "void randomTick(BlockState, ServerLevel, BlockPos, RandomSource)", "block_updates", "Random tick execution is server-side; preserve random tick speed assumptions.", "net/minecraft/world/level/block/Block.html", "Block#randomTick"),
    t!("Block", "animateTick", "void animateTick(BlockState, Level, BlockPos, RandomSource)", "block_rendering", "Client visual particles/sounds belong here, not in server tick logic.", "net/minecraft/world/level/block/Block.html", "Block#randomDisplayTick"),
    t!("Block", "playerWillDestroy", "void playerWillDestroy(Level, BlockPos, BlockState, Player)", "block_lifecycle", "Runs before player destruction; preserve harvest-tool and drop ordering.", "net/minecraft/world/level/block/Block.html", "Block#onBlockPreDestroy; Block#onBlockHarvested"),
    t!("Block", "destroy", "void destroy(LevelAccessor, BlockPos, BlockState)", "block_lifecycle", "Runs after a player has removed this block; preserve the post-removal timing of the legacy callback and do not substitute removedByPlayer.", "net/minecraft/world/level/block/Block.html", "Block#onBlockDestroyedByPlayer"),
    t!("Block", "playerDestroy", "void playerDestroy(Level, Player, BlockPos, BlockState, BlockEntity, ItemStack)", "block_drops", "Runs after successful player harvest with the block entity and tool context; translate legacy harvestBlock without duplicating loot-table spawning.", "net/minecraft/world/level/block/Block.html", "Block#harvestBlock"),
    t!("Block", "dropResources", "void dropResources(BlockState, Level, BlockPos, BlockEntity, Entity, ItemStack)", "block_drops", "Spawn loot-table results with complete block entity, breaker, and tool context; this is not the same as merely computing getDrops.", "net/minecraft/world/level/block/Block.html", "Block#dropBlockAsItem; Block#dropBlockAsItemWithChance"),
    t!("Block", "wasExploded", "void wasExploded(Level, BlockPos, Explosion)", "block_lifecycle", "Keep explosion context and block interaction semantics.", "net/minecraft/world/level/block/Block.html", "Block#onBlockDestroyedByExplosion"),
    t!("Block", "getDrops", "List<ItemStack> getDrops(BlockState, LootParams.Builder)", "block_drops", "Replace legacy item/quantity/fortune methods with loot tables or a dynamic loot modifier; preserve tool, looting, entity, silk-touch, and state conditions. Item spawning remains a separate dropResources step.", "net/minecraft/world/level/block/Block.html", "Block#getDrops; Block#getSilkTouchDrop; Block#createStackedBlock; Block#getItemDropped; Block#quantityDropped; Block#quantityDroppedWithBonus; Block#damageDropped"),
    t!("Block", "getExpDrop", "int getExpDrop(BlockState, LevelReader, RandomSource, BlockPos, int, int)", "block_drops", "Preserve silk touch, fortune and random XP behavior.", "net/minecraft/world/level/block/Block.html", "Block#getExpDrop"),
    t!("Block", "getCloneItemStack", "ItemStack getCloneItemStack(LevelReader, BlockPos, BlockState)", "block_drops", "The result is the stack returned by middle-click/pick-block; keep hit and state context.", "net/minecraft/world/level/block/Block.html", "Block#getPickBlock"),
    t!("Block", "getShape", "VoxelShape getShape(BlockState, BlockGetter, BlockPos, CollisionContext)", "block_shape", "Defines selection/outline geometry and may depend on state and context.", "net/minecraft/world/level/block/Block.html", "Block#getSelectedBoundingBox"),
    t!("Block", "getCollisionShape", "VoxelShape getCollisionShape(BlockState, BlockGetter, BlockPos, CollisionContext)", "block_shape", "Defines entity collision independently from visual/outline shape.", "net/minecraft/world/level/block/Block.html", "Block#getCollisionBoundingBox; Block#addCollisionBoxesToList"),
    t!("Block", "getOcclusionShape", "VoxelShape getOcclusionShape(BlockState, BlockGetter, BlockPos)", "block_shape", "Controls face occlusion and lighting; it is not the collision shape.", "net/minecraft/world/level/block/Block.html", "Block#isOpaqueCube; Block#isFullCube"),
    t!("Block", "skipRendering", "boolean skipRendering(BlockState, BlockState, Direction)", "block_rendering", "Neighbor-aware face culling replaces old side-invisibility checks.", "net/minecraft/world/level/block/Block.html", "Block#isSideInvisible"),
    t!("Block", "getSignal", "int getSignal(BlockState, BlockGetter, BlockPos, Direction)", "redstone", "Weak redstone signal; preserve direction and state-dependent strength.", "net/minecraft/world/level/block/Block.html", "Block#isProvidingWeakPower; Block#getWeakPower"),
    t!("Block", "getDirectSignal", "int getDirectSignal(BlockState, BlockGetter, BlockPos, Direction)", "redstone", "Strong/direct signal is distinct from weak signal.", "net/minecraft/world/level/block/Block.html", "Block#isProvidingStrongPower; Block#getStrongPower"),
    t!("Block", "getAnalogOutputSignal", "int getAnalogOutputSignal(BlockState, Level, BlockPos)", "redstone", "Comparator output is state and level aware.", "net/minecraft/world/level/block/Block.html", "Block#getComparatorInputOverride"),
    t!("Block", "hasAnalogOutputSignal", "boolean hasAnalogOutputSignal(BlockState)", "redstone", "Declare analog output separately from the current signal value.", "net/minecraft/world/level/block/Block.html", "Block#hasComparatorInputOverride"),
    t!("Block", "isSignalSource", "boolean isSignalSource(BlockState)", "redstone", "Signal source predicate is distinct from emitted strength.", "net/minecraft/world/level/block/Block.html", "Block#canProvidePower"),
    // Stateful/environmental block hooks exposed through NeoForge's IBlockExtension.
    // Keep these separate from static BlockBehaviour.Properties: many are dependent
    // on state, position, neighboring blocks, entities, or world context.
    t!("IBlockExtension", "canConnectRedstone", "boolean canConnectRedstone(BlockState, BlockGetter, BlockPos, Direction)", "redstone", "Preserve side-sensitive redstone connectivity; the modern direction may be null for dust queries, so do not replace it with a simple power-source flag.", "net/neoforged/neoforge/common/extensions/IBlockExtension.html", "Block#canConnectRedstone"),
    t!("IBlockExtension", "addLandingEffects", "boolean addLandingEffects(BlockState, ServerLevel, BlockPos, BlockState, LivingEntity, int)", "block_particles", "Preserve the landed-on state, entity, and particle count. True suppresses vanilla landing particles; do not treat this as a server gameplay tick.", "net/neoforged/neoforge/common/extensions/IBlockExtension.html", "Block#addLandingEffects"),
    t!("IBlockExtension", "addRunningEffects", "boolean addRunningEffects(BlockState, Level, BlockPos, Entity)", "block_particles", "Preserve the running entity and feet position. True suppresses vanilla sprint particles; the hook may be called on both logical sides.", "net/neoforged/neoforge/common/extensions/IBlockExtension.html", "Block#addRunningEffects"),
    t!("IBlockExtension", "canDropFromExplosion", "boolean canDropFromExplosion(BlockState, BlockGetter, BlockPos, Explosion)", "block_drops", "Keep explosion context and distinguish whether drops are allowed from the block's explosion resistance.", "net/neoforged/neoforge/common/extensions/IBlockExtension.html", "Block#canDropFromExplosion"),
    t!("IBlockExtension", "canEntityDestroy", "boolean canEntityDestroy(BlockState, BlockGetter, BlockPos, Entity)", "block_lifecycle", "Retain the causing entity and state/world context; this is not the same as player harvest permission.", "net/neoforged/neoforge/common/extensions/IBlockExtension.html", "Block#canEntityDestroy"),
    t!("IBlockExtension", "canHarvestBlock", "boolean canHarvestBlock(BlockState, BlockGetter, BlockPos, Player)", "block_drops", "Preserve player-specific harvest checks in addition to the modern tool-rule and harvest-tag requirements.", "net/neoforged/neoforge/common/extensions/IBlockExtension.html", "Block#canHarvestBlock"),
    t!("IBlockExtension", "canSustainPlant", "TriState canSustainPlant(BlockState, BlockGetter, BlockPos, Direction, BlockState)", "block_growth", "Convert the old IPlantable result to TriState: TRUE forces support, FALSE denies it, and DEFAULT defers to normal plant rules. Adapt plant identity to its candidate BlockState.", "net/neoforged/neoforge/common/extensions/IBlockExtension.html", "Block#canSustainPlant"),
    t!("IBlockExtension", "getStateAtViewpoint", "BlockState getStateAtViewpoint(BlockState, BlockGetter, BlockPos, Vec3)", "block_state", "Return the state seen from a precise viewpoint; preserve camera/viewpoint coordinates and use this for fluid-inside tests rather than shape selection.", "net/neoforged/neoforge/common/extensions/IBlockExtension.html", "Block#getStateAtViewpoint"),
    t!("IBlockExtension", "getBeaconColorMultiplier", "Integer getBeaconColorMultiplier(BlockState, LevelReader, BlockPos, BlockPos)", "block_rendering", "Pack the legacy float[3] RGB multiplier into a modern ARGB integer; preserve beam/beacon positions and null-as-no-change behavior.", "net/neoforged/neoforge/common/extensions/IBlockExtension.html", "Block#getBeaconColorMultiplier"),
    t!("IBlockExtension", "getBedDirection", "Direction getBedDirection(BlockState, LevelReader, BlockPos)", "block_interaction", "Return the bed's state- and position-dependent facing; preserve invalid-bed and respawn fallback behavior separately.", "net/neoforged/neoforge/common/extensions/IBlockExtension.html", "Block#getBedDirection"),
    t!("IBlockExtension", "getBlockPathType", "PathType getBlockPathType(BlockState, BlockGetter, BlockPos, Mob)", "entity_ai", "Translate legacy path-node enums to PathType and keep the mob and world-position context for pathfinding decisions.", "net/neoforged/neoforge/common/extensions/IBlockExtension.html", "Block#getAiPathNodeType"),
    t!("IBlockExtension", "getEnchantPowerBonus", "float getEnchantPowerBonus(BlockState, LevelReader, BlockPos)", "enchanting", "Preserve fractional enchanting power and the bookshelf/table position context instead of rounding to a block count.", "net/neoforged/neoforge/common/extensions/IBlockExtension.html", "Block#getEnchantPowerBonus"),
    t!("IBlockExtension", "getExplosionResistance", "float getExplosionResistance(BlockState, BlockGetter, BlockPos, Explosion)", "block_properties", "Use the location- and explosion-sensitive hook for dynamic resistance; static construction resistance remains a separate property.", "net/neoforged/neoforge/common/extensions/IBlockExtension.html", "Block#getExplosionResistance"),
    t!("IBlockExtension", "getFireSpreadSpeed", "int getFireSpreadSpeed(BlockState, BlockGetter, BlockPos, Direction)", "fire", "Preserve per-face fire spread speed and its world/state context; do not substitute flammability's separate consumption chance.", "net/neoforged/neoforge/common/extensions/IBlockExtension.html", "Block#getFireSpreadSpeed"),
    t!("IBlockExtension", "getFlammability", "int getFlammability(BlockState, BlockGetter, BlockPos, Direction)", "fire", "Preserve the direction-specific chance that fire consumes the block; fire spread speed is a separate quantity.", "net/neoforged/neoforge/common/extensions/IBlockExtension.html", "Block#getFlammability"),
    t!("IBlockExtension", "getFriction", "float getFriction(BlockState, LevelReader, BlockPos, Entity)", "block_physics", "Use the dynamic state/position/entity hook for custom slipperiness. Static legacy slipperiness can still use BlockBehaviour.Properties#friction.", "net/neoforged/neoforge/common/extensions/IBlockExtension.html", "Block#getSlipperiness"),
    t!("IBlockExtension", "getLightEmission", "int getLightEmission(BlockState, BlockGetter, BlockPos)", "block_properties", "Preserve position-dependent emitted light and return the modern 0-15 value; this is distinct from light-blocking opacity.", "net/neoforged/neoforge/common/extensions/IBlockExtension.html", "Block#getLightValue"),
    t!("IBlockExtension", "getMapColor", "MapColor getMapColor(BlockState, BlockGetter, BlockPos, MapColor)", "block_rendering", "Preserve contextual map-color selection and the supplied default color instead of converting it to a static material color.", "net/neoforged/neoforge/common/extensions/IBlockExtension.html", "Block#getMapColor"),
    t!("IBlockExtension", "getPistonPushReaction", "PushReaction getPistonPushReaction(BlockState)", "block_physics", "Translate legacy EnumPushReaction/BlockMobilityFlag values while preserving per-state piston behavior.", "net/neoforged/neoforge/common/extensions/IBlockExtension.html", "Block#getMobilityFlag"),
    t!("IBlockExtension", "getRespawnPosition", "Optional<ServerPlayer.RespawnPosAngle> getRespawnPosition(BlockState, EntityType<?>, LevelReader, BlockPos, float)", "block_interaction", "Preserve entity type, respawn orientation, and optional failure; beds and other respawn blocks may have different rules.", "net/neoforged/neoforge/common/extensions/IBlockExtension.html", "Block#getBedSpawnPosition"),
    t!("IBlockExtension", "getSoundType", "SoundType getSoundType(BlockState, LevelReader, BlockPos, Entity)", "audio", "Use the dynamic world/position/entity-aware hook when old sound selection was conditional; static setSoundType configuration maps separately to BlockBehaviour.Properties#sound.", "net/neoforged/neoforge/common/extensions/IBlockExtension.html", "Block#getSoundType"),
    t!("IBlockExtension", "isBed", "boolean isBed(BlockState, BlockGetter, BlockPos, LivingEntity)", "block_interaction", "Replace concrete BedBlock type checks only when the source behavior truly means bed semantics; retain sleeper context.", "net/neoforged/neoforge/common/extensions/IBlockExtension.html", "Block#isBed"),
    t!("IBlockExtension", "isBurning", "boolean isBurning(BlockState, BlockGetter, BlockPos)", "fire", "Preserve the contact-damage/burning predicate separately from whether a face is flammable or a fire source.", "net/neoforged/neoforge/common/extensions/IBlockExtension.html", "Block#isBurning"),
    t!("IBlockExtension", "isFertile", "boolean isFertile(BlockState, BlockGetter, BlockPos)", "block_growth", "Keep soil fertility distinct from plant support; crop growth logic may query both independently.", "net/neoforged/neoforge/common/extensions/IBlockExtension.html", "Block#isFertile"),
    t!("IBlockExtension", "isFireSource", "boolean isFireSource(BlockState, LevelReader, BlockPos, Direction)", "fire", "Preserve the queried face and level context; a fire source is not the same as a flammable block.", "net/neoforged/neoforge/common/extensions/IBlockExtension.html", "Block#isFireSource"),
    t!("IBlockExtension", "isFlammable", "boolean isFlammable(BlockState, BlockGetter, BlockPos, Direction)", "fire", "Preserve face-specific ignition eligibility independently of spread speed and consumption chance.", "net/neoforged/neoforge/common/extensions/IBlockExtension.html", "Block#isFlammable"),
    t!("IBlockExtension", "isLadder", "boolean isLadder(BlockState, LevelReader, BlockPos, LivingEntity)", "entity_movement", "Retain entity- and position-sensitive climbability; a static ladder tag is only sufficient for uniform behavior.", "net/neoforged/neoforge/common/extensions/IBlockExtension.html", "Block#isLadder"),
    t!("IBlockExtension", "isStickyBlock", "boolean isStickyBlock(BlockState)", "block_physics", "Preserve piston stickiness separately from slime bounce and honey-block side exclusions.", "net/neoforged/neoforge/common/extensions/IBlockExtension.html", "Block#isStickyBlock"),
    t!("IBlockExtension", "onDestroyedByPlayer", "boolean onDestroyedByPlayer(BlockState, Level, BlockPos, Player, boolean, FluidState)", "block_lifecycle", "Adapt legacy removedByPlayer to the modern boolean while preserving willHarvest and post-removal fluid state; this hook performs/remits the removal decision, not the later post-break callback.", "net/neoforged/neoforge/common/extensions/IBlockExtension.html", "Block#removedByPlayer"),
    t!("IBlockExtension", "onNeighborChange", "void onNeighborChange(BlockState, LevelReader, BlockPos, BlockPos)", "block_updates", "This is the block-entity-neighbor notification, not Block#neighborChanged; preserve the changed neighbor position.", "net/neoforged/neoforge/common/extensions/IBlockExtension.html", "Block#onNeighborChange"),
    t!("IBlockExtension", "onTreeGrow", "boolean onTreeGrow(BlockState, LevelReader, BiConsumer<BlockPos, BlockState>, RandomSource, BlockPos, TreeConfiguration)", "block_growth", "Translate the legacy void plant-grow notification into the tree placement callback. Return true only when the adapter has applied the source behavior through placeFunction and intends to suppress vanilla grass-to-dirt handling.", "net/neoforged/neoforge/common/extensions/IBlockExtension.html", "Block#onPlantGrow"),
    // Additional state-level queries that replaced world/position-aware Block callbacks.
    t!("BlockBehaviour.BlockStateBase", "attack", "void attack(Level, BlockPos, Player)", "block_interaction", "Translate the left-click interaction while preserving pre-break timing and the player context.", "net/minecraft/world/level/block/state/BlockBehaviour.BlockStateBase.html", "Block#onBlockClicked"),
    t!("BlockBehaviour.BlockStateBase", "getBlockSupportShape", "VoxelShape getBlockSupportShape(BlockGetter, BlockPos)", "block_shape", "Adapt the legacy BlockFaceShape enum to a support VoxelShape; preserve the queried position and avoid equating visual, collision, and support geometry.", "net/minecraft/world/level/block/state/BlockBehaviour.BlockStateBase.html", "Block#getBlockFaceShape"),
    t!("BlockBehaviour.BlockStateBase", "getDestroyProgress", "float getDestroyProgress(Player, BlockGetter, BlockPos)", "block_destruction", "Translate player-relative mining progress while preserving player tool, haste, fatigue, harvest eligibility, and world context.", "net/minecraft/world/level/block/state/BlockBehaviour.BlockStateBase.html", "Block#getPlayerRelativeBlockHardness"),
    t!("BlockBehaviour.BlockStateBase", "canBeReplaced", "boolean canBeReplaced(BlockPlaceContext)", "block_placement", "Build a BlockPlaceContext from the old world, position, player, hand, stack, and hit data; placement-aware replacement is richer than a bare boolean.", "net/minecraft/world/level/block/state/BlockBehaviour.BlockStateBase.html", "Block#isReplaceable"),
    t!("BlockBehaviour.BlockStateBase", "hasBlockEntity", "boolean hasBlockEntity()", "block_entity", "Use the current state predicate to determine block-entity presence; do not rely on instanceof BlockContainer or a global block-only flag.", "net/minecraft/world/level/block/state/BlockBehaviour.BlockStateBase.html", "Block#hasTileEntity"),
    t!("BlockBehaviour.BlockStateBase", "canSurvive", "boolean canSurvive(LevelReader, BlockPos)", "block_placement", "Preserve world and position support checks; evaluate the candidate state rather than only the block type.", "net/minecraft/world/level/block/state/BlockBehaviour.BlockStateBase.html", "Block#canPlaceBlockAt; Block#canBlockStay"),
    t!("BlockBehaviour.BlockStateBase", "getLightBlock", "int getLightBlock(BlockGetter, BlockPos)", "lighting", "Translate legacy light opacity to the modern light-block value; emitted light is a separate getLightEmission hook.", "net/minecraft/world/level/block/state/BlockBehaviour.BlockStateBase.html", "Block#getLightOpacity"),
    t!("BlockBehaviour.BlockStateBase", "isPathfindable", "boolean isPathfindable(PathComputationType)", "entity_ai", "Translate legacy passability using the path computation mode; this state-only query does not receive the former world and position.", "net/minecraft/world/level/block/state/BlockBehaviour.BlockStateBase.html", "Block#isPassable"),
    t!("BlockBehaviour.BlockStateBase", "isValidSpawn", "boolean isValidSpawn(BlockGetter, BlockPos, EntityType<?>)", "entity_ai", "Convert the old spawn-placement enum and entity checks to an EntityType-aware predicate; preserve world and position conditions.", "net/minecraft/world/level/block/state/BlockBehaviour.BlockStateBase.html", "Block#canCreatureSpawn"),
    t!("EntityBlock", "newBlockEntity", "BlockEntity newBlockEntity(BlockPos, BlockState)", "block_entity", "Create the block entity for this block; registration ties it to a BlockEntityType.", "net/minecraft/world/level/block/EntityBlock.html", "Block#createTileEntity"),
    t!("EntityBlock", "getTicker", "BlockEntityTicker<T> getTicker(Level, BlockState, BlockEntityType<T>)", "block_entity", "Return/select a ticker only for the intended type and logical side; the legacy per-tick override itself belongs in BlockEntityTicker#tick.", "net/minecraft/world/level/block/EntityBlock.html", ""),
    t!("BlockEntityTicker", "tick", "void tick(Level, BlockPos, BlockState, T)", "block_entity", "Move the legacy TileEntity#updateEntity per-tick override into the registered ticker callback. This callback is distinct from EntityBlock#getTicker, which selects/returns a ticker for the block entity type and logical side.", "net/minecraft/world/level/block/entity/BlockEntityTicker.html", "TileEntity#updateEntity"),
    t!("BlockEntity", "triggerEvent", "boolean triggerEvent(int, int)", "block_entity_sync", "Handle legacy client events through the block entity event path; preserve event ID/parameter and server-to-client block-event dispatch.", "net/minecraft/world/level/block/entity/BlockEntity.html", "TileEntity#receiveClientEvent"),
    t!("IBlockEntityExtension", "getPersistentData", "CompoundTag getPersistentData()", "block_entity_data", "Replace Forge custom tile-data compound with NeoForge persistent block-entity data; it persists across saves but is distinct from synchronized update tags.", "net/neoforged/neoforge/common/extensions/IBlockEntityExtension.html", "TileEntity#getTileData"),
    t!("BlockEntity", "isRemoved", "boolean isRemoved()", "block_entity_lifecycle", "Replace the legacy invalid flag with removed state; preserve the distinction between not currently attached and permanently removed/replaced.", "net/minecraft/world/level/block/entity/BlockEntity.html", "TileEntity#isInvalid"),
    t!("BlockEntity", "hasLevel", "boolean hasLevel()", "block_entity_lifecycle", "Check whether the block entity has a level reference; this does not guarantee the containing chunk is currently ticking or loaded.", "net/minecraft/world/level/block/entity/BlockEntity.html", "TileEntity#hasWorld"),
    t!("BlockEntity", "setLevel", "void setLevel(Level)", "block_entity_lifecycle", "Convert World to Level; modern block entities are positioned and typed at construction, so do not emulate legacy setWorldCreate initialization side effects.", "net/minecraft/world/level/block/entity/BlockEntity.html", "TileEntity#setWorld"),
    t!("IBlockEntityExtension", "onChunkUnloaded", "void onChunkUnloaded()", "block_entity_lifecycle", "Port chunk-unload cleanup here; this extension callback is distinct from permanent removal/invalidation.", "net/neoforged/neoforge/common/extensions/IBlockEntityExtension.html", "TileEntity#onChunkUnload"),
    t!("IBlockEntityExtension", "onDataPacket", "void onDataPacket(Connection, ClientboundBlockEntityDataPacket, HolderLookup.Provider)", "block_entity_sync", "Adapt NetworkManager/SPacketUpdateTileEntity to the connection and modern packet, preserving registry lookup access and client-only packet handling.", "net/neoforged/neoforge/common/extensions/IBlockEntityExtension.html", "TileEntity#onDataPacket"),
    t!("BlockEntity", "isValidBlockState", "boolean isValidBlockState(BlockState)", "block_entity_lifecycle", "Legacy shouldRefresh was a state-transition override deciding whether to recreate the tile. Modern code validates the new state's block-entity type; move custom conditions into block replacement/state logic instead of treating this predicate as a direct override.", "net/minecraft/world/level/block/entity/BlockEntity.html", "TileEntity#shouldRefresh"),
    t!("IBlockEntityRendererExtension", "getRenderBoundingBox", "AABB getRenderBoundingBox(BlockEntity)", "block_entity_rendering", "Move legacy render-bounds override onto its client BlockEntityRenderer; this extension accepts the rendered block entity and controls renderer visibility bounds.", "net/neoforged/neoforge/client/extensions/IBlockEntityRendererExtension.html", "TileEntity#getRenderBoundingBox"),
    t!("BlockEntityRenderer", "getViewDistance", "int getViewDistance()", "block_entity_rendering", "Convert legacy maximum render distance squared to a linear view-distance value; take square root and preserve intended render range.", "net/minecraft/client/renderer/blockentity/BlockEntityRenderer.html", "TileEntity#getMaxRenderDistanceSquared"),

    // Entity, living entity, mob and AI.
    t!("Entity", "tick", "void tick()", "entity_lifecycle", "Preserve superclass tick ordering; use baseTick only for equivalent environmental updates.", "net/minecraft/world/entity/Entity.html", "Entity#onUpdate; EntityHorse#onUpdate; EntityWolf#onUpdate; EntityZombie#onUpdate; EntityMinecart#onUpdate; AbstractHorse#onUpdate; EntityArmorStand#onUpdate; EntityBoat#onUpdate"),
    t!("Entity", "baseTick", "void baseTick()", "entity_lifecycle", "Environmental/base tick work is distinct from subclass tick logic.", "net/minecraft/world/entity/Entity.html", "Entity#onEntityUpdate"),
    t!("Entity", "setDeltaMovement", "void setDeltaMovement(double, double, double)", "entity_movement", "Replaces the entire velocity vector; distinguish it from addDeltaMovement/push, which adds an impulse.", "net/minecraft/world/entity/Entity.html", "Entity#setVelocity"),
    t!("Entity", "setPos", "void setPos(double, double, double)", "entity_movement", "Set position while keeping the entity bounding box coherent; avoid setPosRaw, which skips bounding-box updates and tracking.", "net/minecraft/world/entity/Entity.html", "Entity#setPosition"),
    t!("Entity", "moveTo", "void moveTo(double, double, double, float, float)", "entity_movement", "Set position and rotation together, preserving yaw/pitch order.", "net/minecraft/world/entity/Entity.html", "Entity#setLocationAndAngles; Entity#setPositionAndRotation"),
    t!("Entity", "teleportTo", "void teleportTo(double, double, double)", "entity_movement", "Adapt setPositionAndUpdate to modern position/tracking; for players and cross-level teleports use ServerPlayer/ServerLevel teleport APIs.", "net/minecraft/world/entity/Entity.html", "Entity#setPositionAndUpdate"),
    t!("Entity", "lerpTo", "void lerpTo(double, double, double, float, float, int)", "entity_networking", "Adapt legacy interpolation count to modern lerp steps. The removed boolean teleport flag must be handled separately by choosing absolute relocation for teleports.", "net/minecraft/world/entity/Entity.html", "Entity#setPositionAndRotationDirect"),
    t!("Entity", "setBoundingBox", "void setBoundingBox(AABB)", "entity_geometry", "Convert AxisAlignedBB to AABB and preserve exact bounds; the modern setter is final, so legacy overrides need a higher-level hook.", "net/minecraft/world/entity/Entity.html", "Entity#setEntityBoundingBox"),
    t!("Entity", "position", "Vec3 position()", "entity_geometry", "Read exact double-precision coordinates; do not replace with integer blockPosition().", "net/minecraft/world/entity/Entity.html", "Entity#getPositionVector"),
    t!("Entity", "blockPosition", "BlockPos blockPosition()", "entity_geometry", "Return floored block coordinates; preserve floor semantics for negative coordinates.", "net/minecraft/world/entity/Entity.html", "Entity#getPosition"),
    t!("Entity", "distanceToSqr", "double distanceToSqr(double, double, double)", "entity_math", "Squared distance to a point; coordinate overload is distinct from distance to another entity.", "net/minecraft/world/entity/Entity.html", "Entity#getDistanceSq"),
    t!("Entity", "distanceToSqr", "double distanceToSqr(Vec3)", "entity_math", "Adapt legacy BlockPos distance queries using Vec3.atCenterOf when the old overload measures to block center.", "net/minecraft/world/entity/Entity.html", "Entity#getDistanceSq(BlockPos); Entity#getDistanceSqToCenter"),
    t!("Entity", "getVehicle", "Entity getVehicle()", "vehicle_passengers", "Return the entity currently being ridden; preserve null and distinguish immediate vehicle from root vehicle.", "net/minecraft/world/entity/Entity.html", "Entity#getRidingEntity"),
    t!("Entity", "isPassenger", "boolean isPassenger()", "vehicle_passengers", "Test whether this entity is currently riding another entity.", "net/minecraft/world/entity/Entity.html", "Entity#isRiding"),
    t!("Entity", "isVehicle", "boolean isVehicle()", "vehicle_passengers", "Test whether this entity currently has passengers; not whether it is itself riding.", "net/minecraft/world/entity/Entity.html", "Entity#isBeingRidden"),
    t!("Entity", "stopRiding", "void stopRiding()", "vehicle_passengers", "Dismount from the current vehicle and preserve passenger/vehicle synchronization.", "net/minecraft/world/entity/Entity.html", "Entity#dismountRidingEntity"),
    t!("Entity", "ejectPassengers", "void ejectPassengers()", "vehicle_passengers", "Detach every passenger; do not use when source intended to remove only one passenger.", "net/minecraft/world/entity/Entity.html", "Entity#removePassengers"),
    t!("Entity", "igniteForSeconds", "void igniteForSeconds(float)", "entity_fire", "Convert whole-second legacy fire duration to modern seconds; preserve fire immunity and fire-tick extension.", "net/minecraft/world/entity/Entity.html", "Entity#setFire"),
    t!("Entity", "clearFire", "void clearFire()", "entity_fire", "Clear fire state and remaining burn time, preserving extinguish side effects.", "net/minecraft/world/entity/Entity.html", "Entity#extinguish"),
    t!("Entity", "isOnFire", "boolean isOnFire()", "entity_fire", "Read on-fire state; preserve differences between visual fire and remaining fire ticks.", "net/minecraft/world/entity/Entity.html", "Entity#isBurning"),
    t!("Entity", "isInWaterOrRain", "boolean isInWaterOrRain()", "entity_environment", "Closest modern wetness predicate; snowy/waterlogged cases need a source-specific adapter.", "net/minecraft/world/entity/Entity.html", "Entity#isWet"),
    t!("Entity", "isInWater", "boolean isInWater()", "entity_environment", "Check actual water immersion, not the broader water-or-rain predicate.", "net/minecraft/world/entity/Entity.html", "Entity#isInWater"),
    t!("Entity", "updateInWaterStateAndDoFluidPushing", "boolean updateInWaterStateAndDoFluidPushing()", "entity_environment", "Replaces legacy water movement update and fluid pushing. Protected visibility means call from an entity subclass or move invocation into an accessible lifecycle hook.", "net/minecraft/world/entity/Entity.html", "Entity#handleWaterMovement"),
    t!("Entity", "fireImmune", "boolean fireImmune()", "entity_fire", "Read intrinsic fire immunity; it does not imply currently burning.", "net/minecraft/world/entity/Entity.html", "Entity#isImmuneToFire"),
    t!("Entity", "isInLava", "boolean isInLava()", "entity_environment", "Check lava immersion separately from general fluid/water state.", "net/minecraft/world/entity/Entity.html", "Entity#isInLava"),
    t!("Entity", "isShiftKeyDown", "boolean isShiftKeyDown()", "entity_movement", "Read synchronized crouch/sneak flag.", "net/minecraft/world/entity/Entity.html", "Entity#isSneaking"),
    t!("Entity", "setShiftKeyDown", "void setShiftKeyDown(boolean)", "entity_movement", "Update synchronized crouch/sneak flag; preserve packet/entity-data synchronization.", "net/minecraft/world/entity/Entity.html", "Entity#setSneaking"),
    t!("Entity", "isSprinting", "boolean isSprinting()", "entity_movement", "Read sprinting state separately from movement speed and current velocity.", "net/minecraft/world/entity/Entity.html", "Entity#isSprinting"),
    t!("Entity", "isAlive", "boolean isAlive()", "entity_lifecycle", "Test entity live/removal state; use living-entity health semantics only where source requires them.", "net/minecraft/world/entity/Entity.html", "Entity#isEntityAlive"),
    t!("Entity", "getAirSupply", "int getAirSupply()", "entity_environment", "Read remaining air ticks; zero/negative transitions drive drowning and are not fluid height.", "net/minecraft/world/entity/Entity.html", "Entity#getAir"),
    t!("Entity", "setAirSupply", "void setAirSupply(int)", "entity_environment", "Set remaining air ticks while preserving synchronized data and drowning thresholds.", "net/minecraft/world/entity/Entity.html", "Entity#setAir"),
    t!("Entity", "getUUID", "UUID getUUID()", "entity_identity", "Read stable entity UUID, not runtime numeric entity ID.", "net/minecraft/world/entity/Entity.html", "Entity#getUniqueID"),
    t!("Entity", "setUUID", "void setUUID(UUID)", "entity_identity", "Set persistent identity only during controlled initialization/loading; duplicate UUIDs in a live level conflict with tracking.", "net/minecraft/world/entity/Entity.html", "Entity#setUniqueId"),
    t!("Entity", "isInvisible", "boolean isInvisible()", "entity_rendering", "Read invisible data flag; distinguish per-viewer invisibility and renderer visibility.", "net/minecraft/world/entity/Entity.html", "Entity#isInvisible"),
    t!("Entity", "setInvisible", "void setInvisible(boolean)", "entity_rendering", "Set synchronized invisible flag while preserving team/potion/per-player visibility rules.", "net/minecraft/world/entity/Entity.html", "Entity#setInvisible"),
    t!("Entity", "isSilent", "boolean isSilent()", "entity_audio", "Read synchronized silence flag; this suppresses entity sounds, not particles or other world sounds.", "net/minecraft/world/entity/Entity.html", "Entity#isSilent"),
    t!("Entity", "setSilent", "void setSilent(boolean)", "entity_audio", "Set synchronized silence flag without suppressing particles or unrelated world sounds.", "net/minecraft/world/entity/Entity.html", "Entity#setSilent"),
    t!("Entity", "defineSynchedData", "void defineSynchedData(SynchedEntityData.Builder)", "entity_data", "Declare typed EntityDataAccessor values in the builder before instances are tracked.", "net/minecraft/world/entity/Entity.html", "Entity#entityInit; EntityHorse#entityInit; EntityWolf#entityInit; EntityZombie#entityInit; EntityMinecart#entityInit; AbstractHorse#entityInit; EntityArmorStand#entityInit; EntityBoat#entityInit"),
    t!("Entity", "readAdditionalSaveData", "void readAdditionalSaveData(CompoundTag)", "persistence", "Read only custom persistent fields; preserve inherited entity save data.", "net/minecraft/world/entity/Entity.html", "Entity#readEntityFromNBT; EntityHorse#readEntityFromNBT; EntityWolf#readEntityFromNBT; EntityZombie#readEntityFromNBT; EntityMinecart#readEntityFromNBT; AbstractHorse#readEntityFromNBT; EntityArmorStand#readEntityFromNBT; EntityBoat#readEntityFromNBT"),
    t!("Entity", "addAdditionalSaveData", "void addAdditionalSaveData(CompoundTag)", "persistence", "Write only custom persistent fields; preserve inherited entity save data.", "net/minecraft/world/entity/Entity.html", "Entity#writeEntityToNBT; EntityHorse#writeEntityToNBT; EntityWolf#writeEntityToNBT; EntityZombie#writeEntityToNBT; EntityMinecart#writeEntityToNBT; AbstractHorse#writeEntityToNBT; EntityArmorStand#writeEntityToNBT; EntityBoat#writeEntityToNBT"),
    t!("Entity", "move", "void move(MoverType, Vec3)", "entity_movement", "The movement type and clipped displacement affect collision/step behavior.", "net/minecraft/world/entity/Entity.html", "Entity#moveEntity"),
    t!("Entity", "push", "void push(Entity)", "entity_collision", "Preserve reciprocal entity push behavior and avoid double-applying impulses.", "net/minecraft/world/entity/Entity.html", "Entity#applyEntityCollision; Block#velocityToAddToEntity; EntityMinecart#applyEntityCollision; EntityBoat#applyEntityCollision"),
    t!("Entity", "isPickable", "boolean isPickable()", "entity_collision", "Selection/picking is different from physical collision.", "net/minecraft/world/entity/Entity.html", "Entity#canBeCollidedWith; EntityLivingBase#canBeCollidedWith; EntityMinecart#canBeCollidedWith"),
    t!("Entity", "isPushable", "boolean isPushable()", "entity_collision", "Physical pushability is different from selection/picking.", "net/minecraft/world/entity/Entity.html", "Entity#canBePushed; EntityLivingBase#canBePushed; EntityHorse#canBePushed; EntityMinecart#canBePushed; AbstractHorse#canBePushed"),
    t!("Entity", "playerTouch", "void playerTouch(Player)", "entity_interaction", "Preserve server-side pickup/interaction timing.", "net/minecraft/world/entity/Entity.html", "Entity#onCollideWithPlayer"),
    t!("Entity", "discard", "void discard()", "entity_lifecycle", "Remove the entity without implying death/drop behavior.", "net/minecraft/world/entity/Entity.html", "Entity#setDead"),
    t!("Entity", "distanceTo", "float distanceTo(Entity)", "entity_math", "Returns linear distance; do not substitute squared distance.", "net/minecraft/world/entity/Entity.html", "Entity#getDistanceToEntity; Entity#getDistance"),
    t!("Entity", "distanceToSqr", "double distanceToSqr(Entity)", "entity_math", "Returns squared distance; preserve callers' squared thresholds.", "net/minecraft/world/entity/Entity.html", "Entity#getDistanceSq"),
    t!("LivingEntity", "aiStep", "void aiStep()", "living_lifecycle", "Living tick includes AI, effects, movement and animation; separate client/server sections.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#onLivingUpdate; EntityWolf#onLivingUpdate; EntityZombie#onLivingUpdate; AbstractHorse#onLivingUpdate"),
    t!("LivingEntity", "heal", "void heal(float)", "living_combat", "Preserve healing source and max-health clamping.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#heal"),
    t!("LivingEntity", "getCombatTracker", "CombatTracker getCombatTracker()", "combat", "Expose accumulated damage and combat/death attribution; do not replace it with only the last damage source.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#getCombatTracker"),
    t!("LivingEntity", "getLastAttacker", "LivingEntity getLastAttacker()", "combat", "Return the most recent living attacker credited to this entity; preserve null and distinguish it from the active AI target.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#getAttackingEntity"),
    t!("LivingEntity", "attackable", "boolean attackable()", "entity_interaction", "Preserve attackability separately from collision, pickability and living health state.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#attackable"),
    t!("LivingEntity", "hasLineOfSight", "boolean hasLineOfSight(Entity)", "entity_ai", "Perform entity-to-entity visibility ray checks and preserve the queried entity context.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#canEntityBeSeen"),
    t!("LivingEntity", "isFallFlying", "boolean isFallFlying()", "entity_movement", "Read synchronized elytra/fall-flying state; this is distinct from merely wearing an elytra.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#isElytraFlying"),
    t!("LivingEntity", "getFallFlyingTicks", "int getFallFlyingTicks()", "entity_movement", "Read the current fall-flying tick counter and preserve tick timing for gliding animations/damage.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#getTicksElytraFlying"),
    t!("LivingEntity", "jumpFromGround", "void jumpFromGround()", "entity_movement", "Replace the protected legacy jump hook with modern ground-jump behavior, preserving jump boost, sprint impulse and custom velocity adjustments.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#jump"),
    t!("LivingEntity", "onClimbable", "boolean onClimbable()", "entity_movement", "Query whether the current block permits climbing; preserve custom ladder predicates and climbable tags.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#isOnLadder"),
    t!("LivingEntity", "isSleeping", "boolean isSleeping()", "entity_state", "Read current sleeping state; preserve the legacy player-only distinction where callers require bed sleep rather than any sleeping pose.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#isPlayerSleeping"),
    t!("LivingEntity", "isAffectedByPotions", "boolean isAffectedByPotions()", "effects", "Read entity-wide potion-affectability; distinct from per-effect isPotionApplicable and effect-application events.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#canBeHitWithPotion"),
    t!("LivingEntity", "tickDeath", "void tickDeath()", "living_lifecycle", "Protected per-tick death progression; preserve deathTime increments, delayed removal and client/server timing rather than invoking die again.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#onDeathUpdate"),
    t!("LivingEntity", "getAttribute", "AttributeInstance getAttribute(Holder<Attribute>)", "entity_attributes", "Convert legacy IAttribute identity to a registry Holder and preserve a nullable missing attribute result; return the mutable instance, not only its numeric value.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#getEntityAttribute"),
    t!("LivingEntity", "getAttributes", "AttributeMap getAttributes()", "entity_attributes", "Return the full mutable attribute map; adapt AbstractAttributeMap iteration and registration to the modern AttributeMap.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#getAttributeMap"),
    t!("LivingEntity", "getHealth", "float getHealth()", "living_combat", "Read current health in half-heart units; keep this separate from the max-health attribute and preserve zero/negative death transitions.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#getHealth"),
    t!("LivingEntity", "setHealth", "void setHealth(float)", "living_combat", "Set current health with vanilla clamping and death semantics; do not write the MAX_HEALTH attribute when the source changes current health.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#setHealth"),
    t!("LivingEntity", "getMaxHealth", "float getMaxHealth()", "living_attributes", "Read the effective MAX_HEALTH attribute after modifiers, not the base attribute value.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#getMaxHealth"),
    t!("LivingEntity", "getArmorValue", "int getArmorValue()", "living_combat", "Return the entity's effective armor points; preserve armor attribute modifiers and do not substitute toughness or durability.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#getTotalArmorValue"),
    t!("LivingEntity", "getAbsorptionAmount", "float getAbsorptionAmount()", "living_combat", "Read current absorption hearts independently from health and max health.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#getAbsorptionAmount"),
    t!("LivingEntity", "setAbsorptionAmount", "void setAbsorptionAmount(float)", "living_combat", "Set absorption amount through the modern setter; it is final and may require source override logic to move into an event or another hook.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#setAbsorptionAmount"),
    t!("LivingEntity", "getActiveEffects", "Collection<MobEffectInstance> getActiveEffects()", "effects", "Return the active effect instances, preserving hidden effects and iteration over concurrent effect updates.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#getActivePotionEffects"),
    t!("LivingEntity", "removeAllEffects", "boolean removeAllEffects()", "effects", "Clear every active effect and preserve the modern boolean indicating whether anything was removed.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#clearActivePotions"),
    t!("LivingEntity", "removeEffectNoUpdate", "MobEffectInstance removeEffectNoUpdate(Holder<MobEffect>)", "effects", "Remove and return the effect instance without routing through the normal removal callback; preserve the legacy caller's expected notification/update ordering.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#removeActivePotionEffect"),
    t!("LivingEntity", "getActiveEffectsMap", "Map<Holder<MobEffect>, MobEffectInstance> getActiveEffectsMap()", "effects", "Expose the active-effect map while converting legacy Potion keys to registry Holder keys; do not assume registry object identity is interchangeable with a legacy Potion instance.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#getActivePotionMap"),
    t!("CommonHooks", "canMobEffectBeApplied", "boolean canMobEffectBeApplied(LivingEntity, MobEffectInstance, Entity)", "effects", "Route legacy applicability overrides through the NeoForge MobEffectEvent.Applicable hook; pass null when the legacy method has no source entity and preserve effect-specific cancellation.", "net/neoforged/neoforge/common/CommonHooks.html", "EntityLivingBase#isPotionApplicable"),
    t!("LivingEntity", "onEffectAdded", "void onEffectAdded(MobEffectInstance, Entity)", "effects", "Port the protected callback for a newly applied effect; pass through the source entity when known and preserve client/server side effects.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#onNewPotionEffect"),
    t!("LivingEntity", "onEffectUpdated", "void onEffectUpdated(MobEffectInstance, boolean, Entity)", "effects", "Port effect replacement/upgrade handling; preserve the forced/reapply flag and source entity instead of treating every update as a fresh application.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#onChangedPotionEffect"),
    t!("LivingEntity", "onEffectRemoved", "void onEffectRemoved(MobEffectInstance)", "effects", "Port the finished-effect callback and preserve the removed instance's final amplifier/duration values for cleanup.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#onFinishedPotionEffect"),
    t!("LivingEntity", "getArrowCount", "int getArrowCount()", "living_animation", "Read the synchronized number of arrows stuck in the entity for rendering; this is not projectile inventory.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#getArrowCountInEntity"),
    t!("LivingEntity", "setArrowCount", "void setArrowCount(int)", "living_animation", "Write the synchronized stuck-arrow render count; preserve client update behavior and the modern non-negative bounds.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#setArrowCountInEntity"),
    t!("LivingEntity", "getLastHurtByMob", "LivingEntity getLastHurtByMob()", "entity_combat_state", "Read the last living entity that damaged this entity; this retaliatory attacker is not necessarily the current AI target.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#getRevengeTarget"),
    t!("LivingEntity", "setLastHurtByMob", "void setLastHurtByMob(LivingEntity)", "entity_combat_state", "Set the attacker hint used by retaliation AI; this does not force the active target selector to switch targets.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#setRevengeTarget"),
    t!("LivingEntity", "getLastHurtByMobTimestamp", "int getLastHurtByMobTimestamp()", "entity_combat_state", "Read the game-tick timestamp for the most recent revenge attacker; adapt legacy revengeTimer comparisons as timestamp differences rather than treating this value as elapsed ticks.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#getRevengeTimer"),
    t!("LivingEntity", "getLastHurtMob", "LivingEntity getLastHurtMob()", "entity_combat_state", "Read the most recent living entity this entity attacked; it is distinct from the entity that last damaged this entity.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#getLastAttackedEntity"),
    t!("LivingEntity", "setLastHurtMob", "void setLastHurtMob(Entity)", "entity_combat_state", "Record the entity attacked by this entity for AI and combat bookkeeping; preserve non-living target support.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#setLastAttackedEntity"),
    t!("LivingEntity", "getLastHurtMobTimestamp", "int getLastHurtMobTimestamp()", "entity_combat_state", "Read the game-tick timestamp of the last attack initiated by this entity; adapt the legacy counter as a timestamp comparison.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#getLastAttackedEntityTime"),
    t!("LivingEntity", "getNoActionTime", "int getNoActionTime()", "living_lifecycle", "Read the idle/no-action tick counter; keep it distinct from total entity age and despawn distance.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#getIdleTime"),
    t!("LivingEntity", "setNoActionTime", "void setNoActionTime(int)", "living_lifecycle", "Set the idle/no-action counter with tick units; preserve reset timing used by custom despawn logic.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#setIdleTime"),
    t!("LivingEntity", "getSpeed", "float getSpeed()", "entity_movement", "Read the AI movement speed value used by living-entity travel; do not confuse it with the MOVEMENT_SPEED attribute or current velocity.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#getAIMoveSpeed"),
    t!("LivingEntity", "setSpeed", "void setSpeed(float)", "entity_movement", "Set the AI movement speed control value; translate base attribute changes separately from temporary navigation speed.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#setAIMoveSpeed"),
    t!("LivingEntity", "canBreatheUnderwater", "boolean canBreatheUnderwater()", "entity_environment", "Legacy compatibility query retained as deprecated in 1.21.1; prefer breathing/air supply behavior where possible.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#canBreatheUnderwater"),
    t!("LivingEntity", "isAlive", "boolean isAlive()", "entity_lifecycle", "Check whether the entity is alive and not removed; preserve the difference from merely not being marked removed.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#isEntityAlive"),
    t!("Mob", "canPickUpLoot", "boolean canPickUpLoot()", "equipment", "Read the mob's loot pickup flag; eligibility to take a specific stack is a separate canTakeItem check.", "net/minecraft/world/entity/Mob.html", "EntityLiving#canPickUpLoot"),
    t!("Mob", "setCanPickUpLoot", "void setCanPickUpLoot(boolean)", "equipment", "Enable or disable loot pickup without conflating it with the entity's ability to equip an individual stack.", "net/minecraft/world/entity/Mob.html", "EntityLiving#setCanPickUpLoot"),
    t!("Mob", "canAttackType", "boolean canAttackType(EntityType<?>)", "entity_ai", "Translate the legacy class-based attack filter to registered EntityType identity; preserve subclass matching explicitly when converting Class.isAssignableFrom checks.", "net/minecraft/world/entity/Mob.html", "EntityLiving#canAttackClass"),
    t!("Mob", "isPersistenceRequired", "boolean isPersistenceRequired()", "entity_lifecycle", "Read whether the mob has been marked persistent and exempt from normal despawning.", "net/minecraft/world/entity/Mob.html", "EntityLiving#isNoDespawnRequired"),
    t!("Mob", "setPersistenceRequired", "void setPersistenceRequired()", "entity_lifecycle", "Mark the mob persistent; the modern method has no inverse boolean setter, so clear-persistence source paths need separate despawn-state handling.", "net/minecraft/world/entity/Mob.html", "EntityLiving#enablePersistence"),
    t!("Mob", "isNoAi", "boolean isNoAi()", "entity_ai", "Read the synchronized no-AI state; do not treat an empty GoalSelector as the same condition.", "net/minecraft/world/entity/Mob.html", "EntityLiving#isAIDisabled"),
    t!("Mob", "setNoAi", "void setNoAi(boolean)", "entity_ai", "Toggle the synchronized no-AI flag while preserving goal registration and entity data updates.", "net/minecraft/world/entity/Mob.html", "EntityLiving#setNoAI"),
    t!("Mob", "getPathfindingMalus", "float getPathfindingMalus(PathType)", "entity_ai", "Read the navigation cost for a path type; translate legacy PathNodeType identities and preserve negative malus values that forbid a path.", "net/minecraft/world/entity/Mob.html", "EntityLiving#getPathPriority"),
    t!("Mob", "setPathfindingMalus", "void setPathfindingMalus(PathType, float)", "entity_ai", "Set the navigation cost for a path type; preserve the per-node cost and distinguish negative forbidden paths from high-cost paths.", "net/minecraft/world/entity/Mob.html", "EntityLiving#setPathPriority"),
    t!("Mob", "isLeftHanded", "boolean isLeftHanded()", "entity_animation", "Read the synchronized dominant-hand flag used by held-item presentation and arm animation.", "net/minecraft/world/entity/Mob.html", "EntityLiving#isLeftHanded"),
    t!("Mob", "setLeftHanded", "void setLeftHanded(boolean)", "entity_animation", "Set the synchronized dominant-hand flag without swapping actual main/off-hand inventory contents.", "net/minecraft/world/entity/Mob.html", "EntityLiving#setLeftHanded"),
    t!("Leashable", "isLeashed", "boolean isLeashed()", "leash", "Read whether leash data is currently attached; do not infer this only from a non-null cached holder during delayed attachment.", "net/minecraft/world/entity/Leashable.html", "EntityLiving#getLeashed"),
    t!("Leashable", "getLeashHolder", "Entity getLeashHolder()", "leash", "Resolve and return the live leash holder while preserving null and delayed-holder resolution.", "net/minecraft/world/entity/Leashable.html", "EntityLiving#getLeashHolder"),
    t!("Leashable", "setLeashedTo", "void setLeashedTo(Entity, boolean)", "leash", "Set a holder and explicitly preserve whether the attach packet is broadcast; old sendAttachNotification maps to broadcastPacket.", "net/minecraft/world/entity/Leashable.html", "EntityLiving#setLeashHolder"),
    t!("Leashable", "dropLeash", "void dropLeash(boolean, boolean)", "leash", "Preserve old sendPacket and dropLead flags as broadcastPacket and dropItem; avoid unconditional lead drops when the source requested a silent detach.", "net/minecraft/world/entity/Leashable.html", "EntityLiving#clearLeashed"),
    t!("LivingEntity", "addEffect", "boolean addEffect(MobEffectInstance, Entity)", "effects", "Preserve source entity, hidden effects, ambient flags and application events.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#addPotionEffect"),
    t!("LivingEntity", "removeEffect", "boolean removeEffect(MobEffect)", "effects", "Remove by registered MobEffect and preserve removal callbacks.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#removePotionEffect"),
    t!("LivingEntity", "hasEffect", "boolean hasEffect(MobEffect)", "effects", "Query active effect by registered effect identity.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#isPotionActive"),
    t!("LivingEntity", "getEffect", "MobEffectInstance getEffect(MobEffect)", "effects", "Return the active effect instance or null; preserve duration/amplifier checks.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#getActivePotionEffect"),
    t!("LivingEntity", "getItemInHand", "ItemStack getItemInHand(InteractionHand)", "equipment", "Hand selection is explicit; main hand is not always the intended source slot.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#getHeldItem; EntityPlayer#getHeldItem; EntityArmorStand#getHeldItem"),
    t!("LivingEntity", "getItemBySlot", "ItemStack getItemBySlot(EquipmentSlot)", "equipment", "Translate legacy numeric armor slots to EquipmentSlot.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#getEquipmentInSlot; EntityArmorStand#getCurrentArmor; EntityArmorStand#getEquipmentInSlot; EntityArmorStand#getItemStackFromSlot"),
    t!("LivingEntity", "setItemSlot", "void setItemSlot(EquipmentSlot, ItemStack)", "equipment", "Preserve equipment-change events and item attribute modifier refresh.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#setCurrentItemOrArmor; EntityArmorStand#setCurrentItemOrArmor; EntityArmorStand#setItemStackToSlot"),
    t!("LivingEntity", "swing", "void swing(InteractionHand)", "living_animation", "Map hand and preserve swing animation/network packet behavior.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#swingItem"),
    t!("LivingEntity", "knockback", "void knockback(double, double, double)", "living_combat", "Preserve source direction, strength and knockback resistance.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#knockBack"),
    t!("LivingEntity", "startUsingItem", "void startUsingItem(InteractionHand)", "item_lifecycle", "Starts item use for the selected hand and synchronizes use state.", "net/minecraft/world/entity/LivingEntity.html", "Item#onItemRightClick"),
    t!("LivingEntity", "stopUsingItem", "void stopUsingItem()", "item_lifecycle", "Stop active use and invoke the held item's releaseUsing behavior.", "net/minecraft/world/entity/LivingEntity.html", "Item#onPlayerStoppedUsing"),
    t!("LivingEntity", "getUseItem", "ItemStack getUseItem()", "item_lifecycle", "Return the current use stack, which may not be the current main-hand stack.", "net/minecraft/world/entity/LivingEntity.html", "Item#getMaxItemUseDuration"),
    t!("Mob", "registerGoals", "void registerGoals()", "entity_ai", "Register Goal instances with explicit priority and target selector ordering.", "net/minecraft/world/entity/Mob.html", "EntityLiving#initEntityAI; AbstractHorse#initEntityAI"),
    t!("Mob", "createAttributes", "AttributeSupplier.Builder createAttributes()", "living_attributes", "Declare default attributes during entity type attribute registration.", "net/minecraft/world/entity/Mob.html", "EntityLiving#applyEntityAttributes; EntityHorse#applyEntityAttributes; EntityWolf#applyEntityAttributes; EntityZombie#applyEntityAttributes; AbstractHorse#applyEntityAttributes"),
    t!("Mob", "finalizeSpawn", "SpawnGroupData finalizeSpawn(ServerLevelAccessor, DifficultyInstance, MobSpawnType, SpawnGroupData)", "spawning", "Preserve spawn reason, local difficulty and group data.", "net/minecraft/world/entity/Mob.html", "EntityLiving#onInitialSpawn; EntityHorse#onSpawnWithEgg; EntityHorse#onInitialSpawn; AbstractHorse#onInitialSpawn"),
    t!("Mob", "checkSpawnRules", "boolean checkSpawnRules(LevelAccessor, MobSpawnType)", "spawning", "Use SpawnPlacements and preserve spawn reason/light/difficulty restrictions.", "net/minecraft/world/entity/Mob.html", "EntityLiving#getCanSpawnHere; EntityHorse#getCanSpawnHere; EntityAnimal#getCanSpawnHere"),
    t!("Mob", "setTarget", "void setTarget(LivingEntity)", "entity_ai", "Preserve target selector callbacks and last-hurt-by state.", "net/minecraft/world/entity/Mob.html", "EntityLiving#setAttackTarget; EntityWolf#setAttackTarget"),
    t!("Mob", "getTarget", "LivingEntity getTarget()", "entity_ai", "Current combat target is distinct from revenge/last-attacker state.", "net/minecraft/world/entity/Mob.html", "EntityLiving#getAttackTarget"),
    t!("Mob", "getNavigation", "PathNavigation getNavigation()", "entity_ai", "Use the appropriate ground/flying/water navigation implementation.", "net/minecraft/world/entity/Mob.html", "EntityLiving#getNavigator"),
    t!("Mob", "getSensing", "Sensing getSensing()", "entity_ai", "Preserve cached visibility checks and selector tick timing.", "net/minecraft/world/entity/Mob.html", "EntityLiving#getEntitySenses"),
    t!("Mob", "getMoveControl", "MoveControl getMoveControl()", "entity_ai", "Port movement helper logic to MoveControl operations.", "net/minecraft/world/entity/Mob.html", "EntityLiving#getMoveHelper"),
    t!("Mob", "getLookControl", "LookControl getLookControl()", "entity_ai", "Port look helper logic with rotation limits and desired look position.", "net/minecraft/world/entity/Mob.html", "EntityLiving#getLookHelper"),
    t!("Mob", "removeWhenFarAway", "boolean removeWhenFarAway(double)", "entity_lifecycle", "Adapt legacy canDespawn() to the distance-aware despawn predicate; preserve persistence, breeding state, player proximity and species-specific exceptions.", "net/minecraft/world/entity/Mob.html", "EntityAnimal#canDespawn; EntityLiving#canDespawn"),
    t!("PathfinderMob", "getWalkTargetValue", "float getWalkTargetValue(BlockPos)", "entity_ai", "Translate legacy block path weight into modern walk-target scoring; preserve biome/light/food/water context used by the source implementation.", "net/minecraft/world/entity/PathfinderMob.html", "EntityCreature#getBlockPathWeight"),
    t!("PathfinderMob", "getWalkTargetValue", "float getWalkTargetValue(BlockPos, LevelReader)", "entity_ai", "Use the world-aware walk-target scoring overload when the original logic reads biome, light, fluid or block state from the source world.", "net/minecraft/world/entity/PathfinderMob.html", "EntityAnimal#getBlockPathWeight"),
    t!("PathfinderMob", "followLeashSpeed", "double followLeashSpeed()", "leash", "Preserve custom movement speed while following a leash holder; keep the protected override inside the entity subclass.", "net/minecraft/world/entity/PathfinderMob.html", "EntityCreature#followLeashSpeed"),
    t!("Mob", "restrictTo", "void restrictTo(BlockPos, int)", "home_restriction", "Set home/restriction center and radius; preserve radius units and avoid confusing home restriction with the navigation target.", "net/minecraft/world/entity/Mob.html", "EntityCreature#setHomePosAndDistance"),
    t!("Mob", "getRestrictCenter", "BlockPos getRestrictCenter()", "home_restriction", "Return configured home center; preserve absent-home state through hasRestriction rather than treating BlockPos.ZERO as absent.", "net/minecraft/world/entity/Mob.html", "EntityCreature#getHomePosition"),
    t!("Mob", "getRestrictRadius", "float getRestrictRadius()", "home_restriction", "Return configured home radius in blocks; preserve float comparison behavior when old code uses maximum home distance.", "net/minecraft/world/entity/Mob.html", "EntityCreature#getMaximumHomeDistance"),
    t!("Mob", "hasRestriction", "boolean hasRestriction()", "home_restriction", "Check whether a home restriction is configured; do not infer it from a non-zero center coordinate.", "net/minecraft/world/entity/Mob.html", "EntityCreature#hasHome"),
    t!("Mob", "isWithinRestriction", "boolean isWithinRestriction()", "home_restriction", "Test current block position against the home restriction and preserve the legacy radius boundary comparison.", "net/minecraft/world/entity/Mob.html", "EntityCreature#isWithinHomeDistanceCurrentPosition"),
    t!("Mob", "isWithinRestriction", "boolean isWithinRestriction(BlockPos)", "home_restriction", "Test an explicit position against configured home restriction and preserve exact BlockPos input.", "net/minecraft/world/entity/Mob.html", "EntityCreature#isWithinHomeDistanceFromPosition"),
    t!("Mob", "clearRestriction", "void clearRestriction()", "home_restriction", "Remove the home restriction entirely; do not replace it with a radius-zero restriction at the old center.", "net/minecraft/world/entity/Mob.html", "EntityCreature#detachHome"),
    t!("Mob", "checkDespawn", "void checkDespawn()", "entity_lifecycle", "Port the old despawn routine as the modern periodic despawn check; preserve persistence, player-distance, peaceful difficulty and custom canDespawn conditions.", "net/minecraft/world/entity/Mob.html", "EntityLiving#despawnEntity"),
    t!("Mob", "getJumpControl", "JumpControl getJumpControl()", "entity_ai", "Translate EntityJumpHelper operations to JumpControl while preserving jump scheduling and the distinction from direct jump velocity.", "net/minecraft/world/entity/Mob.html", "EntityLiving#getJumpHelper"),
    t!("Mob", "getHeadRotSpeed", "int getHeadRotSpeed()", "entity_animation", "Convert the legacy horizontal-facing turn limit to modern head rotation speed; preserve degree units and subtype overrides.", "net/minecraft/world/entity/Mob.html", "EntityLiving#getHorizontalFaceSpeed"),
    t!("Mob", "lookAt", "void lookAt(Entity, float, float)", "entity_ai", "Preserve target and independent yaw/pitch turn limits when adapting faceEntity; modern parameter names use Y/X rotation.", "net/minecraft/world/entity/Mob.html", "EntityLiving#faceEntity"),
    t!("Mob", "getMaxFallDistance", "int getMaxFallDistance()", "entity_physics", "Translate the mob's custom maximum safe fall distance and retain subtype overrides.", "net/minecraft/world/entity/Mob.html", "EntityLiving#getMaxFallHeight"),
    t!("Mob", "checkSpawnObstruction", "boolean checkSpawnObstruction(LevelReader)", "spawning", "Adapt the legacy current-world collision check to a level-aware spawn obstruction test; preserve collision/fluid checks without invoking the full spawn-rule pipeline.", "net/minecraft/world/entity/Mob.html", "EntityLiving#isNotColliding"),
    t!("Mob", "getLootTable", "ResourceKey<LootTable> getLootTable()", "loot", "Convert nullable legacy ResourceLocation into a ResourceKey in the loot-table registry; preserve per-entity selection and seeded loot behavior.", "net/minecraft/world/entity/Mob.html", "EntityLiving#getLootTable"),
    t!("LivingEntity", "dropEquipment", "void dropEquipment()", "loot", "Migrate equipment-slot iteration and drop chances; modern hook no longer receives recentlyHit/lootingModifier, so preserve those from surrounding death context if required.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#dropEquipment; EntityLiving#dropEquipment"),
    t!("Mob", "dropCustomDeathLoot", "void dropCustomDeathLoot(ServerLevel, DamageSource, boolean)", "loot", "Migrate custom per-mob item drops from dropFewItems; adapt old looting modifier from the damage/loot context, without duplicating equipment or loot-table drops.", "net/minecraft/world/entity/Mob.html", "EntityLivingBase#dropFewItems; EntityLiving#dropFewItems"),
    t!("LivingEntity", "dropAllDeathLoot", "void dropAllDeathLoot(ServerLevel, DamageSource)", "loot", "Whole death-loot orchestration hook; adapt legacy recently-hit/looting/DamageSource inputs and do not invoke loot-table/equipment/custom-drop stages a second time.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#dropLoot; EntityLiving#dropLoot"),
    t!("Goal", "canUse", "boolean canUse()", "entity_ai", "Initial goal eligibility; do not conflate with canContinueToUse.", "net/minecraft/world/entity/ai/goal/Goal.html", "EntityAIBase#shouldExecute"),
    t!("Goal", "canContinueToUse", "boolean canContinueToUse()", "entity_ai", "Continuation predicate is evaluated after the goal starts.", "net/minecraft/world/entity/ai/goal/Goal.html", "EntityAIBase#shouldContinueExecuting"),
    t!("Goal", "start", "void start()", "entity_ai", "One-time start effects; preserve selector scheduling.", "net/minecraft/world/entity/ai/goal/Goal.html", "EntityAIBase#startExecuting"),
    t!("Goal", "stop", "void stop()", "entity_ai", "Cleanup and navigation cancellation; preserve reset timing.", "net/minecraft/world/entity/ai/goal/Goal.html", "EntityAIBase#resetTask"),
    t!("Goal", "tick", "void tick()", "entity_ai", "Per-tick goal behavior; preserve selector order and tick cadence.", "net/minecraft/world/entity/ai/goal/Goal.html", "EntityAIBase#updateTask"),
    t!("Goal", "setFlags", "void setFlags(EnumSet<Goal.Flag>)", "entity_ai", "Translate legacy mutex bits to MOVE/LOOK/JUMP/TARGET flags.", "net/minecraft/world/entity/ai/goal/Goal.html", "EntityAIBase#setMutexBits"),

    // Level, chunks, biome, weather and redstone.
    t!("Level", "setBlock", "boolean setBlock(BlockPos, BlockState, int)", "world", "Update flags control client sync, neighbor notifications and block entity updates.", "net/minecraft/world/level/Level.html", "World#setBlock; World#setBlockState"),
    t!("Level", "getBlockState", "BlockState getBlockState(BlockPos)", "world", "Returns immutable BlockState; replace metadata/material checks with properties/tags.", "net/minecraft/world/level/Level.html", "World#getBlock; World#getBlockState"),
    t!("Level", "removeBlock", "boolean removeBlock(BlockPos, boolean)", "world", "Preserve moving flag and block entity removal/update behavior.", "net/minecraft/world/level/Level.html", "World#setBlockToAir"),
    t!("Level", "destroyBlock", "boolean destroyBlock(BlockPos, boolean, Entity, int)", "world", "Preserve drops, breaker entity and recursion guard behavior.", "net/minecraft/world/level/Level.html", "World#destroyBlock"),
    t!("Level", "hasChunkAt", "boolean hasChunkAt(BlockPos)", "world", "Use non-loading checks when source only tested loaded chunks.", "net/minecraft/world/level/Level.html", "World#isBlockLoaded; World#blockExists; World#chunkExists"),
    t!("Level", "getChunk", "LevelChunk getChunk(int, int)", "world", "Explicitly choose whether chunk lookup may load missing chunks.", "net/minecraft/world/level/Level.html", "World#getChunk; World#getChunkFromChunkCoords"),
    t!("Level", "addFreshEntity", "boolean addFreshEntity(Entity)", "world", "Respects entity validity, side and level insertion rules.", "net/minecraft/world/level/Level.html", "World#spawnEntityInWorld; World#addWeatherEffect; WorldServer#addWeatherEffect"),
    t!("Level", "playSound", "void playSound(Player, BlockPos, SoundEvent, SoundSource, float, float)", "audio", "Preserve excluded/recipient player, sound category, volume and pitch.", "net/minecraft/world/level/Level.html", "World#playSoundAtEntity; World#playSoundEffect; World#playSoundToNearExcept"),
    t!("Level", "addParticle", "void addParticle(ParticleOptions, double, double, double, double, double, double)", "particles", "Client-only particle addition; server broadcasts use sendParticles.", "net/minecraft/world/level/Level.html", "World#spawnParticle"),
    t!("Level", "getGameTime", "long getGameTime()", "world", "Total game time is distinct from daylight-cycle time.", "net/minecraft/world/level/Level.html", "World#getTotalWorldTime"),
    t!("Level", "getDayTime", "long getDayTime()", "world", "Dimension-local day time; preserve daylight-cycle behavior.", "net/minecraft/world/level/Level.html", "World#getWorldTime"),
    t!("Level", "hasNeighborSignal", "boolean hasNeighborSignal(BlockPos)", "redstone", "Neighbor signal predicate is distinct from direct signal strength.", "net/minecraft/world/level/Level.html", "World#isBlockPowered"),
    t!("Level", "getSignal", "int getSignal(BlockPos, Direction)", "redstone", "Read signal strength from a specific neighbor direction.", "net/minecraft/world/level/Level.html", "World#getStrongPower"),
    t!("Level", "scheduleTick", "void scheduleTick(BlockPos, Block, int)", "block_updates", "Preserve delay and target tick scheduling rules.", "net/minecraft/world/level/Level.html", "World#scheduleBlockUpdate; WorldServer#scheduleBlockUpdate; WorldServer#scheduleUpdate"),
    t!("Level", "sendBlockUpdated", "void sendBlockUpdated(BlockPos, BlockState, BlockState, int)", "networking", "Update flags govern state packet and neighbor propagation.", "net/minecraft/world/level/Level.html", "World#markBlockForUpdate"),
    t!("Level", "getBlockEntity", "BlockEntity getBlockEntity(BlockPos)", "block_entity", "Returns the currently attached block entity or null; preserve unloaded chunk behavior.", "net/minecraft/world/level/Level.html", "World#getTileEntity"),
    t!("Level", "setBlockEntity", "void setBlockEntity(BlockEntity)", "block_entity", "Attach entity at its BlockPos and ensure state/type compatibility.", "net/minecraft/world/level/Level.html", "World#setTileEntity"),
    t!("Level", "getBiome", "Holder<Biome> getBiome(BlockPos)", "biomes", "Use holder/key identity and climate settings rather than raw Biome singleton checks.", "net/minecraft/world/level/Level.html", "World#getBiomeGenForCoords; World#getBiomeForCoordsBody; World#getBiome"),
    t!("Level", "getHeightmapPos", "BlockPos getHeightmapPos(Heightmap.Types, BlockPos)", "world", "Select the correct heightmap type: motion blocking, ocean floor, world surface, etc.", "net/minecraft/world/level/Level.html", "World#getTopSolidOrLiquidBlock; World#getPrecipitationHeight"),
    t!("Level", "getCurrentDifficultyAt", "DifficultyInstance getCurrentDifficultyAt(BlockPos)", "world", "Local difficulty depends on inhabited time and world difficulty.", "net/minecraft/world/level/Level.html", "World#getDifficultyForLocation"),
    t!("Level", "isRaining", "boolean isRaining()", "world_weather", "Preserve dimension weather and biome precipitation distinctions.", "net/minecraft/world/level/Level.html", "World#isRaining"),
    t!("Level", "isThundering", "boolean isThundering()", "world_weather", "Preserve thunder state independent from rain level.", "net/minecraft/world/level/Level.html", "World#isThundering"),
    t!("Level", "getRainLevel", "float getRainLevel(float)", "world_weather", "The argument is partial tick; preserve interpolation.", "net/minecraft/world/level/Level.html", "World#getRainStrength"),
    t!("Level", "getThunderLevel", "float getThunderLevel(float)", "world_weather", "The argument is partial tick; preserve interpolation.", "net/minecraft/world/level/Level.html", "World#getThunderStrength"),
    t!("ServerLevel", "sendParticles", "int sendParticles(ServerPlayer, ParticleOptions, boolean, double, double, double, int, double, double, double, double)", "particles", "Broadcast particles to selected recipients with server-authoritative position/count.", "net/minecraft/server/level/ServerLevel.html", "World#spawnParticle; WorldServer#spawnParticle"),
    t!("LevelChunk", "getBlockState", "BlockState getBlockState(BlockPos)", "chunk", "Prefer Level access where load and heightmap side effects matter.", "net/minecraft/world/level/chunk/LevelChunk.html", "Chunk#getBlockState"),
    t!("LevelChunk", "setBlockState", "BlockState setBlockState(BlockPos, BlockState, boolean)", "chunk", "Direct chunk writes bypass some level update paths; use only when preserving chunk-internal behavior.", "net/minecraft/world/level/chunk/LevelChunk.html", "Chunk#setBlockState"),
    t!("WorldBorder", "isWithinBounds", "boolean isWithinBounds(BlockPos)", "world", "Use world border APIs rather than hard-coded coordinate limits.", "net/minecraft/world/level/border/WorldBorder.html", "WorldBorder#contains; World#isInsideBorder"),

    // Block entities and persistence.
    t!("BlockEntity", "loadAdditional", "void loadAdditional(CompoundTag, HolderLookup.Provider)", "persistence", "Modern data loading receives a registry lookup provider; do not replace base load behavior.", "net/minecraft/world/level/block/entity/BlockEntity.html", "TileEntity#readFromNBT"),
    t!("BlockEntity", "saveAdditional", "void saveAdditional(CompoundTag, HolderLookup.Provider)", "persistence", "Write only custom fields and preserve registry-aware serialization.", "net/minecraft/world/level/block/entity/BlockEntity.html", "TileEntity#writeToNBT"),
    t!("BlockEntity", "getUpdatePacket", "ClientboundBlockEntityDataPacket getUpdatePacket()", "networking", "Provide client update data separately from disk save data.", "net/minecraft/world/level/block/entity/BlockEntity.html", "TileEntity#getDescriptionPacket"),
    t!("BlockEntity", "getUpdateTag", "CompoundTag getUpdateTag(HolderLookup.Provider)", "networking", "Only serialize client-visible state; don't expose private persistent data.", "net/minecraft/world/level/block/entity/BlockEntity.html", "TileEntity#getUpdateTag"),
    t!("BlockEntity", "handleUpdateTag", "void handleUpdateTag(CompoundTag, HolderLookup.Provider)", "networking", "Apply client update data without overwriting server-only state.", "net/minecraft/world/level/block/entity/BlockEntity.html", "TileEntity#handleUpdateTag"),
    t!("BlockEntity", "setRemoved", "void setRemoved()", "block_entity", "Invalidate capabilities and stop tick/render participation on removal.", "net/minecraft/world/level/block/entity/BlockEntity.html", "TileEntity#invalidate"),
    t!("BlockEntity", "setChanged", "void setChanged()", "block_entity", "Mark chunk data dirty; request client updates where required.", "net/minecraft/world/level/block/entity/BlockEntity.html", "TileEntity#markDirty"),
    t!("BlockEntity", "onLoad", "void onLoad()", "block_entity", "Runs after attachment/load; preserve once-only initialization.", "net/minecraft/world/level/block/entity/BlockEntity.html", "TileEntity#validate"),
    t!("BlockEntity", "getBlockPos", "BlockPos getBlockPos()", "block_entity", "Use the canonical position rather than storing duplicate coordinates.", "net/minecraft/world/level/block/entity/BlockEntity.html", "TileEntity#getPos"),
    t!("BlockEntity", "getLevel", "Level getLevel()", "block_entity", "Can be null before attachment or after removal.", "net/minecraft/world/level/block/entity/BlockEntity.html", "TileEntity#getWorldObj"),
    t!("BlockEntity", "getBlockState", "BlockState getBlockState()", "block_entity", "Do not substitute this object-returning getter for legacy integer metadata. Convert the current state with the source mod's explicit metadata/property codec; metadata is not a modern state-list index.", "net/minecraft/world/level/block/entity/BlockEntity.html", ""),

    // Inventories, fluids, energy and capabilities.
    t!("Nameable", "getName", "Component getName()", "inventory_identity", "Convert legacy string names to Component; preserve custom-name versus translation-key behavior.", "net/minecraft/world/Nameable.html", "IWorldNameable#getName"),
    t!("Nameable", "getDisplayName", "Component getDisplayName()", "inventory_identity", "Return the rendered display Component, preserving custom names and translation components rather than converting to plain strings.", "net/minecraft/world/Nameable.html", "IWorldNameable#getDisplayName"),
    t!("Nameable", "hasCustomName", "boolean hasCustomName()", "inventory_identity", "Check whether an explicit custom name is present; do not treat a default translation key as custom.", "net/minecraft/world/Nameable.html", "IWorldNameable#hasCustomName"),
    t!("WorldlyContainer", "getSlotsForFace", "int[] getSlotsForFace(Direction)", "inventory_sided", "Preserve exact per-side slot index array and Direction conversion; slot numbers are relative to the underlying inventory, not the filtered wrapper.", "net/minecraft/world/WorldlyContainer.html", "ISidedInventory#getSlotsForFace"),
    t!("WorldlyContainer", "canPlaceItemThroughFace", "boolean canPlaceItemThroughFace(int, ItemStack, Direction)", "inventory_sided", "Adapt side-sensitive insertion rules and preserve queried slot, full stack and face; this is not equivalent to IItemHandler#isItemValid without a side wrapper.", "net/minecraft/world/WorldlyContainer.html", "ISidedInventory#canInsertItem"),
    t!("WorldlyContainer", "canTakeItemThroughFace", "boolean canTakeItemThroughFace(int, ItemStack, Direction)", "inventory_sided", "Adapt side-sensitive extraction rules and preserve queried slot, stack and face; actual extraction still runs through the inventory's removal operation.", "net/minecraft/world/WorldlyContainer.html", "ISidedInventory#canExtractItem"),
    t!("IItemHandler", "getSlots", "int getSlots()", "inventory", "Expose a stable slot count; do not assume a backing Container exists.", "net/neoforged/neoforge/items/IItemHandler.html", ""),
    t!("IItemHandler", "getStackInSlot", "ItemStack getStackInSlot(int)", "inventory", "Return a safe stack view/copy according to handler contract.", "net/neoforged/neoforge/items/IItemHandler.html", ""),
    t!("IItemHandler", "insertItem", "ItemStack insertItem(int, ItemStack, boolean)", "inventory", "Return the remaining stack; simulate must not mutate inventory.", "net/neoforged/neoforge/items/IItemHandler.html", ""),
    t!("IItemHandler", "extractItem", "ItemStack extractItem(int, int, boolean)", "inventory", "Simulated extraction must not mutate inventory; honor slot and item limits.", "net/neoforged/neoforge/items/IItemHandler.html", ""),
    t!("IItemHandler", "getSlotLimit", "int getSlotLimit(int)", "inventory", "Per-slot limits may differ from the inventory-wide stack limit.", "net/neoforged/neoforge/items/IItemHandler.html", ""),
    t!("IItemHandler", "isItemValid", "boolean isItemValid(int, ItemStack)", "inventory", "Slot validity is independent of current slot contents.", "net/neoforged/neoforge/items/IItemHandler.html", ""),
    t!("IFluidHandler", "getTanks", "int getTanks()", "fluids", "Tank count and per-tank properties should be preserved.", "net/neoforged/neoforge/fluids/capability/IFluidHandler.html", "IFluidHandler#getTankProperties"),
    t!("IFluidHandler", "getFluidInTank", "FluidStack getFluidInTank(int)", "fluids", "Return the contents of an indexed tank without mutating it.", "net/neoforged/neoforge/fluids/capability/IFluidHandler.html", "IFluidHandler#getTankProperties"),
    t!("IFluidHandler", "getTankCapacity", "int getTankCapacity(int)", "fluids", "Capacity is per tank and uses Forge/NeoForge fluid units.", "net/neoforged/neoforge/fluids/capability/IFluidHandler.html", "IFluidHandler#getTankProperties"),
    t!("IFluidHandler", "fill", "int fill(FluidStack, FluidAction)", "fluids", "EXECUTE mutates; SIMULATE must be side-effect free.", "net/neoforged/neoforge/fluids/capability/IFluidHandler.html", "IFluidHandler#fill"),
    t!("IFluidHandler", "drain", "FluidStack drain(FluidStack, FluidAction)", "fluids", "Preserve exact fluid matching and simulation semantics.", "net/neoforged/neoforge/fluids/capability/IFluidHandler.html", "IFluidHandler#drain"),
    t!("IFluidHandler", "drain", "FluidStack drain(int, FluidAction)", "fluids", "Amount-based drain may choose the available fluid; stack-based drain must match fluid identity.", "net/neoforged/neoforge/fluids/capability/IFluidHandler.html", "IFluidHandler#drain"),
    t!("IEnergyStorage", "receiveEnergy", "int receiveEnergy(int, boolean)", "energy", "The boolean selects simulation; preserve Forge Energy units.", "net/neoforged/neoforge/energy/IEnergyStorage.html", "IEnergyStorage#receiveEnergy"),
    t!("IEnergyStorage", "extractEnergy", "int extractEnergy(int, boolean)", "energy", "The boolean selects simulation; preserve max extraction and storage rules.", "net/neoforged/neoforge/energy/IEnergyStorage.html", "IEnergyStorage#extractEnergy"),
    t!("IEnergyStorage", "getEnergyStored", "int getEnergyStored()", "energy", "Return stored energy, not capacity or transfer rate.", "net/neoforged/neoforge/energy/IEnergyStorage.html", "IEnergyStorage#getEnergyStored"),
    t!("IEnergyStorage", "getMaxEnergyStored", "int getMaxEnergyStored()", "energy", "Return capacity, not the current stored value.", "net/neoforged/neoforge/energy/IEnergyStorage.html", "IEnergyStorage#getMaxEnergyStored"),
    t!("RegisterCapabilitiesEvent", "registerBlock", "void registerBlock(Capability<T>, BlockCapability<T, C>, BlockCapability.Collector<T, C>, Block...)", "capabilities", "Register typed block capabilities during the capability registration event.", "net/neoforged/neoforge/capabilities/RegisterCapabilitiesEvent.html", "CapabilityManager#register; ICapabilityProvider#getCapability"),
    t!("RegisterCapabilitiesEvent", "registerItem", "void registerItem(Capability<T>, ItemCapability<T, C>, ItemCapability.Collector<T, C>, Item...)", "capabilities", "Register typed item capabilities; avoid per-stack legacy provider construction at arbitrary times.", "net/neoforged/neoforge/capabilities/RegisterCapabilitiesEvent.html", "CapabilityManager#register; ICapabilityProvider#getCapability"),

    // Registries, events and networking.
    t!("DeferredRegister", "register", "RegistryObject<T> register(String, Supplier<? extends T>)", "registration", "Create deferred registry entries from stable names and suppliers.", "net/neoforged/neoforge/registries/DeferredRegister.html", "GameRegistry#registerItem; GameRegistry#registerBlock"),
    t!("DeferredRegister", "register", "void register(IEventBus)", "registration", "Attach the deferred register to the mod event bus during construction.", "net/neoforged/neoforge/registries/DeferredRegister.html", "GameRegistry#registerItem; GameRegistry#registerBlock"),
    t!("RegisterEvent", "register", "void register(ResourceKey<? extends Registry<T>>, ResourceLocation, Supplier<T>)", "registration", "Register by registry key and ResourceLocation during the registration event.", "net/neoforged/neoforge/registries/RegisterEvent.html", "GameRegistry#register; Block#registerBlocks"),
    t!("IEventBus", "addListener", "void addListener(Consumer<E>)", "events", "Register typed listeners on the correct mod or game event bus.", "net/neoforged/bus/api/IEventBus.html", "EventBus#register"),
    t!("IEventBus", "register", "void register(Object)", "events", "Register annotated subscribers on the correct bus; static subscribers need lifecycle care.", "net/neoforged/bus/api/IEventBus.html", "MinecraftForge#EVENT_BUS; EventBus#register"),
    t!("IEventBus", "post", "boolean post(Event)", "events", "Preserve cancellation and event result handling; post on the intended bus.", "net/neoforged/bus/api/IEventBus.html", "EventBus#post"),
    t!("CustomPacketPayload", "type", "Type<? extends CustomPacketPayload> type()", "networking", "Payload type is a stable namespaced identifier used by registration and codec dispatch.", "net/minecraft/network/protocol/common/custom/CustomPacketPayload.html", "IMessage"),
    t!("PayloadRegistrar", "playToServer", "void playToServer(Type<T>, StreamCodec<? super RegistryFriendlyByteBuf,T>, handler)", "networking", "Register a typed client-to-server payload with validation and thread scheduling.", "net/neoforged/neoforge/network/registration/PayloadRegistrar.html", "SimpleNetworkWrapper#sendToServer; IMessageHandler#onMessage"),
    t!("PayloadRegistrar", "playToClient", "void playToClient(Type<T>, StreamCodec<? super RegistryFriendlyByteBuf,T>, handler)", "networking", "Register a typed server-to-client payload and validate recipient/direction.", "net/neoforged/neoforge/network/registration/PayloadRegistrar.html", "SimpleNetworkWrapper#sendTo; SimpleNetworkWrapper#sendToAll"),
    t!("PacketDistributor", "sendToPlayer", "void sendToPlayer(ServerPlayer, CustomPacketPayload)", "networking", "Distribute a payload to a specific server player.", "net/neoforged/neoforge/network/PacketDistributor.html", "SimpleNetworkWrapper#sendTo"),
    t!("PacketDistributor", "sendToServer", "void sendToServer(CustomPacketPayload)", "networking", "Send a client payload to server; server handler must validate the sender.", "net/neoforged/neoforge/network/PacketDistributor.html", "SimpleNetworkWrapper#sendToServer"),
    t!("PacketDistributor", "sendToAllPlayers", "void sendToAllPlayers(CustomPacketPayload)", "networking", "Broadcast to connected players and preserve level/dimension filtering where required.", "net/neoforged/neoforge/network/PacketDistributor.html", "SimpleNetworkWrapper#sendToAll"),
    t!("StreamCodec", "encode", "void encode(B, V)", "networking", "Encode fields in the same order expected by decode and validate bounds.", "net/minecraft/network/codec/StreamCodec.html", "IMessage#toBytes; PacketBuffer#writeItemStackToBuffer; PacketBuffer#writeChatComponent; PacketBuffer#writeTextComponent"),
    t!("StreamCodec", "decode", "V decode(B)", "networking", "Decode a typed payload and validate lengths, enum ordinals and registry references.", "net/minecraft/network/codec/StreamCodec.html", "IMessage#fromBytes; PacketBuffer#readItemStackFromBuffer; PacketBuffer#readChatComponent; PacketBuffer#readTextComponent"),

    // Menus, slots and recipes.
    t!("Container", "getContainerSize", "int getContainerSize()", "inventory", "Return the number of addressable inventory slots; preserve the distinction between storage slots and menu/quick-access slots.", "net/minecraft/world/Container.html", "IInventory#getSizeInventory"),
    t!("Container", "getItem", "ItemStack getItem(int)", "inventory", "Read the stack at an inventory index; the returned stack is live container content, so do not mutate it without setItem/setChanged semantics.", "net/minecraft/world/Container.html", "IInventory#getStackInSlot"),
    t!("Container", "setItem", "void setItem(int, ItemStack)", "inventory", "Replace the complete stack in a slot; this is not an insertion/remainder operation. Preserve legacy count clamping and change notifications.", "net/minecraft/world/Container.html", "IInventory#setInventorySlotContents"),
    t!("Container", "removeItem", "ItemStack removeItem(int, int)", "inventory", "Extract up to the requested count while preserving inventory callbacks and splitting semantics.", "net/minecraft/world/Container.html", "IInventory#decrStackSize"),
    t!("Container", "removeItemNoUpdate", "ItemStack removeItemNoUpdate(int)", "inventory", "Remove the entire slot stack without a normal change notification; preserve the source distinction from decrStackSize.", "net/minecraft/world/Container.html", "IInventory#removeStackFromSlot"),
    t!("Container", "getMaxStackSize", "int getMaxStackSize()", "inventory", "Return the container-wide maximum stack size; per-slot limits may still be narrower.", "net/minecraft/world/Container.html", "IInventory#getInventoryStackLimit"),
    t!("Container", "canPlaceItem", "boolean canPlaceItem(int, ItemStack)", "inventory", "Validate item placement in the specified slot; do not confuse this with sided automation insertion or a menu Slot predicate.", "net/minecraft/world/Container.html", "IInventory#isItemValidForSlot"),
    t!("Container", "isEmpty", "boolean isEmpty()", "inventory", "Check every storage slot and preserve empty-stack semantics; do not infer emptiness from slot count.", "net/minecraft/world/Container.html", "IInventory#isEmpty"),
    t!("Container", "clearContent", "void clearContent()", "inventory", "Clear all inventory stacks and preserve setChanged/dirty notifications expected by the backing container.", "net/minecraft/world/Container.html", "IInventory#clear"),
    t!("Container", "setChanged", "void setChanged()", "inventory", "Mark backing inventory state dirty; this does not send menu slot packets by itself.", "net/minecraft/world/Container.html", "IInventory#markDirty"),
    t!("Container", "stillValid", "boolean stillValid(Player)", "inventory_lifecycle", "Preserve player-specific usability checks, distance/ownership and world validity; menu validity is not simply block identity.", "net/minecraft/world/Container.html", "IInventory#isUsableByPlayer"),
    t!("Container", "startOpen", "void startOpen(Player)", "inventory_lifecycle", "Preserve per-player open hooks and viewer counts; this may trigger chest sounds or lock/viewer behavior.", "net/minecraft/world/Container.html", "IInventory#openInventory"),
    t!("Container", "stopOpen", "void stopOpen(Player)", "inventory_lifecycle", "Preserve close hooks and viewer counts when the final player stops viewing; do not substitute AbstractContainerMenu#removed.", "net/minecraft/world/Container.html", "IInventory#closeInventory"),
    t!("ContainerData", "get", "int get(int)", "menus", "Expose synchronized integer data such as furnace progress; preserve field indices and signed integer interpretation.", "net/minecraft/world/inventory/ContainerData.html", "IInventory#getField"),
    t!("ContainerData", "set", "void set(int, int)", "menus", "Write synchronized menu data using stable indices; do not treat field index as an inventory slot.", "net/minecraft/world/inventory/ContainerData.html", "IInventory#setField"),
    t!("ContainerData", "getCount", "int getCount()", "menus", "Return the number of synchronized integer fields and keep it separate from inventory slot count.", "net/minecraft/world/inventory/ContainerData.html", "IInventory#getFieldCount"),
    t!("AbstractContainerMenu", "quickMoveStack", "ItemStack quickMoveStack(Player, int)", "menus", "Translate slot ranges and merge direction; preserve the empty-stack return contract.", "net/minecraft/world/inventory/AbstractContainerMenu.html", "Container#transferStackInSlot"),
    t!("AbstractContainerMenu", "stillValid", "boolean stillValid(Player)", "menus", "Validate distance, block identity, ownership and spectator access.", "net/minecraft/world/inventory/AbstractContainerMenu.html", "Container#canInteractWith"),
    t!("AbstractContainerMenu", "slotsChanged", "void slotsChanged(Container)", "menus", "Recompute crafting and other derived state after backing inventory changes.", "net/minecraft/world/inventory/AbstractContainerMenu.html", "Container#detectAndSendChanges"),
    t!("AbstractContainerMenu", "removed", "void removed(Player)", "menus", "Close menu and return/drop carried items where needed.", "net/minecraft/world/inventory/AbstractContainerMenu.html", "Container#onContainerClosed"),
    t!("AbstractContainerMenu", "broadcastChanges", "void broadcastChanges()", "menus", "Synchronize slots and data slots to listeners.", "net/minecraft/world/inventory/AbstractContainerMenu.html", "Container#detectAndSendChanges"),
    t!("AbstractContainerMenu", "clicked", "void clicked(int, int, ClickType, Player)", "menus", "Preserve click type, carried stack and slot index semantics.", "net/minecraft/world/inventory/AbstractContainerMenu.html", "Container#slotClick"),
    t!("Slot", "mayPlace", "boolean mayPlace(ItemStack)", "menus", "Slot-specific insertion filter; inventory-wide validity is not enough.", "net/minecraft/world/inventory/Slot.html", ""),
    t!("Slot", "mayPickup", "boolean mayPickup(Player)", "menus", "Preserve ownership, lock and extraction restrictions.", "net/minecraft/world/inventory/Slot.html", ""),
    t!("Recipe", "matches", "boolean matches(I, Level)", "recipes", "Use the correct RecipeInput type and level context.", "net/minecraft/world/item/crafting/Recipe.html", "IRecipe#matches"),
    t!("Recipe", "assemble", "ItemStack assemble(I, HolderLookup.Provider)", "recipes", "Return the crafting result and use registry-aware lookup for dynamic outputs.", "net/minecraft/world/item/crafting/Recipe.html", "IRecipe#getCraftingResult"),
    t!("Recipe", "canCraftInDimensions", "boolean canCraftInDimensions(int, int)", "recipes", "Preserve shaped/shapeless dimension constraints.", "net/minecraft/world/item/crafting/Recipe.html", "IRecipe#getRecipeSize"),
    t!("Recipe", "getResultItem", "ItemStack getResultItem(HolderLookup.Provider)", "recipes", "Return the preview/result stack with registry-aware components.", "net/minecraft/world/item/crafting/Recipe.html", "IRecipe#getRecipeOutput"),
    t!("Recipe", "getIngredients", "NonNullList<Ingredient> getIngredients()", "recipes", "Preserve ingredient ordering and empty-slot semantics.", "net/minecraft/world/item/crafting/Recipe.html", "IRecipe#getRecipeSize"),
    t!("Recipe", "getId", "ResourceLocation getId()", "recipes", "Use namespaced identifiers for serializer/recipe registry identity.", "net/minecraft/world/item/crafting/Recipe.html", "IRecipe#getRegistryName"),

    // Expanded event, networking, models, screens, commands and capability APIs.
    t!("RegisterPayloadHandlersEvent", "registrar", "PayloadRegistrar registrar(String)", "networking", "Obtain a versioned payload registrar during the mod-bus registration event.", "net/neoforged/neoforge/network/event/RegisterPayloadHandlersEvent.html", "SimpleNetworkWrapper#registerMessage"),
    t!("PayloadRegistrar", "playBidirectional", "void playBidirectional(CustomPacketPayload.Type<T>, StreamCodec<B,T>, handler)", "networking", "Use a typed CustomPacketPayload and StreamCodec for both directions; enqueue game-state work on the correct thread.", "net/neoforged/neoforge/network/registration/PayloadRegistrar.html", "SimpleNetworkWrapper#registerMessage; IMessageHandler#onMessage"),
    t!("BakedModel", "getQuads", "List<BakedQuad> getQuads(BlockState, Direction, RandomSource, ModelData, RenderType)", "models", "May receive null state/direction for item or unculled queries; cache expensive geometry because this is called frequently.", "net/minecraft/client/resources/model/BakedModel.html", "Block#getExtendedState; ModelBakeEvent#getModelRegistry"),
    t!("BakedModel", "getModelData", "ModelData getModelData(BlockAndTintGetter, BlockPos, BlockState, ModelData)", "models", "Supply block-entity-driven model properties separately from block state; keep data immutable/cached.", "net/minecraft/client/resources/model/BakedModel.html", "Block#getExtendedState"),
    t!("BakedModel", "getRenderTypes", "ChunkRenderTypeSet getRenderTypes(BlockState, RandomSource, ModelData)", "models", "Return render layers used by the model; preserve cutout/translucent behavior.", "net/minecraft/client/resources/model/BakedModel.html", "Block#getBlockLayer"),
    t!("BakedModel", "applyTransform", "BakedModel applyTransform(ItemDisplayContext, PoseStack, boolean)", "models", "Translate legacy item transforms into modern display contexts and pose-stack transforms.", "net/minecraft/client/resources/model/BakedModel.html", "Item#isFull3D; Item#setFull3D"),
    t!("IForgeBakedModel", "getModelData", "ModelData getModelData(BlockAndTintGetter, BlockPos, BlockState, ModelData)", "models", "NeoForge extension hook exposes additional model data to baked models.", "net/neoforged/neoforge/client/extensions/IForgeBakedModel.html", "Block#getExtendedState; IBlockState#getActualState"),
    t!("ModelEvent.RegisterAdditional", "register", "void register(ResourceLocation)", "models", "Register additional unbaked model locations before model baking.", "net/neoforged/neoforge/client/event/ModelEvent.RegisterAdditional.html", "ModelRegistryEvent"),
    t!("ModelEvent.RegisterGeometryLoaders", "register", "void register(ResourceLocation, IGeometryLoader<?>)", "models", "Register a named custom geometry loader for resource model JSON.", "net/neoforged/neoforge/client/event/ModelEvent.RegisterGeometryLoaders.html", "ModelLoader#setCustomModelResourceLocation; ModelLoaderRegistry#registerLoader"),
    t!("ModelEvent.ModifyBakingResult", "getModels", "Map<ModelResourceLocation, BakedModel> getModels()", "models", "Modify baked model results after model loading; preserve registry key and bake ordering.", "net/neoforged/neoforge/client/event/ModelEvent.ModifyBakingResult.html", "ModelBakeEvent#getModelRegistry"),
    t!("EntityRenderersEvent.RegisterRenderers", "registerEntityRenderer", "void registerEntityRenderer(EntityType<T>, EntityRendererProvider<T>)", "rendering", "Register an EntityRendererProvider during the client mod event bus lifecycle.", "net/neoforged/neoforge/client/event/EntityRenderersEvent.RegisterRenderers.html", "RenderingRegistry#registerEntityRenderingHandler"),
    t!("EntityRenderersEvent.RegisterRenderers", "registerBlockEntityRenderer", "void registerBlockEntityRenderer(BlockEntityType<T>, BlockEntityRendererProvider<T>)", "rendering", "Register a BlockEntityRenderer provider for a registered BlockEntityType.", "net/neoforged/neoforge/client/event/EntityRenderersEvent.RegisterRenderers.html", "ClientRegistry#bindTileEntitySpecialRenderer"),
    t!("BlockEntityRenderer", "render", "void render(T, float, PoseStack, MultiBufferSource, int, int)", "rendering", "Modern block entity renderers receive pose stack, buffers, packed light and overlay.", "net/minecraft/client/renderer/blockentity/BlockEntityRenderer.html", "TileEntitySpecialRenderer#render"),
    t!("LivingEntityRenderer", "render", "void render(T, float, float, PoseStack, MultiBufferSource, int)", "rendering", "Preserve model layers, animation setup and render-state extraction.", "net/minecraft/client/renderer/entity/LivingEntityRenderer.html", "RenderLivingBase#doRender"),
    t!("ModelPart", "render", "void render(PoseStack, VertexConsumer, int, int, int)", "models", "Render model parts using the modern pose stack and vertex consumer.", "net/minecraft/client/model/geom/ModelPart.html", "ModelRenderer#render"),
    t!("ModelPart", "setPos", "void setPos(float, float, float)", "models", "Set a pivot position; preserve parent/child hierarchy and coordinate units.", "net/minecraft/client/model/geom/ModelPart.html", "ModelRenderer#setRotationPoint"),
    t!("CubeListBuilder", "addBox", "CubeListBuilder addBox(float, float, float, float, float, float)", "models", "Build a model cube with local coordinates; preserve inflate and mirror settings where applicable.", "net/minecraft/client/model/geom/builders/CubeListBuilder.html", "ModelRenderer#addBox"),
    t!("EntityModel", "setupAnim", "void setupAnim(T, float, float, float, float, float)", "models", "Reconstruct animation state from limb swing, amount, age, yaw and pitch.", "net/minecraft/client/model/EntityModel.html", "ModelBase#render"),
    t!("IClientItemExtensions", "initializeClient", "void initializeClient(Consumer<IClientItemExtensions>)", "rendering", "Register item-specific client extensions without loading client-only classes on a dedicated server.", "net/neoforged/neoforge/client/extensions/common/IClientItemExtensions.html", "Item#getColorFromItemStack; Item#requiresMultipleRenderPasses"),
    t!("Screen", "init", "void init()", "client_gui", "Initialize widgets after scaled screen dimensions are calculated.", "net/minecraft/client/gui/screens/Screen.html", "GuiScreen#initGui"),
    t!("Screen", "render", "void render(GuiGraphics, int, int, float)", "client_gui", "Render with GuiGraphics and scaled mouse coordinates.", "net/minecraft/client/gui/screens/Screen.html", "GuiScreen#drawScreen"),
    t!("Screen", "mouseClicked", "boolean mouseClicked(double, double, int)", "client_gui", "Coordinates are GUI-scaled; return whether an input component handled the click.", "net/minecraft/client/gui/screens/Screen.html", "GuiScreen#mouseClicked"),
    t!("Screen", "keyPressed", "boolean keyPressed(int, int, int)", "client_gui", "Key codes and modifiers are separate from typed characters.", "net/minecraft/client/gui/screens/Screen.html", "GuiScreen#keyTyped"),
    t!("Screen", "charTyped", "boolean charTyped(char, int)", "client_gui", "Handle text input separately from key presses.", "net/minecraft/client/gui/screens/Screen.html", "GuiScreen#keyTyped"),
    t!("Minecraft", "setScreen", "void setScreen(Screen)", "client_gui", "Screen changes are client-only and must not replace server-authoritative menu state.", "net/minecraft/client/Minecraft.html", "Minecraft#displayGuiScreen"),
    t!("RegisterCommandsEvent", "getDispatcher", "CommandDispatcher<CommandSourceStack> getDispatcher()", "commands", "Register Brigadier commands on the server command registration event.", "net/neoforged/neoforge/event/RegisterCommandsEvent.html", "ICommand#processCommand"),
    t!("CommandSourceStack", "getLevel", "ServerLevel getLevel()", "commands", "Resolve the command's current server level from the execution source.", "net/minecraft/commands/CommandSourceStack.html", "ICommandSender#getEntityWorld"),
    t!("CommandSourceStack", "getPlayerOrException", "ServerPlayer getPlayerOrException()", "commands", "Resolve a player-only command source with explicit exception behavior.", "net/minecraft/commands/CommandSourceStack.html", "ICommandSender#getName"),
    t!("CommandSourceStack", "hasPermission", "boolean hasPermission(int)", "commands", "Use permission requirements in Brigadier command builders.", "net/minecraft/commands/CommandSourceStack.html", "ICommand#canCommandSenderUseCommand"),
    t!("CommandSourceStack", "sendSuccess", "void sendSuccess(Supplier<Component>, boolean)", "commands", "Send feedback with broadcast-to-operators semantics.", "net/minecraft/commands/CommandSourceStack.html", "ICommand#processCommand"),
    t!("Capabilities.ItemHandler", "BLOCK", "BlockCapability<IItemHandler, @Nullable Direction>", "capabilities", "Query a block inventory capability with optional side context.", "net/neoforged/neoforge/capabilities/Capabilities.ItemHandler.html", "ICapabilityProvider#getCapability; IInventory"),
    t!("Capabilities.ItemHandler", "ITEM", "ItemCapability<IItemHandler, Void>", "capabilities", "Query the inventory exposed by an item stack.", "net/neoforged/neoforge/capabilities/Capabilities.ItemHandler.html", "ICapabilityProvider#getCapability; IInventory"),
    t!("Capabilities.FluidHandler", "BLOCK", "BlockCapability<IFluidHandler, @Nullable Direction>", "capabilities", "Query a block fluid handler with optional side context.", "net/neoforged/neoforge/capabilities/Capabilities.FluidHandler.html", "ICapabilityProvider#getCapability; IFluidHandler"),
    t!("Capabilities.EnergyStorage", "BLOCK", "BlockCapability<IEnergyStorage, @Nullable Direction>", "capabilities", "Query a block energy handler with optional side context.", "net/neoforged/neoforge/capabilities/Capabilities.EnergyStorage.html", "ICapabilityProvider#getCapability; IEnergyStorage"),

    // Additional config, AI, chunk, spawn, menu and server contracts.
    t!("ModConfigSpec.Builder", "define", "ConfigValue<T> define(String, T)", "config", "Declare a config key and default value before the config spec is built.", "net/neoforged/neoforge/common/ModConfigSpec.Builder.html", "Configuration#get"),
    t!("ModConfigSpec.Builder", "defineInRange", "IntValue defineInRange(String, int, int, int)", "config", "Declare a bounded numeric config value with validation.", "net/neoforged/neoforge/common/ModConfigSpec.Builder.html", "Property#getInt"),
    t!("ModConfigSpec.Builder", "defineList", "ConfigValue<List<? extends T>> defineList(String, List<? extends T>, Predicate<Object>)", "config", "Validate every configured list element and preserve list ordering.", "net/neoforged/neoforge/common/ModConfigSpec.Builder.html", "Property#getStringList"),
    t!("ModConfigSpec.Builder", "push", "void push(String)", "config", "Begin a nested config category path.", "net/neoforged/neoforge/common/ModConfigSpec.Builder.html", "Configuration#getCategory"),
    t!("ModConfigSpec.Builder", "pop", "void pop()", "config", "Return to the parent config category path.", "net/neoforged/neoforge/common/ModConfigSpec.Builder.html", "Configuration#getCategory"),
    t!("ModConfigSpec.Builder", "build", "ModConfigSpec build()", "config", "Build the immutable schema after all values/categories are declared.", "net/neoforged/neoforge/common/ModConfigSpec.Builder.html", "Configuration#load"),
    t!("ModLoadingContext", "registerConfig", "void registerConfig(ModConfig.Type, ModConfigSpec)", "config", "Register common/client/server config specs with the correct config type.", "net/neoforged/fml/ModLoadingContext.html", "Configuration#load; Configuration#save"),
    t!("ModConfigEvent", "getConfig", "ModConfig getConfig()", "config", "Read the config instance associated with the loading/reloading event.", "net/neoforged/fml/event/config/ModConfigEvent.html", "Configuration#load; Configuration#save"),
    t!("ModConfig", "getSpec", "ModConfigSpec getSpec()", "config", "Access the registered config schema, not a mutable legacy Property tree.", "net/neoforged/fml/config/ModConfig.html", "Configuration#get"),
    t!("GoalSelector", "addGoal", "void addGoal(int, Goal)", "entity_ai", "Register a goal with an explicit priority and the correct selector.", "net/minecraft/world/entity/ai/goal/GoalSelector.html", "EntityAITasks#addTask"),
    t!("GoalSelector", "removeGoal", "void removeGoal(Goal)", "entity_ai", "Remove the goal instance while preserving selector lifecycle and stop behavior.", "net/minecraft/world/entity/ai/goal/GoalSelector.html", "EntityAITasks#removeTask"),
    t!("GoalSelector", "tick", "void tick()", "entity_ai", "Normally called by Mob tick lifecycle; do not call it a second time from a custom goal.", "net/minecraft/world/entity/ai/goal/GoalSelector.html", "EntityAITasks#onUpdateTasks"),
    t!("Sensing", "hasLineOfSight", "boolean hasLineOfSight(Entity)", "entity_ai", "Uses cached visibility state; preserve selector tick cadence.", "net/minecraft/world/entity/ai/Sensing.html", "EntitySenses#canSee"),
    t!("MoveControl", "setWantedPosition", "void setWantedPosition(double, double, double, double)", "entity_ai", "Set desired movement coordinates and speed modifier for the mob's movement controller.", "net/minecraft/world/entity/ai/control/MoveControl.html", "EntityMoveHelper#setMoveTo"),
    t!("MoveControl", "hasWanted", "boolean hasWanted()", "entity_ai", "Reports an active wanted position; do not treat it as proof the mob is moving.", "net/minecraft/world/entity/ai/control/MoveControl.html", "EntityMoveHelper#isUpdating"),
    t!("MoveControl", "tick", "void tick()", "entity_ai", "Normally driven by Mob lifecycle; do not double-tick custom movement controls.", "net/minecraft/world/entity/ai/control/MoveControl.html", "EntityMoveHelper#onUpdateMoveHelper"),
    t!("LookControl", "setLookAt", "void setLookAt(Entity, float, float)", "entity_ai", "Set a target entity and yaw/pitch limits for the mob's look controller.", "net/minecraft/world/entity/ai/control/LookControl.html", "EntityLookHelper#setLookPositionWithEntity"),
    t!("LookControl", "tick", "void tick()", "entity_ai", "Normally driven by Mob lifecycle; preserve controller ordering.", "net/minecraft/world/entity/ai/control/LookControl.html", "EntityLookHelper#onUpdateLook"),
    t!("GroundPathNavigation", "setCanOpenDoors", "void setCanOpenDoors(boolean)", "entity_ai", "Controls whether ground navigation may open doors.", "net/minecraft/world/entity/ai/navigation/GroundPathNavigation.html", "PathNavigateGround#setEnterDoors"),
    t!("GroundPathNavigation", "setCanBreakDoors", "void setCanBreakDoors(boolean)", "entity_ai", "Controls door breaking independently from door opening.", "net/minecraft/world/entity/ai/navigation/GroundPathNavigation.html", "PathNavigateGround#setBreakDoors"),
    t!("PathNavigation", "setCanFloat", "void setCanFloat(boolean)", "entity_ai", "Enables path navigation through fluid/floatable nodes, not every legacy swimming behavior.", "net/minecraft/world/entity/ai/navigation/PathNavigation.html", "PathNavigateGround#setCanSwim"),

    // NeoForge 1.21.1 Path API. Legacy PathEntity/Path owners changed over time;
    // cursor operations map directly while path-length trimming uses truncateNodes.
    t!("Path", "getNodeCount", "int getNodeCount()", "entity_ai", "Read the immutable path node count; preserve the separate next-node cursor.", "net/minecraft/world/level/pathfinder/Path.html", "PathEntity#getCurrentPathLength; Path#getCurrentPathLength"),
    t!("Path", "getNextNodeIndex", "int getNextNodeIndex()", "entity_ai", "Read the next node cursor, not the total node count.", "net/minecraft/world/level/pathfinder/Path.html", "PathEntity#getCurrentPathIndex; Path#getCurrentPathIndex"),
    t!("Path", "setNextNodeIndex", "void setNextNodeIndex(int)", "entity_ai", "Move the next-node cursor while preserving the path node list.", "net/minecraft/world/level/pathfinder/Path.html", "PathEntity#setCurrentPathIndex; Path#setCurrentPathIndex"),
    t!("Path", "truncateNodes", "void truncateNodes(int)", "entity_ai", "Trim the path node list to the requested length; adapt source index/length meaning explicitly.", "net/minecraft/world/level/pathfinder/Path.html", "Path#setCurrentPathLength"),
    t!("Path", "getEndNode", "Node getEndNode()", "entity_ai", "Return the final path node, preserving nullable empty-path handling.", "net/minecraft/world/level/pathfinder/Path.html", "PathEntity#getFinalPathPoint; Path#getFinalPathPoint"),
    t!("Path", "getNode", "Node getNode(int)", "entity_ai", "Read a path node by index and preserve bounds handling.", "net/minecraft/world/level/pathfinder/Path.html", "PathEntity#getPathPointFromIndex; Path#getPathPointFromIndex"),
    t!("Path", "isDone", "boolean isDone()", "entity_ai", "Report whether the next-node cursor has reached the end of the path.", "net/minecraft/world/level/pathfinder/Path.html", "PathEntity#isFinished; Path#isFinished"),
    t!("Path", "sameAs", "boolean sameAs(Path)", "entity_ai", "Compare path node sequences/targets rather than relying on object identity.", "net/minecraft/world/level/pathfinder/Path.html", "PathEntity#isSamePath; Path#isSamePath"),
    t!("ServerChunkCache", "getChunkNow", "LevelChunk getChunkNow(int, int)", "chunk", "Returns an already loaded chunk or null; it does not force-load the chunk.", "net/minecraft/server/level/ServerChunkCache.html", "ChunkProviderServer#getLoadedChunk"),
    t!("ServerChunkCache", "getChunk", "LevelChunk getChunk(int, int, ChunkStatus, boolean)", "chunk", "The create flag and requested status control chunk loading/generation.", "net/minecraft/server/level/ServerChunkCache.html", "ChunkProviderServer#loadChunk"),
    t!("EntityType.Builder", "build", "EntityType<T> build(String)", "registration", "Build an entity type with stable registry identity and configured dimensions/tracking.", "net/minecraft/world/entity/EntityType.Builder.html", "EntityRegistry#registerModEntity"),
    t!("EntityType.Builder", "sized", "Builder<T> sized(float, float)", "registration", "Set entity bounding-box dimensions before building the entity type.", "net/minecraft/world/entity/EntityType.Builder.html", "EntityRegistry#registerModEntity"),
    t!("SpawnPlacements", "register", "void register(EntityType<T>, Type, Heightmap.Types, SpawnPredicate<T>)", "spawning", "Register spawn placement type and predicate for the entity type.", "net/minecraft/world/entity/SpawnPlacements.html", "EntityRegistry#addSpawn"),
    t!("AbstractContainerMenu", "addSlot", "Slot addSlot(Slot)", "menus", "Slot order determines packet indices and quick-move ranges.", "net/minecraft/world/inventory/AbstractContainerMenu.html", "Container#addSlotToContainer"),
    t!("AbstractContainerMenu", "moveItemStackTo", "boolean moveItemStackTo(ItemStack, int, int, boolean)", "menus", "Translate source slot ranges and reverse direction; preserve partial merge behavior.", "net/minecraft/world/inventory/AbstractContainerMenu.html", "Container#mergeItemStack"),
    t!("Slot", "getItem", "ItemStack getItem()", "menus", "Return the current slot stack; empty-stack semantics are explicit.", "net/minecraft/world/inventory/Slot.html", "Slot#getStack"),
    t!("Slot", "remove", "ItemStack remove(int)", "menus", "Extract up to the requested count and preserve slot callbacks.", "net/minecraft/world/inventory/Slot.html", "Slot#decrStackSize"),
    t!("Slot", "setChanged", "void setChanged()", "menus", "Notify the slot/container that its contents changed.", "net/minecraft/world/inventory/Slot.html", "Slot#onSlotChanged"),

    // Config values and server/client menu opening.
    t!("ModConfigSpec.ConfigValue", "get", "T get()", "config", "Read a validated config value from its registered spec.", "net/neoforged/neoforge/common/ModConfigSpec.ConfigValue.html", "Property#getBoolean; Property#getInt; Property#getDouble; Property#getString"),
    t!("ModConfigSpec.BooleanValue", "get", "Boolean get()", "config", "Read a validated boolean config value.", "net/neoforged/neoforge/common/ModConfigSpec.BooleanValue.html", "Property#getBoolean"),
    t!("ModConfigSpec.IntValue", "get", "Integer get()", "config", "Read a validated integer config value.", "net/neoforged/neoforge/common/ModConfigSpec.IntValue.html", "Property#getInt"),
    t!("ModConfigSpec.DoubleValue", "get", "Double get()", "config", "Read a validated floating-point config value.", "net/neoforged/neoforge/common/ModConfigSpec.DoubleValue.html", "Property#getDouble"),
    t!("MenuProvider", "createMenu", "AbstractContainerMenu createMenu(int, Inventory, Player)", "menus", "Create the server-authoritative menu with container id, player inventory and player.", "net/minecraft/world/MenuProvider.html", "IGuiHandler#getServerGuiElement"),
    t!("NetworkHooks", "openScreen", "void openScreen(ServerPlayer, MenuProvider, BlockPos)", "menus", "Open a server-authoritative menu and synchronize its type/data to the client.", "net/neoforged/neoforge/network/NetworkHooks.html", "NetworkRegistry#registerGuiHandler"),
    t!("MenuScreens", "register", "void register(MenuType<T>, ScreenConstructor<T, ?>)", "client_gui", "Associate a registered MenuType with its client Screen factory.", "net/minecraft/client/gui/screens/MenuScreens.html", "IGuiHandler#getClientGuiElement"),

    // Concrete item handler, fluid tank and energy storage implementations.
    t!("ItemStackHandler", "getSlots", "int getSlots()", "inventory", "Returns the current handler slot count.", "net/neoforged/neoforge/items/ItemStackHandler.html", "ItemStackHandler#getSlots"),
    t!("ItemStackHandler", "getStackInSlot", "ItemStack getStackInSlot(int)", "inventory", "Returns the stack in the requested slot; preserve empty-stack semantics.", "net/neoforged/neoforge/items/ItemStackHandler.html", "ItemStackHandler#getStackInSlot"),
    t!("ItemStackHandler", "setStackInSlot", "void setStackInSlot(int, ItemStack)", "inventory", "Validate the slot and invoke handler change callbacks.", "net/neoforged/neoforge/items/ItemStackHandler.html", "ItemStackHandler#setStackInSlot"),
    t!("ItemStackHandler", "insertItem", "ItemStack insertItem(int, ItemStack, boolean)", "inventory", "The boolean selects simulation; return the uninserted remainder.", "net/neoforged/neoforge/items/ItemStackHandler.html", "ItemStackHandler#insertItem"),
    t!("ItemStackHandler", "extractItem", "ItemStack extractItem(int, int, boolean)", "inventory", "The boolean selects simulation; preserve maximum extractable amount.", "net/neoforged/neoforge/items/ItemStackHandler.html", "ItemStackHandler#extractItem"),
    t!("ItemStackHandler", "getSlotLimit", "int getSlotLimit(int)", "inventory", "Return the per-slot stack limit.", "net/neoforged/neoforge/items/ItemStackHandler.html", "ItemStackHandler#getSlotLimit"),
    t!("ItemStackHandler", "isItemValid", "boolean isItemValid(int, ItemStack)", "inventory", "Validate incoming item identity/components for the slot.", "net/neoforged/neoforge/items/ItemStackHandler.html", "ItemStackHandler#isItemValid"),
    t!("ItemHandlerHelper", "insertItem", "ItemStack insertItem(IItemHandler, ItemStack, boolean)", "inventory", "Merge into a handler while preserving simulation and remainder semantics.", "net/neoforged/neoforge/items/ItemHandlerHelper.html", "ItemHandlerHelper#insertItem"),
    t!("ItemHandlerHelper", "canItemStacksStack", "boolean canItemStacksStack(ItemStack, ItemStack)", "inventory", "Stack merge equality must consider the modern component set.", "net/neoforged/neoforge/items/ItemHandlerHelper.html", "ItemHandlerHelper#canItemStacksStack"),
    t!("ItemHandlerHelper", "copyStackWithSize", "ItemStack copyStackWithSize(ItemStack, int)", "inventory", "Copy components while changing count and preserving empty stack behavior.", "net/neoforged/neoforge/items/ItemHandlerHelper.html", "ItemHandlerHelper#copyStackWithSize"),
    t!("FluidTank", "getFluid", "FluidStack getFluid()", "fluids", "Return the tank's contents without exposing mutable internal state.", "net/neoforged/neoforge/fluids/capability/templates/FluidTank.html", "FluidTank#getFluid"),
    t!("FluidTank", "getFluidAmount", "int getFluidAmount()", "fluids", "Return amount in the tank's fluid units.", "net/neoforged/neoforge/fluids/capability/templates/FluidTank.html", "FluidTank#getFluidAmount"),
    t!("FluidTank", "getCapacity", "int getCapacity()", "fluids", "Return tank capacity separately from current amount.", "net/neoforged/neoforge/fluids/capability/templates/FluidTank.html", "FluidTank#getCapacity"),
    t!("FluidTank", "isEmpty", "boolean isEmpty()", "fluids", "Return whether tank contents are empty.", "net/neoforged/neoforge/fluids/capability/templates/FluidTank.html", "FluidTank#isEmpty"),
    t!("FluidTank", "setFluid", "void setFluid(FluidStack)", "fluids", "Replace contents while respecting capacity and change notifications.", "net/neoforged/neoforge/fluids/capability/templates/FluidTank.html", "FluidTank#setFluid"),
    t!("FluidTank", "fill", "int fill(FluidStack, FluidAction)", "fluids", "SIMULATE must not mutate; EXECUTE commits transfer.", "net/neoforged/neoforge/fluids/capability/templates/FluidTank.html", "FluidTank#fill"),
    t!("FluidTank", "drain", "FluidStack drain(int, FluidAction)", "fluids", "Preserve simulation and amount-based extraction behavior.", "net/neoforged/neoforge/fluids/capability/templates/FluidTank.html", "FluidTank#drain"),
    t!("FluidUtil", "interactWithFluidHandler", "boolean interactWithFluidHandler(Player, InteractionHand, Level, BlockPos, Direction)", "fluids", "Resolve sided handlers and preserve player hand, sound and transfer behavior.", "net/neoforged/neoforge/fluids/FluidUtil.html", "FluidUtil#interactWithFluidHandler"),
    t!("FluidUtil", "tryEmptyContainer", "FluidActionResult tryEmptyContainer(ItemStack, IFluidHandler, int, Player, boolean)", "fluids", "Preserve simulation, output container and transferred fluid amount.", "net/neoforged/neoforge/fluids/FluidUtil.html", "FluidUtil#tryEmptyContainer"),
    t!("FluidUtil", "tryFillContainer", "FluidActionResult tryFillContainer(ItemStack, IFluidHandler, int, Player, boolean)", "fluids", "Preserve simulated source drain and filled container output.", "net/neoforged/neoforge/fluids/FluidUtil.html", "FluidUtil#tryFillContainer"),
    t!("IFluidTank", "getFluid", "FluidStack getFluid()", "fluids", "Expose tank contents for callers that need legacy tank-style access.", "net/neoforged/neoforge/fluids/capability/IFluidHandler.html", "IFluidTank#getFluid"),
    t!("IFluidTank", "getCapacity", "int getCapacity()", "fluids", "Expose capacity independent of current contents.", "net/neoforged/neoforge/fluids/capability/IFluidHandler.html", "IFluidTank#getCapacity"),
    t!("EnergyStorage", "receiveEnergy", "int receiveEnergy(int, boolean)", "energy", "Preserve simulate flag and receive bounds.", "net/neoforged/neoforge/energy/EnergyStorage.html", "EnergyStorage#receiveEnergy"),
    t!("EnergyStorage", "extractEnergy", "int extractEnergy(int, boolean)", "energy", "Preserve simulate flag and extraction bounds.", "net/neoforged/neoforge/energy/EnergyStorage.html", "EnergyStorage#extractEnergy"),
    t!("EnergyStorage", "getEnergyStored", "int getEnergyStored()", "energy", "Return currently stored energy.", "net/neoforged/neoforge/energy/EnergyStorage.html", "EnergyStorage#getEnergyStored"),
    t!("EnergyStorage", "getMaxEnergyStored", "int getMaxEnergyStored()", "energy", "Return storage capacity.", "net/neoforged/neoforge/energy/EnergyStorage.html", "EnergyStorage#getMaxEnergyStored"),
    t!("EnergyStorage", "canExtract", "boolean canExtract()", "energy", "Return whether this storage permits extraction.", "net/neoforged/neoforge/energy/EnergyStorage.html", "EnergyStorage#canExtract"),
    t!("EnergyStorage", "canReceive", "boolean canReceive()", "energy", "Return whether this storage permits receiving energy.", "net/neoforged/neoforge/energy/EnergyStorage.html", "EnergyStorage#canReceive"),

    // Attributes, data components, effects and world generation.
    t!("AttributeSupplier.Builder", "add", "Builder add(Attribute, double)", "living_attributes", "Register base entity attributes when constructing EntityType attribute suppliers.", "net/minecraft/world/entity/ai/attributes/AttributeSupplier.html", "EntityLiving#applyEntityAttributes"),
    t!("AttributeInstance", "addPermanentModifier", "void addPermanentModifier(AttributeModifier)", "living_attributes", "Preserve modifier UUID/key, amount, operation and permanence.", "net/minecraft/world/entity/ai/attributes/AttributeInstance.html", ""),
    t!("AttributeInstance", "removeModifier", "void removeModifier(ResourceLocation)", "living_attributes", "Remove the exact modifier key rather than a same-valued modifier.", "net/minecraft/world/entity/ai/attributes/AttributeInstance.html", ""),
    t!("DataComponents", "MAX_DAMAGE", "DataComponentType<Integer> MAX_DAMAGE", "item_data", "Stack-level durability component; preserve dynamic per-stack overrides.", "net/minecraft/core/component/DataComponents.html", "Item#setMaxDamage; Item#getMaxDamage"),
    t!("DataComponents", "MAX_STACK_SIZE", "DataComponentType<Integer> MAX_STACK_SIZE", "item_data", "Stack-level max stack size; static limits belong in Item.Properties#stacksTo.", "net/minecraft/core/component/DataComponents.html", "Item#setMaxStackSize; Item#getItemStackLimit"),
    t!("DataComponents", "CUSTOM_NAME", "DataComponentType<Component> CUSTOM_NAME", "localization", "Represent custom names with Components and preserve translation fallback.", "net/minecraft/core/component/DataComponents.html", "ItemStack#setStackDisplayName"),
    t!("DataComponents", "CUSTOM_DATA", "DataComponentType<CustomData> CUSTOM_DATA", "persistence", "Store mod-owned custom stack data without replacing other components.", "net/minecraft/core/component/DataComponents.html", "ItemStack#getTagCompound; ItemStack#setTagCompound"),
    t!("DataComponents", "ENCHANTMENT_GLINT_OVERRIDE", "DataComponentType<Boolean> ENCHANTMENT_GLINT_OVERRIDE", "rendering", "Use only for constant/stack-level glint override behavior.", "net/minecraft/core/component/DataComponents.html", "Item#hasEffect"),
    t!("MobEffectInstance", "getDuration", "int getDuration()", "effects", "Preserve tick units and infinite-duration representation.", "net/minecraft/world/effect/MobEffectInstance.html", "PotionEffect#getDuration"),
    t!("MobEffectInstance", "getAmplifier", "int getAmplifier()", "effects", "Preserve zero-based amplifier.", "net/minecraft/world/effect/MobEffectInstance.html", "PotionEffect#getAmplifier"),
    t!("BiomeModifier", "modify", "void modify(Holder<Biome>, Phase, ModifiableBiomeInfo.Builder)", "worldgen", "Use biome modifiers to alter spawn settings/features during datapack loading.", "net/neoforged/neoforge/common/world/BiomeModifier.html", "IWorldGenerator#generate; GameRegistry#registerWorldGenerator; EntityRegistry#addSpawn; EntityRegistry#removeSpawn; BiomeManager#addSpawnBiome; BiomeManager#removeSpawnBiome; BiomeEvent.CreateDecorator#setNewBiomeDecorator; WorldEvent.PotentialSpawns#getList"),
    // Biome modifiers are the modern registry/datapack bridge for legacy biome decorators and spawn lists.
    t!("BiomeModifier", "codec", "MapCodec<? extends BiomeModifier> codec()", "worldgen", "Return the registered codec for the modifier type; custom modifiers require both this codec and their modify phase implementation.", "net/neoforged/neoforge/common/world/BiomeModifier.html", ""),
    t!("ChunkGenerator", "createStructures", "void createStructures(RegistryAccess, ChunkGeneratorStructureState, StructureManager, ChunkAccess, StructureTemplateManager)", "worldgen", "Runs in STRUCTURE_STARTS before neighboring chunks or block access exist; preserve structure-set placement, seed and biome validity checks.", "net/minecraft/world/level/chunk/ChunkGenerator.html", "IChunkGenerator#recreateStructures; MapGenStructure#generate; MapGenStructure#getStructureStart; MapGenStructure#getStructureAt; StructureStart#generateStructure"),
    t!("ChunkGenerator", "createReferences", "void createReferences(WorldGenLevel, StructureManager, ChunkAccess)", "worldgen", "Runs in STRUCTURE_REFERENCES and records nearby structure starts; keep reference radius and cross-chunk structure bounds intact.", "net/minecraft/world/level/chunk/ChunkGenerator.html", "IChunkGenerator#recreateStructures"),
    t!("ChunkGenerator", "createBiomes", "CompletableFuture<ChunkAccess> createBiomes(RandomState, Blender, StructureManager, ChunkAccess)", "worldgen", "Fills the chunk's 4x4x4 quart biome grid; translate the legacy biome manager and dimension-specific biome split without writing blocks in this stage.", "net/minecraft/world/level/chunk/ChunkGenerator.html", "WorldProvider#registerWorldChunkManager; WorldProvider#getWorldChunkManager"),
    t!("ChunkGenerator", "fillFromNoise", "CompletableFuture<ChunkAccess> fillFromNoise(Blender, RandomState, StructureManager, ChunkAccess)", "worldgen", "Builds base terrain during NOISE; preserve the legacy density/noise algorithm, fluid levels, seed derivation and block palette, with writes restricted to the current chunk.", "net/minecraft/world/level/chunk/ChunkGenerator.html", "IChunkGenerator#generateChunk; ChunkGeneratorEvent.InitNoiseField#getNoisefield; ChunkGeneratorEvent.InitNoiseField#setNoisefield"),
    t!("ChunkGenerator", "buildSurface", "void buildSurface(WorldGenRegion, StructureManager, RandomState, ChunkAccess)", "worldgen", "Applies the SURFACE pass after base terrain; preserve biome top/filler rules, surface noise, sea-level behavior and per-column replacement order.", "net/minecraft/world/level/chunk/ChunkGenerator.html", "BiomeGenBase#genBiomeTerrain; BiomeGenBase#genTerrainBlocks; BiomeGenBase#generateBiomeTerrain; ChunkGeneratorEvent.ReplaceBiomeBlocks#getPrimer"),
    t!("ChunkGenerator", "applyCarvers", "void applyCarvers(WorldGenRegion, long, RandomState, BiomeManager, StructureManager, ChunkAccess, GenerationStep.Carving)", "worldgen", "Runs CARVERS after surface building; preserve carving step, biome lookup, random stream, aquifer/fluid decisions and the chunk carving mask.", "net/minecraft/world/level/chunk/ChunkGenerator.html", "MapGenBase#func_151539_a; MapGenBase#generate; MapGenBase#recursiveGenerate; MapGenCaves#recursiveGenerate; MapGenRavine#recursiveGenerate; InitMapGenEvent#getNewGen; InitMapGenEvent#setNewGen"),
    t!("ChunkGenerator", "applyBiomeDecoration", "void applyBiomeDecoration(WorldGenLevel, ChunkAccess, StructureManager)", "worldgen", "Runs FEATURES in GenerationStep.Decoration order, placing referenced structure pieces before biome placed features; preserve ordering, seed, neighbor-chunk read radius and write radius.", "net/minecraft/world/level/chunk/ChunkGenerator.html", "IChunkGenerator#populate; IChunkProvider#populate; ChunkProviderGenerate#populate; BiomeGenBase#decorate; BiomeDecorator#decorate; PopulateChunkEvent.Populate#getType; DecorateBiomeEvent.Decorate#getType; DecorateBiomeEvent.Decorate#getPlacementPos; ForgeEventFactory#onChunkPopulate"),
    t!("ChunkGenerator", "spawnOriginalMobs", "void spawnOriginalMobs(WorldGenRegion)", "worldgen", "Runs the SPAWN chunk stage; preserve the biome/category spawn lists, spawn placement rules, dimension restrictions and whether initial mob generation is enabled.", "net/minecraft/world/level/chunk/ChunkGenerator.html", "BiomeGenBase#getSpawnableList; WorldProvider#setAllowedSpawnTypes"),
    t!("ChunkGenerator", "getBaseHeight", "int getBaseHeight(int, int, Heightmap.Types, LevelHeightAccessor, RandomState)", "worldgen", "Return the first height matching the requested heightmap using the same terrain and fluid rules as fillFromNoise; do not approximate it from a surface-only guess.", "net/minecraft/world/level/chunk/ChunkGenerator.html", "IChunkGenerator#getHeight; ChunkProviderGenerate#provideChunk"),
    t!("ChunkGenerator", "getBaseColumn", "NoiseColumn getBaseColumn(int, int, LevelHeightAccessor, RandomState)", "worldgen", "Return a deterministic vertical block column matching generated terrain, top/filler replacement, fluids and build-height limits.", "net/minecraft/world/level/chunk/ChunkGenerator.html", "IChunkGenerator#generateChunk; ChunkPrimer#getBlockState"),
    t!("ChunkGenerator", "getMobsAt", "WeightedRandomList<MobSpawnSettings.SpawnerData> getMobsAt(Holder<Biome>, StructureManager, MobCategory, BlockPos)", "worldgen", "Resolve biome and structure-specific spawns for the requested category and location; preserve weighted entries and group sizes.", "net/minecraft/world/level/chunk/ChunkGenerator.html", "IChunkGenerator#getPossibleCreatures; IChunkProvider#getPossibleCreatures; WorldEvent.PotentialSpawns#getList; WorldEvent.PotentialSpawns#getType; ForgeEventFactory#getPotentialSpawns"),
    t!("ChunkGenerator", "findNearestMapStructure", "Pair<BlockPos, Holder<Structure>> findNearestMapStructure(ServerLevel, HolderSet<Structure>, BlockPos, int, boolean)", "worldgen", "Search by structure holder set rather than legacy string/numeric IDs; preserve radius and skip-known-structures behavior.", "net/minecraft/world/level/chunk/ChunkGenerator.html", "IChunkGenerator#getNearestStructurePos; World#findClosestStructure; World#findNearestStructure"),
    t!("ChunkGenerator", "getBiomeSource", "BiomeSource getBiomeSource()", "worldgen", "Return the generator's source of quart-resolution biome holders; keep it separate from terrain noise and dimension effects.", "net/minecraft/world/level/chunk/ChunkGenerator.html", "WorldProvider#getWorldChunkManager"),
    t!("ChunkGenerator", "getGenDepth", "int getGenDepth()", "worldgen", "Return the vertical generation depth, not the absolute maximum build height.", "net/minecraft/world/level/chunk/ChunkGenerator.html", "IChunkGenerator#getMaxHeight"),
    t!("ChunkGenerator", "getMinY", "int getMinY()", "worldgen", "Return the minimum build Y for the dimension; preserve legacy zero-based dimensions and any non-default vertical range.", "net/minecraft/world/level/chunk/ChunkGenerator.html", "IChunkGenerator#getMinY"),
    t!("ChunkGenerator", "getSeaLevel", "int getSeaLevel()", "worldgen", "Return the generator's fluid/surface sea level; this is not necessarily the overworld's sea level or the dimension's spawn height.", "net/minecraft/world/level/chunk/ChunkGenerator.html", "WorldProvider#getAverageGroundLevel; WorldProvider#getSeaLevel"),
    t!("ChunkGenerator", "codec", "MapCodec<? extends ChunkGenerator> codec()", "worldgen", "Expose the generator codec used by the registered CHUNK_GENERATOR type and dimension LevelStem data.", "net/minecraft/world/level/chunk/ChunkGenerator.html", ""),

    // Dimension composition is registered as a LevelStem (dimension type + generator).
    t!("LevelStem", "type", "Holder<DimensionType> type()", "worldgen", "Return the registered dimension type for this dimension stem; keep it distinct from the generator codec and numeric legacy dimension ID.", "net/minecraft/world/level/dimension/LevelStem.html", "WorldProvider#getDimensionType; WorldProvider#getDimensionId; WorldProvider#getDimensionName"),
    t!("LevelStem", "generator", "ChunkGenerator generator()", "worldgen", "Return the dimension's configured chunk generator; preserve its codec/configuration and do not replace custom providers with the overworld generator.", "net/minecraft/world/level/dimension/LevelStem.html", "WorldProvider#createChunkGenerator; WorldProvider#registerWorld"),
    t!("DimensionType", "minY", "int minY()", "worldgen", "Preserve the world's minimum build Y independently from generator sea level and terrain height.", "net/minecraft/world/level/dimension/DimensionType.html", "WorldProvider#getHeight; WorldProvider#getActualHeight; WorldProvider#getAverageGroundLevel"),
    t!("DimensionType", "height", "int height()", "worldgen", "Preserve the full build-height span used for chunk sections and worldgen bounds.", "net/minecraft/world/level/dimension/DimensionType.html", "WorldProvider#getHeight; WorldProvider#getActualHeight"),
    t!("DimensionType", "logicalHeight", "int logicalHeight()", "worldgen", "Preserve the logical height used by beds/respawn anchors and dimension mechanics separately from physical build height.", "net/minecraft/world/level/dimension/DimensionType.html", "WorldProvider#getHeight"),
    t!("DimensionType", "coordinateScale", "double coordinateScale()", "worldgen", "Preserve cross-dimension coordinate scaling for portals and travel; do not conflate with biome or chunk coordinate scales.", "net/minecraft/world/level/dimension/DimensionType.html", "WorldProvider#getMovementFactor"),
    t!("DimensionType", "hasSkyLight", "boolean hasSkyLight()", "worldgen", "Preserve skylight availability for chunk lighting and surface/sky behavior.", "net/minecraft/world/level/dimension/DimensionType.html", "WorldProvider#hasSkyLight; WorldProvider#getHasNoSky"),
    t!("DimensionType", "hasCeiling", "boolean hasCeiling()", "worldgen", "Preserve ceiling/roof behavior independently from sky light and dimension surface classification.", "net/minecraft/world/level/dimension/DimensionType.html", "WorldProvider#isSurfaceWorld; WorldProvider#hasSkyLight"),
    t!("DimensionType", "ultraWarm", "boolean ultraWarm()", "worldgen", "Preserve ultra-warm dimension behavior used by water vaporization and weather/portal rules.", "net/minecraft/world/level/dimension/DimensionType.html", "WorldProvider#doesWaterVaporize; WorldProvider#isNether"),
    t!("DimensionType", "natural", "boolean natural()", "worldgen", "Preserve natural-world behavior separately from the presence of a sky or a spawn point.", "net/minecraft/world/level/dimension/DimensionType.html", "WorldProvider#isSurfaceWorld"),
    t!("DimensionType", "ambientLight", "float ambientLight()", "worldgen", "Preserve dimension ambient light used by world and mob lighting.", "net/minecraft/world/level/dimension/DimensionType.html", "WorldProvider#generateLightBrightnessTable; WorldProvider#getLightBrightnessTable"),
    t!("DimensionType", "bedWorks", "boolean bedWorks()", "worldgen", "Preserve whether beds work in this dimension and their interaction with respawn behavior.", "net/minecraft/world/level/dimension/DimensionType.html", "WorldProvider#canSleepAt; WorldProvider#canRespawnHere"),
    t!("DimensionType", "respawnAnchorWorks", "boolean respawnAnchorWorks()", "worldgen", "Preserve respawn anchor support independently from bed support.", "net/minecraft/world/level/dimension/DimensionType.html", "WorldProvider#canRespawnHere"),
    t!("DimensionType", "piglinSafe", "boolean piglinSafe()", "worldgen", "Preserve dimension piglin-safe behavior for entities that inspect dimension attributes.", "net/minecraft/world/level/dimension/DimensionType.html", "WorldProvider#isNether"),
    t!("DimensionType", "hasRaids", "boolean hasRaids()", "worldgen", "Preserve whether raids can occur in this dimension.", "net/minecraft/world/level/dimension/DimensionType.html", "WorldProvider#isSurfaceWorld"),
    t!("DimensionType", "infiniburn", "TagKey<Block> infiniburn()", "worldgen", "Preserve the dimension's fire/infiniburn block tag; this changes how fire spreads and persists across terrain.", "net/minecraft/world/level/dimension/DimensionType.html", "WorldProvider#isNether"),
    t!("DimensionType", "effectsLocation", "ResourceLocation effectsLocation()", "worldgen", "Preserve the dimension effects key used to resolve its client-side sky/fog/cloud renderer.", "net/minecraft/world/level/dimension/DimensionType.html", "WorldProvider#getSkyRenderer; WorldProvider#getCloudRenderer; WorldProvider#getWeatherRenderer; WorldProvider#getFogColor; WorldProvider#getCloudColor; WorldProvider#calcSunriseSunsetColors"),
    t!("DimensionType", "fixedTime", "OptionalLong fixedTime()", "worldgen", "Preserve a fixed celestial time for dimensions whose WorldProvider overrides day/night angle or world time.", "net/minecraft/world/level/dimension/DimensionType.html", "WorldProvider#calculateCelestialAngle; WorldProvider#getWorldTime"),

    t!("BiomeSource", "getNoiseBiome", "Holder<Biome> getNoiseBiome(int, int, int, Climate.Sampler)", "worldgen", "Resolve a biome at quart coordinates, including vertical coordinate and climate sampler; convert block/chunk coordinates deliberately.", "net/minecraft/world/level/biome/BiomeSource.html", "WorldProvider#getWorldChunkManager; WorldProvider#registerWorldChunkManager; BiomeProvider#getBiomesForGeneration; WorldChunkManager#getBiomeGenAt; WorldChunkManager#getBiomesForGeneration; WorldChunkManager#loadBlockGeneratorData; GenLayer#getInts"),
    t!("BiomeSource", "possibleBiomes", "Set<Holder<Biome>> possibleBiomes()", "worldgen", "Declare every biome the source can return so structure placement, climate searches and registry validation see the complete biome set.", "net/minecraft/world/level/biome/BiomeSource.html", "WorldProvider#getWorldChunkManager; BiomeProvider#getBiomesToSpawnIn; WorldChunkManager#getBiomesToSpawnIn"),
    t!("BiomeSource", "getBiomesWithin", "Set<Holder<Biome>> getBiomesWithin(int, int, int, int, Climate.Sampler)", "worldgen", "Find all source biomes within the requested search radius while retaining quart-coordinate and climate-sampler semantics.", "net/minecraft/world/level/biome/BiomeSource.html", "WorldChunkManager#getBiomesToSpawnIn; BiomeProvider#areBiomesViable; BiomeProvider#getBiomes; WorldChunkManager#areBiomesViable"),
    t!("BiomeSource", "findBiomeHorizontal", "Pair<BlockPos, Holder<Biome>> findBiomeHorizontal(int, int, int, int, Predicate<Holder<Biome>>, RandomSource, Climate.Sampler)", "worldgen", "Preserve the search origin, radius, candidate predicate and random selection; do not replace with a global registry lookup.", "net/minecraft/world/level/biome/BiomeSource.html", "WorldChunkManager#findBiomePosition; BiomeProvider#findBiomePosition"),
    t!("Heightmap.Types", "isOpaque", "Predicate<BlockState> isOpaque()", "worldgen", "Use the selected heightmap predicate when implementing getBaseHeight; WORLD_SURFACE, OCEAN_FLOOR and motion-blocking heightmaps intentionally disagree for the same generated column.", "net/minecraft/world/level/levelgen/Heightmap.Types.html", "ChunkGenerator#getBaseHeight; IChunkGenerator#getHeight"),
    t!("Biome", "coldEnoughToSnow", "boolean coldEnoughToSnow(BlockPos)", "worldgen", "Evaluate the biome's altitude-adjusted cold threshold at the actual block position; do not replace position-aware legacy temperature checks with getBaseTemperature().", "net/minecraft/world/level/biome/Biome.html", "BiomeGenBase#func_180626_a; BiomeGenBase#genTerrainBlocks"),
    t!("Biome", "getGenerationSettings", "BiomeGenerationSettings getGenerationSettings()", "worldgen", "Read the biome's ordered configured carvers and placed-feature lists after biome modifiers have been applied.", "net/minecraft/world/level/biome/Biome.html", "BiomeGenBase#createBiomeDecorator; BiomeGenBase#decorate"),
    t!("Biome", "getMobSettings", "MobSpawnSettings getMobSettings()", "worldgen", "Read weighted biome spawners and entity spawn costs after biome modifiers; keep this distinct from structure-specific spawn overrides.", "net/minecraft/world/level/biome/Biome.html", "BiomeGenBase#getSpawnableList; BiomeGenBase#getSpawningChance"),
    t!("Biome", "getBaseTemperature", "float getBaseTemperature()", "worldgen", "Return the biome base temperature; position-adjusted temperature is a separate calculation used for snow and precipitation.", "net/minecraft/world/level/biome/Biome.html", "BiomeGenBase#getFloatTemperature; BiomeGenBase#getFloatRainfall"),

    t!("Biome", "getModifiedClimateSettings", "Biome.ClimateSettings getModifiedClimateSettings()", "worldgen", "Read post-biome-modifier climate values; this is the source for temperature, downfall, precipitation and temperature modifier, not client visual effects.", "net/minecraft/world/level/biome/Biome.html", "WorldChunkManager#getRainfall; WorldChunkManager#getTemperatureAtHeight; BiomeGenBase#getFloatTemperature; BiomeGenBase#getFloatRainfall"),
    t!("Biome.ClimateSettings", "temperature", "float temperature()", "worldgen", "Read the climate base temperature before position/altitude temperature adjustment; keep the source temperature modifier when porting snow and freezing checks.", "net/minecraft/world/level/biome/Biome.ClimateSettings.html", "WorldChunkManager#getTemperatureAtHeight; BiomeGenBase#getFloatTemperature"),
    t!("Biome.ClimateSettings", "downfall", "float downfall()", "worldgen", "Read biome rainfall/downfall independently from precipitation enabled and current weather.", "net/minecraft/world/level/biome/Biome.ClimateSettings.html", "WorldChunkManager#getRainfall; BiomeGenBase#getFloatRainfall"),
    t!("Biome.ClimateSettings", "hasPrecipitation", "boolean hasPrecipitation()", "worldgen", "Preserve the biome precipitation flag independently from rainfall intensity and dimension weather.", "net/minecraft/world/level/biome/Biome.ClimateSettings.html", "BiomeGenBase#canRain; BiomeGenBase#getEnableSnow"),

    t!("Biome", "hasPrecipitation", "boolean hasPrecipitation()", "worldgen", "Preserve the biome precipitation flag separately from temperature, downfall amount and current weather.", "net/minecraft/world/level/biome/Biome.html", "BiomeGenBase#getEnableSnow; BiomeGenBase#canRain; BiomeGenBase#isSnowyBiome"),
    t!("BiomeGenerationSettings", "getCarvers", "Iterable<Holder<ConfiguredWorldCarver<?>>> getCarvers(GenerationStep.Carving)", "worldgen", "Retrieve carvers for one carving stage without merging or reordering other stages.", "net/minecraft/world/level/biome/BiomeGenerationSettings.html", "MapGenBase#func_151539_a"),
    t!("BiomeGenerationSettings", "features", "List<HolderSet<PlacedFeature>> features()", "worldgen", "Return ordered placed-feature holder sets by decoration step; the same feature registered twice or in inconsistent order can cause a feature-cycle failure.", "net/minecraft/world/level/biome/BiomeGenerationSettings.html", "BiomeGenBase#decorate; BiomeGenBase#addDefaultFlowers; BiomeGenBase#addFlower; BiomeDecorator#generateOres; BiomeDecorator#generateTrees; BiomeDecorator#generateGrass; BiomeDecorator#generateFlowers; BiomeDecorator#generateBigMushrooms; BiomeDecorator#generateCacti; BiomeDecorator#generateWater; BiomeDecorator#generateLakes; BiomeGenBase#getRandomWorldGenForTrees; BiomeGenBase#getRandomWorldGenForGrass"),
    t!("BiomeGenerationSettings", "hasFeature", "boolean hasFeature(PlacedFeature)", "worldgen", "Test whether a placed feature occurs in the biome's generation settings without confusing it with a configured feature.", "net/minecraft/world/level/biome/BiomeGenerationSettings.html", "BiomeGenBase#getRandomWorldGenForTrees; BiomeGenBase#getRandomWorldGenForGrass"),
    t!("MobSpawnSettings", "getMobs", "WeightedRandomList<MobSpawnSettings.SpawnerData> getMobs(MobCategory)", "worldgen", "Return the weighted spawn entries for one modern mob category; retain source weight, minimum group and maximum group values.", "net/minecraft/world/level/biome/MobSpawnSettings.html", "BiomeGenBase#getSpawnableList; BiomeGenBase#addSpawn; BiomeManager#addBiome; BiomeManager#getBiomes; EntityRegistry#addSpawn; IChunkGenerator#getPossibleCreatures; IChunkProvider#getPossibleCreatures; WorldEvent.PotentialSpawns#getList; ForgeEventFactory#getPotentialSpawns"),
    t!("MobSpawnSettings", "getCreatureProbability", "float getCreatureProbability()", "worldgen", "Preserve the biome's creature spawn probability independently of weighted spawn entries.", "net/minecraft/world/level/biome/MobSpawnSettings.html", "BiomeGenBase#getSpawningChance; WorldEvent.PotentialSpawns#getType"),
    t!("MobSpawnSettings", "getMobSpawnCost", "MobSpawnSettings.MobSpawnCost getMobSpawnCost(EntityType<?>)", "worldgen", "Preserve per-entity spawn cost and charge when the source has density-based spawn controls.", "net/minecraft/world/level/biome/MobSpawnSettings.html", "BiomeGenBase#getSpawnableList"),
    t!("Feature", "place", "boolean place(FeaturePlaceContext<FC>)", "worldgen", "Implement the placement algorithm using the supplied worldgen level, generator, deterministic random source, origin and typed configuration.", "net/minecraft/world/level/levelgen/feature/Feature.html", "WorldGenerator#generate; WorldGenMinable#generate; WorldGenTrees#generate; WorldGenBigTree#generate; WorldGenFlowers#generate; WorldGenLiquids#generate; WorldGenDungeons#generate; IWorldGenerator#generate; OreGenEvent.GenerateMinable#getGenerator"),
    t!("ConfiguredFeature", "place", "boolean place(WorldGenLevel, ChunkGenerator, RandomSource, BlockPos)", "worldgen", "Bind a feature implementation to its immutable configuration; preserve its placement origin and random stream.", "net/minecraft/world/level/levelgen/feature/ConfiguredFeature.html", "WorldGenerator#generate; WorldGenMinable#generate; WorldGenTrees#generate; WorldGenBigTree#generate"),
    t!("PlacedFeature", "place", "boolean place(WorldGenLevel, ChunkGenerator, RandomSource, BlockPos)", "worldgen", "Apply the configured feature and its ordered placement modifiers; preserve count, rarity, in-square, heightmap and biome constraints.", "net/minecraft/world/level/levelgen/placement/PlacedFeature.html", "WorldGenerator#generate; WorldGenerator#setScale; WorldGenerator#setHeightRange; BiomeDecorator#generateOres; BiomeDecorator#generateTrees; BiomeDecorator#generateFlowers"),
    t!("PlacedFeature", "placeWithBiomeCheck", "boolean placeWithBiomeCheck(WorldGenLevel, ChunkGenerator, RandomSource, BlockPos)", "worldgen", "Place only when the configured feature is allowed by the biome at the target position; retain source biome checks and placement origin.", "net/minecraft/world/level/levelgen/placement/PlacedFeature.html", "WorldGenerator#generate; BiomeGenBase#decorate"),
    t!("FeaturePlaceContext", "level", "WorldGenLevel level()", "worldgen", "Use the stage-aware worldgen level for block reads and writes; avoid ServerLevel chunk requests that can deadlock during generation.", "net/minecraft/world/level/levelgen/feature/FeaturePlaceContext.html", "WorldGenerator#generate"),
    t!("FeaturePlaceContext", "chunkGenerator", "ChunkGenerator chunkGenerator()", "worldgen", "Expose the active generator to features that depend on terrain/height calculations.", "net/minecraft/world/level/levelgen/feature/FeaturePlaceContext.html", "WorldGenerator#generate"),
    t!("FeaturePlaceContext", "random", "RandomSource random()", "worldgen", "Use the supplied feature random stream; do not seed a fresh global Random when porting placement logic.", "net/minecraft/world/level/levelgen/feature/FeaturePlaceContext.html", "WorldGenerator#generate"),
    t!("FeaturePlaceContext", "origin", "BlockPos origin()", "worldgen", "Preserve the exact feature origin and transform local offsets from that position.", "net/minecraft/world/level/levelgen/feature/FeaturePlaceContext.html", "WorldGenerator#generate"),
    t!("FeaturePlaceContext", "config", "FC config()", "worldgen", "Read the feature's typed configuration instead of relying on class-name-specific constants.", "net/minecraft/world/level/levelgen/feature/FeaturePlaceContext.html", "WorldGenMinable#generate; WorldGenTrees#generate"),
    t!("PlacementModifier", "getPositions", "Stream<BlockPos> getPositions(PlacementContext, RandomSource, BlockPos)", "worldgen", "Transform the feature origin into candidate positions; preserve modifier order and random consumption for repeatable counts and offsets.", "net/minecraft/world/level/levelgen/placement/PlacementModifier.html", "WorldGenerator#setScale; WorldGenerator#setHeightRange"),
    t!("WorldCarver", "configured", "ConfiguredWorldCarver<C> configured(C)", "worldgen", "Pair a carver implementation with its typed configuration before adding it to biome carving settings.", "net/minecraft/world/level/levelgen/carver/WorldCarver.html", "MapGenBase#generate; MapGenBase#func_151539_a"),
    t!("WorldCarver", "configuredCodec", "MapCodec<ConfiguredWorldCarver<C>> configuredCodec()", "worldgen", "Expose the configured-carver codec used when registering and decoding carver data.", "net/minecraft/world/level/levelgen/carver/WorldCarver.html", ""),
    t!("WorldCarver", "getRange", "int getRange()", "worldgen", "Return the chunk reach required by this carver; generation must respect neighboring-chunk availability.", "net/minecraft/world/level/levelgen/carver/WorldCarver.html", "MapGenBase#generate"),
    t!("WorldCarver", "carveBlock", "boolean carveBlock(CarvingContext, C, ChunkAccess, Function<BlockPos, Holder<Biome>>, CarvingMask, BlockPos.MutableBlockPos, BlockPos.MutableBlockPos, Aquifer, MutableBoolean)", "worldgen", "Override only when the source customizes individual cave block writes. Preserve carving-mask coordinates, top/filler restoration and the source-specific replacement predicate; calling the vanilla implementation would silently replace the target state with aquifer output.", "net/minecraft/world/level/levelgen/carver/WorldCarver.html", "MapGenCaves#digBlock; MapGenCaves#func_175793_a; MapGenRavine#digBlock"),
    t!("WorldCarver", "canReplaceBlock", "boolean canReplaceBlock(C, BlockState)", "worldgen", "Translate the legacy state and block-above predicate into the configured carver's target-state filter. Keep custom top/filler checks separate when the source's digBlock bypasses the normal predicate.", "net/minecraft/world/level/levelgen/carver/WorldCarver.html", "MapGenCaves#canReplaceBlock; MapGenCaves#func_175793_a; MapGenRavine#canReplaceBlock"),
    t!("CaveWorldCarver", "carve", "boolean carve(CarvingContext, CaveCarverConfiguration, ChunkAccess, Function<BlockPos, Holder<Biome>>, RandomSource, Aquifer, ChunkPos, CarvingMask)", "worldgen", "The vanilla cave path sampler runs for one source chunk and clips into the target chunk. Match legacy source-chunk chance and seed separately; custom carveBlock overrides affect block replacement, not path geometry.", "net/minecraft/world/level/levelgen/carver/CaveWorldCarver.html", "MapGenCaves#recursiveGenerate"),
    t!("CaveWorldCarver", "createRoom", "void createRoom(CarvingContext, CaveCarverConfiguration, ChunkAccess, Function<BlockPos, Holder<Biome>>, Aquifer, double, double, double, float, double, CarvingMask, WorldCarver.CarveSkipChecker)", "worldgen", "Preserve room origin, radius, vertical ratio, source-chunk ownership and clipping when adapting a legacy cave room.", "net/minecraft/world/level/levelgen/carver/CaveWorldCarver.html", "MapGenCaves#addRoom"),
    t!("CaveWorldCarver", "createTunnel", "void createTunnel(CarvingContext, CaveCarverConfiguration, ChunkAccess, Function<BlockPos, Holder<Biome>>, long, Aquifer, double, double, double, double, double, float, float, float, int, int, double, CarvingMask, WorldCarver.CarveSkipChecker)", "worldgen", "Keep the per-tunnel seed, yaw/pitch recurrence, branch point, length, vertical/horizontal scale and mask clipping distinct from surface replacement.", "net/minecraft/world/level/levelgen/carver/CaveWorldCarver.html", "MapGenCaves#addTunnel"),
    t!("CarvingMask", "set", "void set(int, int, int)", "worldgen", "Mark chunk-local X/Z and absolute Y after a block has actually been carved; avoid passing world X/Z directly.", "net/minecraft/world/level/chunk/CarvingMask.html", "MapGenCaves#digBlock; MapGenRavine#digBlock"),
    t!("CarvingMask", "get", "boolean get(int, int, int)", "worldgen", "Check the existing chunk-local carving bit before attempting a second write at the same position.", "net/minecraft/world/level/chunk/CarvingMask.html", "MapGenBase#generate; MapGenCaves#addTunnel"),
    t!("ConfiguredWorldCarver", "carve", "boolean carve(CarvingContext, ChunkAccess, Function<BlockPos, Holder<Biome>>, RandomSource, Aquifer, ChunkPos, CarvingMask)", "worldgen", "Execute one configured carver with biome lookup, aquifer and carving mask; preserve per-chunk start and cave-fluid rules.", "net/minecraft/world/level/levelgen/carver/ConfiguredWorldCarver.html", "MapGenBase#generate; MapGenBase#func_151539_a; MapGenCaves#recursiveGenerate; MapGenRavine#recursiveGenerate"),
    t!("ConfiguredWorldCarver", "isStartChunk", "boolean isStartChunk(RandomSource)", "worldgen", "Decide whether this chunk begins a carver path using the supplied random source and configuration.", "net/minecraft/world/level/levelgen/carver/ConfiguredWorldCarver.html", "MapGenBase#generate"),
    t!("ServerLevel", "getStructureManager", "StructureTemplateManager getStructureManager()", "worldgen", "Access the level's cached template manager for datapack structure templates; use during server-side placement rather than resolving client resources.", "net/minecraft/server/level/ServerLevel.html", "WorldServer#getStructureTemplateManager; WorldGenStructure#generate"),
    t!("MinecraftServer", "getStructureManager", "StructureTemplateManager getStructureManager()", "worldgen", "Access the server-wide template manager shared across dimensions; this matches legacy WorldGenStructure helpers that resolve NBT templates through the overworld server manager.", "net/minecraft/server/MinecraftServer.html", "WorldServer#getStructureTemplateManager; IStructure#worldServer; WorldGenStructure#loadTemplate"),

    t!("StructureTemplateManager", "get", "Optional<StructureTemplate> get(ResourceLocation)", "worldgen", "Resolve a namespaced structure template and preserve the missing-resource case instead of silently creating an empty template.", "net/minecraft/world/level/levelgen/structure/templatesystem/StructureTemplateManager.html", "TemplateManager#get; WorldServer#getStructureTemplateManager; WorldGenStructure#generate"),
    t!("StructureTemplateManager", "getOrCreate", "StructureTemplate getOrCreate(ResourceLocation)", "worldgen", "Create or retrieve a mutable template only when the source explicitly expects an empty template to be created for a missing id.", "net/minecraft/world/level/levelgen/structure/templatesystem/StructureTemplateManager.html", "TemplateManager#get"),
    t!("StructureTemplate", "placeInWorld", "boolean placeInWorld(ServerLevelAccessor, BlockPos, BlockPos, StructurePlaceSettings, RandomSource, int)", "worldgen", "Place the template with the source origin, pivot, rotation, processor settings, random stream and block flags; this is template placement, not a registered StructureStart.", "net/minecraft/world/level/levelgen/structure/templatesystem/StructureTemplate.html", "Template#addBlocksToWorld; Template#addBlocksToWorldChunk; WorldGenStructure#generate"),
    t!("StructureTemplate", "getBoundingBox", "BoundingBox getBoundingBox(StructurePlaceSettings, BlockPos)", "worldgen", "Calculate transformed template bounds before chunk clipping; keep rotation, mirror and pivot consistent with placement.", "net/minecraft/world/level/levelgen/structure/templatesystem/StructureTemplate.html", "Template#getTransformedSize; Template#transformedBlockPos"),
    t!("StructurePlaceSettings", "setMirror", "StructurePlaceSettings setMirror(Mirror)", "worldgen", "Preserve the mirror transform from legacy template placement settings; NONE means coordinates and handedness are not reflected.", "net/minecraft/world/level/levelgen/structure/templatesystem/StructurePlaceSettings.html", "PlacementSettings#setMirror; WorldGenStructure#generate"),
    t!("StructurePlaceSettings", "setIgnoreEntities", "StructurePlaceSettings setIgnoreEntities(boolean)", "worldgen", "Carry the legacy decision to include or exclude NBT template entities; false keeps saved entities eligible for placement.", "net/minecraft/world/level/levelgen/structure/templatesystem/StructurePlaceSettings.html", "PlacementSettings#setIgnoreEntities; WorldGenStructure#generate"),
    t!("StructurePlaceSettings", "setRotation", "StructurePlaceSettings setRotation(Rotation)", "worldgen", "Preserve the template's exact rotation and fluent settings chain; a rotation changes both placement coordinates and bounding boxes.", "net/minecraft/world/level/levelgen/structure/templatesystem/StructurePlaceSettings.html", "Rotation; Template#addBlocksToWorld; WorldGenStructure#generate"),
    t!("Structure", "generate", "StructureStart generate(RegistryAccess, ChunkGenerator, BiomeSource, RandomState, StructureTemplateManager, long, ChunkPos, int, LevelHeightAccessor, Predicate<Holder<Biome>>)", "worldgen", "Create a structure start from registry settings, seed, biome validity and chunk placement; preserve spacing/separation and reference count.", "net/minecraft/world/level/levelgen/structure/Structure.html", "MapGenStructure#generate; MapGenStructure#generateStructure; MapGenStructure#getStructureStart; StructureStart#generateStructure"),
    t!("Structure", "afterPlace", "void afterPlace(WorldGenLevel, StructureManager, ChunkGenerator, RandomSource, BoundingBox, ChunkPos, PiecesContainer)", "worldgen", "Run structure post-placement processing after its pieces have been placed in the affected chunk.", "net/minecraft/world/level/levelgen/structure/Structure.html", "MapGenStructure#generateStructure"),
    t!("Structure", "step", "GenerationStep.Decoration step()", "worldgen", "Select the decoration stage at which structure pieces are placed relative to biome features.", "net/minecraft/world/level/levelgen/structure/Structure.html", "MapGenStructure#generate; MapGenStructure#generateStructure"),
    t!("StructureManager", "getAllStructuresAt", "Map<Structure, LongSet> getAllStructuresAt(BlockPos)", "worldgen", "Return all structure starts/references containing the position; do not reduce multi-structure overlap to a single boolean.", "net/minecraft/world/level/StructureManager.html", "IChunkGenerator#isInsideStructure; IChunkGenerator#isPositionInStructure; MapGenStructure#getStructureAt; MapGenStructure#getStructureStart"),
    t!("StructureManager", "getStructureAt", "StructureStart getStructureAt(BlockPos, Structure)", "worldgen", "Resolve a structure start at the position for the requested structure type.", "net/minecraft/world/level/StructureManager.html", "IChunkGenerator#isInsideStructure; IChunkGenerator#isPositionInStructure"),
    t!("StructureManager", "getStructureWithPieceAt", "StructureStart getStructureWithPieceAt(BlockPos, Predicate<Holder<Structure>>)", "worldgen", "Find the structure start whose piece contains the position using a holder-aware predicate.", "net/minecraft/world/level/StructureManager.html", "IChunkGenerator#isInsideStructure; IChunkGenerator#isPositionInStructure"),
    t!("StructureStart", "placeInChunk", "void placeInChunk(WorldGenLevel, StructureManager, ChunkGenerator, RandomSource, BoundingBox, ChunkPos)", "worldgen", "Place only the clipped structure-piece region for this chunk; preserve structure bounding box, random source and chunk ownership.", "net/minecraft/world/level/levelgen/structure/StructureStart.html", "IChunkGenerator#recreateStructures; StructureStart#generateStructure"),
    t!("StructureStart", "getBoundingBox", "BoundingBox getBoundingBox()", "worldgen", "Return the full start bounds used for reference propagation and clipping structure pieces across chunks.", "net/minecraft/world/level/levelgen/structure/StructureStart.html", "IChunkGenerator#recreateStructures"),
    t!("StructureStart", "isValid", "boolean isValid()", "worldgen", "Distinguish a valid generated structure start from the invalid sentinel; do not write an empty start as a structure.", "net/minecraft/world/level/levelgen/structure/StructureStart.html", "IChunkGenerator#recreateStructures"),
    t!("StructurePiece", "postProcess", "void postProcess(WorldGenLevel, StructureManager, ChunkGenerator, RandomSource, BoundingBox, ChunkPos, BlockPos)", "worldgen", "Generate one piece inside the supplied chunk clip; preserve local/world coordinate transforms, bounds checks, block placement order and loot setup.", "net/minecraft/world/level/levelgen/structure/StructurePiece.html", "StructureComponent#addComponentParts; StructureComponent#fillWithBlocks; StructureComponent#fillWithRandomizedBlocks; StructureComponent#buildComponent"),

    t!("StructurePlacement", "isStructureChunk", "boolean isStructureChunk(ChunkGeneratorStructureState, int, int)", "worldgen", "Evaluate the placement policy for the candidate chunk using the current world seed, structure state, exclusion zones and frequency reduction; do not approximate it with a random chance per chunk.", "net/minecraft/world/level/levelgen/structure/placement/StructurePlacement.html", "MapGenStructure#canSpawnStructureAtCoords"),
    t!("StructurePlacement", "applyAdditionalChunkRestrictions", "boolean applyAdditionalChunkRestrictions(int, int, long)", "worldgen", "Apply placement-specific region restrictions with the exact level seed; keep this separate from biome validity and spacing/separation.", "net/minecraft/world/level/levelgen/structure/placement/StructurePlacement.html", "MapGenStructure#canSpawnStructureAtCoords"),
    t!("StructurePlacement", "applyInteractionsWithOtherStructures", "boolean applyInteractionsWithOtherStructures(ChunkGeneratorStructureState, int, int)", "worldgen", "Respect exclusion zones and structure interactions before accepting a candidate start.", "net/minecraft/world/level/levelgen/structure/placement/StructurePlacement.html", "MapGenStructure#canSpawnStructureAtCoords"),
    t!("StructurePlacement", "getLocatePos", "BlockPos getLocatePos(ChunkPos)", "worldgen", "Convert the accepted structure chunk into its configured locate position and offset; do not assume the chunk origin is the structure origin.", "net/minecraft/world/level/levelgen/structure/placement/StructurePlacement.html", "MapGenStructure#getNearestStructurePos"),
    t!("ChunkGeneratorStructureState", "ensureStructuresGenerated", "void ensureStructuresGenerated()", "worldgen", "Generate and cache concentric-ring placement positions before structure lookups; preserve the same level seed and possible structure-set registry.", "net/minecraft/world/level/chunk/ChunkGeneratorStructureState.html", "MapGenStructure#getStructureStart; MapGenStructure#getCoordList"),
    t!("ChunkGeneratorStructureState", "getLevelSeed", "long getLevelSeed()", "worldgen", "Return the exact level seed used by structure placement and start-generation random streams.", "net/minecraft/world/level/chunk/ChunkGeneratorStructureState.html", "MapGenStructure#canSpawnStructureAtCoords"),
    t!("ChunkGeneratorStructureState", "getPlacementsForStructure", "List<StructurePlacement> getPlacementsForStructure(Holder<Structure>)", "worldgen", "Resolve every placement registered for one structure holder; a structure may participate in multiple structure sets.", "net/minecraft/world/level/chunk/ChunkGeneratorStructureState.html", "MapGenStructure#getStructureStart"),
    t!("ChunkGeneratorStructureState", "getRingPositionsFor", "List<ChunkPos> getRingPositionsFor(ConcentricRingsStructurePlacement)", "worldgen", "Return the precomputed ring positions for concentric structure placement; preserve search radius and deterministic ring ordering.", "net/minecraft/world/level/chunk/ChunkGeneratorStructureState.html", "MapGenStructure#getCoordList"),
    t!("ChunkGeneratorStructureState", "hasStructureChunkInRange", "boolean hasStructureChunkInRange(Holder<StructureSet>, int, int, int)", "worldgen", "Check whether a structure set has a valid candidate inside the supplied chunk range, including biome/placement constraints.", "net/minecraft/world/level/chunk/ChunkGeneratorStructureState.html", "MapGenStructure#canSpawnStructureAtCoords"),
    t!("ChunkGeneratorStructureState", "possibleStructureSets", "List<Holder<StructureSet>> possibleStructureSets()", "worldgen", "Enumerate the dimension's registry-backed structure sets rather than inferring available structures from class names.", "net/minecraft/world/level/chunk/ChunkGeneratorStructureState.html", "MapGenStructure#getStructureName"),
    t!("RandomSpreadStructurePlacement", "getPotentialStructureChunk", "ChunkPos getPotentialStructureChunk(long, int, int)", "worldgen", "Reproduce the legacy region-to-chunk candidate calculation using seed, region coordinates, spacing, separation, spread type and salt.", "net/minecraft/world/level/levelgen/structure/placement/RandomSpreadStructurePlacement.html", "MapGenStructure#canSpawnStructureAtCoords; MapGenStructure#findNearestStructurePosBySpacing"),
    t!("RandomSpreadStructurePlacement", "spacing", "int spacing()", "worldgen", "Preserve the maximum candidate region size; spacing is not the same quantity as separation.", "net/minecraft/world/level/levelgen/structure/placement/RandomSpreadStructurePlacement.html", "MapGenStructure#canSpawnStructureAtCoords"),
    t!("RandomSpreadStructurePlacement", "separation", "int separation()", "worldgen", "Preserve the minimum gap between candidate starts and validate it against spacing.", "net/minecraft/world/level/levelgen/structure/placement/RandomSpreadStructurePlacement.html", "MapGenStructure#canSpawnStructureAtCoords"),
    t!("RandomSpreadStructurePlacement", "spreadType", "RandomSpreadType spreadType()", "worldgen", "Preserve linear/triangular region spread when choosing the candidate chunk; changing it changes all structure positions.", "net/minecraft/world/level/levelgen/structure/placement/RandomSpreadStructurePlacement.html", "MapGenStructure#canSpawnStructureAtCoords"),
    t!("StructureSet", "structures", "List<StructureSet.StructureSelectionEntry> structures()", "worldgen", "Retain every weighted structure entry in the set and its ordering/selection behavior.", "net/minecraft/world/level/levelgen/structure/StructureSet.html", "MapGenStructure#getStructureName; MapGenStructure#getStructureStart"),
    t!("StructureSet", "placement", "StructurePlacement placement()", "worldgen", "Bind the set to its exact placement strategy; the same structure type with a different spacing/salt is a different world-generation contract.", "net/minecraft/world/level/levelgen/structure/StructureSet.html", "MapGenStructure#canSpawnStructureAtCoords"),

    t!("RandomState", "getOrCreateNoise", "NormalNoise getOrCreateNoise(ResourceKey<NormalNoise.NoiseParameters>)", "worldgen", "Resolve a seeded noise instance from the world's noise registry; preserve parameter key, octave layout and seed.", "net/minecraft/world/level/levelgen/RandomState.html", "NoiseGeneratorOctaves#generateNoiseOctaves; NoiseGeneratorPerlin#func_151599_a"),
    t!("PositionalRandomFactory", "at", "RandomSource at(int, int, int)", "worldgen", "Create a deterministic random stream for one position from a world-seed-backed factory; preserve the namespace/key salt and coordinates.", "net/minecraft/world/level/levelgen/PositionalRandomFactory.html", "Chunk#getRandomWithSeed"),
    t!("RandomSource", "nextLong", "long nextLong()", "worldgen", "Consume the next deterministic value from the supplied stream; do not create a fresh java.util.Random at each sample or skip calls.", "net/minecraft/util/RandomSource.html", "NoiseGeneratorOctaves#<init>; NoiseGeneratorImproved#<init>; NoiseGeneratorSimplex#<init>"),
    t!("RandomState", "getOrCreateRandomFactory", "PositionalRandomFactory getOrCreateRandomFactory(ResourceLocation)", "worldgen", "Create deterministic positional random streams keyed by a stable ResourceLocation; do not substitute an unseeded Random.", "net/minecraft/world/level/levelgen/RandomState.html", "Chunk#getRandomWithSeed"),
    t!("RandomState", "router", "NoiseRouter router()", "worldgen", "Expose the density-function router defining terrain, aquifers, climate and ore veins for this world's noise settings.", "net/minecraft/world/level/levelgen/RandomState.html", ""),
    t!("RandomState", "sampler", "Climate.Sampler sampler()", "worldgen", "Expose the sampler used by biome sources to resolve climate at quart coordinates.", "net/minecraft/world/level/levelgen/RandomState.html", "WorldProvider#getWorldChunkManager"),
    t!("NoiseRouter", "finalDensity", "DensityFunction finalDensity()", "worldgen", "Read the final terrain density function; preserve density sign/cutoff and interpolation semantics when translating legacy height maps.", "net/minecraft/world/level/levelgen/NoiseRouter.html", "NoiseGeneratorOctaves#generateNoiseOctaves"),
    t!("NoiseRouter", "initialDensityWithoutJaggedness", "DensityFunction initialDensityWithoutJaggedness()", "worldgen", "Read the pre-jagged density input used by the noise-based terrain pipeline.", "net/minecraft/world/level/levelgen/NoiseRouter.html", "NoiseGeneratorOctaves#generateNoiseOctaves"),
    t!("NoiseRouter", "temperature", "DensityFunction temperature()", "worldgen", "Read the temperature climate density function used by biome selection and surface behavior.", "net/minecraft/world/level/levelgen/NoiseRouter.html", "WorldProvider#getWorldChunkManager"),
    t!("NoiseRouter", "vegetation", "DensityFunction vegetation()", "worldgen", "Read the vegetation climate density function; do not conflate with biome surface vegetation placement.", "net/minecraft/world/level/levelgen/NoiseRouter.html", "BiomeGenBase#getRandomWorldGenForGrass"),
    t!("NormalNoise", "getValue", "double getValue(double, double, double)", "worldgen", "Sample seeded 3D octave noise; preserve coordinate scales, octave amplitudes and call order for deterministic terrain parity.", "net/minecraft/world/level/levelgen/synth/NormalNoise.html", "NoiseGeneratorOctaves#generateNoiseOctaves; NoiseGeneratorPerlin#getRegion; NoiseGeneratorPerlin#getValue; NoiseGeneratorImproved#populateNoiseArray"),
    t!("NormalNoise", "maxValue", "double maxValue()", "worldgen", "Return the amplitude bound for the configured octave set when normalizing a noise contribution.", "net/minecraft/world/level/levelgen/synth/NormalNoise.html", ""),
    t!("ChunkAccess", "getBlockState", "BlockState getBlockState(BlockPos)", "worldgen", "Read staged chunk data without forcing a FULL chunk load; retain prototype-chunk visibility rules during generation.", "net/minecraft/world/level/chunk/ChunkAccess.html", "ChunkPrimer#getBlockState"),
    t!("ChunkAccess", "setBlockState", "BlockState setBlockState(BlockPos, BlockState, boolean)", "worldgen", "Write a block into the current generation stage and preserve the moved/unchecked flag and block-entity behavior.", "net/minecraft/world/level/chunk/ChunkAccess.html", "ChunkPrimer#setBlockState"),

    t!("FMLCommonSetupEvent", "enqueueWork", "void enqueueWork(Runnable)", "lifecycle", "Queue common setup work after registries are ready; don't register objects late.", "net/neoforged/fml/event/lifecycle/FMLCommonSetupEvent.html", "FMLPreInitializationEvent; FMLInitializationEvent"),
    t!("InterModEnqueueEvent", "enqueueWork", "void enqueueWork(Runnable)", "lifecycle", "Enqueue inter-mod messages in the dedicated lifecycle phase.", "net/neoforged/fml/event/lifecycle/InterModEnqueueEvent.html", "FMLPostInitializationEvent"),
    t!("FoodProperties", "nutrition", "int nutrition()", "food", "Nutrition value used for hunger restoration.", "net/minecraft/world/food/FoodProperties.html", "ItemFood#getHealAmount; ItemFood#func_150905_g"),
    t!("FoodProperties", "saturation", "float saturation()", "food", "Saturation value used with nutrition; preserve float precision.", "net/minecraft/world/food/FoodProperties.html", "ItemFood#getSaturationModifier; ItemFood#func_150906_h"),
    t!("FoodProperties.Builder", "nutrition", "FoodProperties.Builder nutrition(int)", "food", "Builds the nutrition field of stack-independent food properties.", "net/minecraft/world/food/FoodProperties.Builder.html", "ItemFood#getHealAmount; ItemFood#func_150905_g"),
    t!("FoodProperties.Builder", "saturationModifier", "FoodProperties.Builder saturationModifier(float)", "food", "Builds saturation; preserve the source modifier rather than treating it as a whole-number value.", "net/minecraft/world/food/FoodProperties.Builder.html", "ItemFood#getSaturationModifier; ItemFood#func_150906_h"),
    t!("FoodProperties.Builder", "alwaysEdible", "FoodProperties.Builder alwaysEdible()", "food", "Removes the hunger requirement for consuming the food item.", "net/minecraft/world/food/FoodProperties.Builder.html", "ItemFood#setAlwaysEdible"),
    t!("FoodProperties.Builder", "effect", "FoodProperties.Builder effect(Supplier<MobEffectInstance>, float)", "food", "Adds a probability-based food effect; preserve the legacy effect instance, duration, amplifier and probability.", "net/minecraft/world/food/FoodProperties.Builder.html", "ItemFood#setPotionEffect"),
    t!("FoodProperties.Builder", "build", "FoodProperties build()", "food", "Finalize the immutable food properties object for Item.Properties.food.", "net/minecraft/world/food/FoodProperties.Builder.html", "ItemFood#setAlwaysEdible; ItemFood#setPotionEffect"),
    t!("ItemTags", "WOLF_FOOD", "TagKey<Item> WOLF_FOOD", "food_tags", "Data-driven wolf-food classification replaces the legacy ItemFood predicate; populate the tag in data resources.", "net/minecraft/tags/ItemTags.html", "ItemFood#isWolfsFavoriteMeat"),
    t!("BlockBehaviour.BlockStateBase", "getOffset", "Vec3 getOffset(BlockGetter, BlockPos)", "block_state", "Returns a per-position visual/model offset; convert old enum offset modes to this computed vector.", "net/minecraft/world/level/block/state/BlockBehaviour.BlockStateBase.html", "Block#getOffsetType; Block#getOffset"),
    t!("BlockBehaviour.BlockStateBase", "getRenderShape", "RenderShape getRenderShape()", "block_rendering", "Translate the legacy render-type enum to modern MODEL, INVISIBLE, or ENTITYBLOCK_ANIMATED semantics; block render layers are registered separately.", "net/minecraft/world/level/block/state/BlockBehaviour.BlockStateBase.html", "Block#getRenderType"),
    t!("BlockBehaviour.BlockStateBase", "isFaceSturdy", "boolean isFaceSturdy(BlockGetter, BlockPos, Direction)", "block_shape", "Face support is state, position and direction dependent; preserve the old attachment face test.", "net/minecraft/world/level/block/state/BlockBehaviour.BlockStateBase.html", "Block#isExceptionBlockForAttaching; Block#isExceptBlockForAttachWithPiston; Block#isSideSolid; Block#isBlockSolid; Block#canPlaceTorchOnTop"),
    t!("BlockBehaviour.BlockStateBase", "isSolidRender", "boolean isSolidRender(BlockGetter, BlockPos)", "block_rendering", "State-aware solidity/render occlusion test; preserve differences from collision shape and light occlusion.", "net/minecraft/world/level/block/state/BlockBehaviour.BlockStateBase.html", "Block#isVisuallyOpaque"),
    t!("BlockBehaviour.BlockStateBase", "requiresCorrectToolForDrops", "boolean requiresCorrectToolForDrops()", "tool", "Indicates whether a block state requires an appropriate tool; translate numeric harvest-level rules into modern tool tags/rules.", "net/minecraft/world/level/block/state/BlockBehaviour.BlockStateBase.html", "Block#getHarvestLevel"),
    t!("BlockBehaviour.Properties", "friction", "BlockBehaviour.Properties friction(float)", "block_physics", "Set block friction/slipperiness at block construction; dynamic legacy overrides need an explicit adapter.", "net/minecraft/world/level/block/state/BlockBehaviour.Properties.html", "Block#getSlipperiness"),
    t!("BlockColor", "getColor", "int getColor(BlockState, BlockAndTintGetter, BlockPos, int)", "rendering", "Compute the tint for a state and tint index; preserve positional and tint-index inputs.", "net/minecraft/client/color/block/BlockColor.html", "Block#colorMultiplier; Block#getRenderColor"),
    t!("RegisterColorHandlersEvent.Block", "register", "void register(BlockColor, Block...)", "rendering", "Register client-only block tint handlers on the mod event bus rather than overriding the block color callback.", "net/neoforged/neoforge/client/event/RegisterColorHandlersEvent.Block.html", "Block#colorMultiplier; Block#getRenderColor; BlockColors#registerBlockColorHandler"),
    t!("StateHolder", "getValues", "Map<Property<?>, Comparable<?>> getValues()", "block_state", "Read modern named state properties; encode/decode legacy metadata through explicit property mappings.", "net/minecraft/world/level/block/state/StateHolder.html", "Block#getDamageValue; IBlockState#getProperties"),
    t!("CollisionGetter", "getBlockCollisions", "Iterable<VoxelShape> getBlockCollisions(Entity, AABB)", "collision", "Returns block collision shapes rather than legacy AxisAlignedBB lists; convert shapes only when the caller requires boxes.", "net/minecraft/world/level/CollisionGetter.html", "World#getCollidingBoundingBoxes; World#getCollisionBoxes; World#checkBlockCollision"),
    t!("EntityGetter", "getEntitiesOfClass", "<T extends Entity> List<T> getEntitiesOfClass(Class<T>, AABB, Predicate<? super T>)", "entity_query", "Query typed entities within bounds and apply a predicate; preserve source filtering and nearest-selection logic.", "net/minecraft/world/level/EntityGetter.html", "World#findNearestEntityWithinAABB"),
    t!("LevelAccessor", "getChunkSource", "ChunkSource getChunkSource()", "chunk", "Returns the chunk provider/source for the level; server and client implementations differ.", "net/minecraft/world/level/LevelAccessor.html", "World#getChunkProvider"),
    t!("LevelAccessor", "levelEvent", "void levelEvent(int, BlockPos, int)", "world_events", "Broadcast a world event by numeric event id, block position and data; entity-centered calls require recovering a position.", "net/minecraft/world/level/LevelAccessor.html", "World#playAuxSFX; World#playAuxSFXAtEntity"),
    t!("Level", "explode", "Explosion explode(Entity, double, double, double, float, boolean, Level.ExplosionInteraction)", "explosions", "Create an explosion with explicit interaction policy; preserve source entity, fire flag and block-destruction semantics.", "net/minecraft/world/level/Level.html", "WorldServer#newExplosion"),
    t!("Level", "broadcastEntityEvent", "void broadcastEntityEvent(Entity, byte)", "entity_events", "Broadcast the entity status byte to tracking clients; preserve source-side status ids.", "net/minecraft/world/level/Level.html", "WorldServer#setEntityState"),
    t!("ServerLevel", "getServer", "MinecraftServer getServer()", "server", "Resolve the owning server from the server level.", "net/minecraft/server/level/ServerLevel.html", "WorldServer#getMinecraftServer"),
    t!("ServerLevel", "getChunkSource", "ServerChunkCache getChunkSource()", "chunk", "Server-side chunk provider; preserve loaded-only versus load-on-demand behavior.", "net/minecraft/server/level/ServerLevel.html", "World#getChunkProvider; WorldServer#createChunkProvider; WorldServer#getChunkProvider"),
    t!("ServerLevel", "tick", "void tick(BooleanSupplier)", "server_tick", "Server-level tick entry requires the server's continuation predicate and must not be invoked as a generic world tick.", "net/minecraft/server/level/ServerLevel.html", "WorldServer#tick"),
    t!("ServerLevel", "save", "void save(ProgressListener, boolean, boolean)", "saving", "Save the level with explicit progress listener, flush and skip-save controls; preserve save ordering.", "net/minecraft/server/level/ServerLevel.html", "WorldServer#saveAllChunks; WorldServer#flush; WorldServer#saveLevel"),
    t!("Entity", "getBoundingBox", "AABB getBoundingBox()", "entity_geometry", "Returns the current entity AABB; replace mutable legacy boxes with the modern bounding-box value.", "net/minecraft/world/entity/Entity.html", "Entity#getBoundingBox; Entity#getEntityBoundingBox; EntityBoat#getBoundingBox; EntityBoat#getCollisionBoundingBox"),
    t!("Entity", "getEyeHeight", "float getEyeHeight()", "entity_geometry", "Returns eye height for the current pose; source calls with custom scale/pose may need an explicit pose mapping.", "net/minecraft/world/entity/Entity.html", "EntityPlayer#getEyeHeight; EntityHorse#getEyeHeight; AbstractHorse#getEyeHeight; EntityArmorStand#getEyeHeight"),
    t!("Entity", "getLookAngle", "Vec3 getLookAngle()", "entity_math", "Returns the look direction vector without requiring a partial-tick argument.", "net/minecraft/world/entity/Entity.html", "EntityLivingBase#getLookVec"),
    t!("Entity", "getSharedFlag", "boolean getSharedFlag(int)", "entity_data", "Reads a packed shared entity flag by bit index; preserve bit meanings across versions.", "net/minecraft/world/entity/Entity.html", "Entity#getFlag"),
    t!("Entity", "setSharedFlag", "void setSharedFlag(int, boolean)", "entity_data", "Writes a packed shared entity flag by bit index; preserve bit meanings and synchronization.", "net/minecraft/world/entity/Entity.html", "Entity#setFlag"),
    t!("Entity", "handleEntityEvent", "void handleEntityEvent(byte)", "entity_events", "Handle the synchronized entity status byte; preserve all source event ids and client effects.", "net/minecraft/world/entity/Entity.html", "Entity#handleHealthUpdate; Entity#handleStatusUpdate; AbstractHorse#handleStatusUpdate"),
    t!("Entity", "causeFallDamage", "boolean causeFallDamage(float, float, DamageSource)", "entity_physics", "Apply fall damage with damage source and multiplier; preserve old fall-distance thresholds and event effects.", "net/minecraft/world/entity/Entity.html", "Entity#fall; EntityPlayer#fall; EntityHorse#fall; AbstractHorse#fall"),
    t!("Entity", "checkFallDamage", "void checkFallDamage(double, boolean, BlockState, BlockPos)", "entity_physics", "Updates fall distance and fall-damage state from movement results; migrate the complete movement callback, not just the damage call.", "net/minecraft/world/entity/Entity.html", "Entity#updateFallState"),
    t!("Entity", "moveRelative", "void moveRelative(float, Vec3)", "entity_movement", "Apply relative input using modern movement scaling; preserve acceleration and rotation ordering.", "net/minecraft/world/entity/Entity.html", "Entity#moveFlying"),
    t!("Entity", "setSprinting", "void setSprinting(boolean)", "entity_movement", "Toggle sprint state while preserving the associated flags and movement speed updates.", "net/minecraft/world/entity/Entity.html", "Entity#setSprinting"),
    t!("Entity", "changeDimension", "Entity changeDimension(DimensionTransition)", "dimensions", "Modern dimension changes require a DimensionTransition; construct destination, position, rotation and portal semantics.", "net/minecraft/world/entity/Entity.html", "Entity#travelToDimension"),
    t!("Entity", "sendSystemMessage", "void sendSystemMessage(Component)", "chat", "Send a system Component to the command/chat source; preserve legacy formatting and recipient context.", "net/minecraft/world/entity/Entity.html", "EntityPlayer#addChatComponentMessage"),
    t!("Entity", "setDeltaMovement", "void setDeltaMovement(Vec3)", "entity_movement", "Set the entity's current velocity vector; use addDeltaMovement/push when legacy code applies an impulse instead of replacing motion.", "net/minecraft/world/entity/Entity.html", "EntityMinecart#setVelocity; EntityBoat#setVelocity"),
    t!("Entity", "push", "void push(Vec3)", "entity_movement", "Add a velocity impulse to the entity without replacing its entire current movement vector.", "net/minecraft/world/entity/Entity.html", "Block#velocityToAddToEntity; EntityMinecart#applyEntityCollision; EntityBoat#applyEntityCollision"),
    t!("Entity", "hurt", "boolean hurt(DamageSource, float)", "combat", "Apply damage using a DamageSource and amount; preserve attacker identity, armor and cancellation semantics.", "net/minecraft/world/entity/Entity.html", "EntityLivingBase#attackEntityFrom; EntityPlayer#attackEntityFrom; EntityHorse#attackEntityFrom; EntityWolf#attackEntityFrom; EntityZombie#attackEntityFrom; AbstractHorse#attackEntityFrom"),
    t!("LivingEntity", "travel", "void travel(Vec3)", "entity_movement", "Modern living-entity travel receives a Vec3 input; port strafe/forward/gravity logic and side-specific behavior.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#moveEntityWithHeading; EntityPlayer#travel; EntityHorse#moveEntityWithHeading; AbstractHorse#travel; EntityArmorStand#travel"),
    t!("Mob", "doHurtTarget", "boolean doHurtTarget(Entity)", "combat", "Attempt a mob melee attack against the target; preserve held-item attributes, enchantments and attack cooldowns.", "net/minecraft/world/entity/Mob.html", "EntityLivingBase#attackEntityAsMob; EntityWolf#attackEntityAsMob; EntityZombie#attackEntityAsMob"),
    t!("RegisterEvent", "register", "void register(ResourceKey<? extends Registry<T>>, ResourceLocation, T)", "registration", "Register the object under its registry key during the registration event; replace static GameRegistry registration calls.", "net/neoforged/neoforge/registries/RegisterEvent.html", "Block#registerBlocks"),
    t!("ILevelExtension", "getCapability", "<T, C extends @Nullable Object> T getCapability(BlockCapability<T, C>, BlockPos, C)", "capabilities", "Query a block capability at a position; translate old provider-side capability calls and side contexts to block capabilities.", "net/neoforged/neoforge/common/extensions/ILevelExtension.html", "TileEntity#getCapability"),
    t!("FriendlyByteBuf", "readBlockPos", "BlockPos readBlockPos()", "networking", "Read the packed block position while preserving packet field order.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#readBlockPos"),
    t!("FriendlyByteBuf", "writeBlockPos", "FriendlyByteBuf writeBlockPos(BlockPos)", "networking", "Write a packed block position while preserving packet field order.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#writeBlockPos"),
    t!("FriendlyByteBuf", "readNbt", "CompoundTag readNbt()", "networking", "Read bounded NBT from the packet buffer; preserve null handling and the source size limits.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#readNBTTagCompoundFromBuffer"),
    t!("FriendlyByteBuf", "writeNbt", "FriendlyByteBuf writeNbt(Tag)", "networking", "Write a tag to the packet buffer; preserve null handling and size constraints.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#writeNBTTagCompoundToBuffer"),
    t!("FriendlyByteBuf", "readUtf", "String readUtf(int)", "networking", "Read a UTF string with an explicit maximum length; preserve source string-length limits.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#readStringFromBuffer; PacketBuffer#readString"),
    t!("FriendlyByteBuf", "writeUtf", "FriendlyByteBuf writeUtf(String, int)", "networking", "Write a UTF string with an explicit maximum length; preserve source encoding and bounds.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#writeStringToBuffer; PacketBuffer#writeString"),
    t!("FriendlyByteBuf", "readVarInt", "int readVarInt()", "networking", "Read a variable-length integer and preserve the exact wire representation.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#readVarIntFromBuffer; PacketBuffer#readVarInt"),
    t!("FriendlyByteBuf", "writeVarInt", "FriendlyByteBuf writeVarInt(int)", "networking", "Write a variable-length integer and preserve the exact wire representation.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#writeVarIntToBuffer; PacketBuffer#writeVarInt"),
    t!("FriendlyByteBuf", "readVarLong", "long readVarLong()", "networking", "Read a variable-length long using the target buffer's VarLong encoding.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#readVarLong"),
    t!("FriendlyByteBuf", "writeVarLong", "FriendlyByteBuf writeVarLong(long)", "networking", "Write a variable-length long using the target buffer's VarLong encoding.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#writeVarLong"),
    t!("FriendlyByteBuf", "readUUID", "UUID readUUID()", "networking", "Read a UUID encoded as two longs; normalize naming while preserving byte order.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#readUuid; PacketBuffer#readUniqueId"),
    t!("FriendlyByteBuf", "writeUUID", "FriendlyByteBuf writeUUID(UUID)", "networking", "Write a UUID encoded as two longs; normalize naming while preserving byte order.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#writeUuid; PacketBuffer#writeUniqueId"),
    t!("FriendlyByteBuf", "readResourceLocation", "ResourceLocation readResourceLocation()", "networking", "Read a namespaced resource identifier; validate namespace/path behavior.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#readResourceLocation"),
    t!("FriendlyByteBuf", "writeResourceLocation", "FriendlyByteBuf writeResourceLocation(ResourceLocation)", "networking", "Write a namespaced resource identifier using its string representation.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#writeResourceLocation"),
    t!("FriendlyByteBuf", "readByteArray", "byte[] readByteArray()", "networking", "Read a length-prefixed byte array; preserve maximum-length validation.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#readByteArray"),
    t!("FriendlyByteBuf", "writeByteArray", "FriendlyByteBuf writeByteArray(byte[])", "networking", "Write a length-prefixed byte array; preserve maximum-length validation.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#writeByteArray"),
    t!("FriendlyByteBuf", "readVarIntArray", "int[] readVarIntArray()", "networking", "Read a length-prefixed array of VarInts; preserve source array-length validation.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#readVarIntArray"),
    t!("FriendlyByteBuf", "writeVarIntArray", "FriendlyByteBuf writeVarIntArray(int[])", "networking", "Write a length-prefixed array of VarInts; preserve source array-length validation.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#writeVarIntArray"),
    t!("FriendlyByteBuf", "readLongArray", "long[] readLongArray()", "networking", "Read a length-prefixed array of longs; preserve nullable destination and maximum-length behavior when used.", "net/minecraft/network/FriendlyByteBuf.html", ""),
    t!("FriendlyByteBuf", "writeLongArray", "FriendlyByteBuf writeLongArray(long[])", "networking", "Write a length-prefixed array of longs; preserve the source field order and array length.", "net/minecraft/network/FriendlyByteBuf.html", ""),
    t!("FriendlyByteBuf", "readEnum", "<T extends Enum<T>> T readEnum(Class<T>)", "networking", "Read an enum encoded by ordinal VarInt; preserve source enum declaration ordering or replace with a stable explicit id.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#readEnumValue"),
    t!("FriendlyByteBuf", "writeEnum", "FriendlyByteBuf writeEnum(Enum<?>)", "networking", "Write an enum encoded by ordinal VarInt; preserve source enum declaration ordering or replace with a stable explicit id.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#writeEnumValue"),
    t!("LevelAccessor", "getServer", "MinecraftServer getServer()", "server", "Return the owning MinecraftServer from a level accessor; client-side calls may return null.", "net/minecraft/world/level/LevelAccessor.html", "WorldServer#getMinecraftServer"),
    t!("BuiltInRegistries", "BLOCK", "DefaultedRegistry<Block> BLOCK", "registration", "The built-in block registry; use its Registry#getKey method to resolve a registered block's ResourceLocation.", "net/minecraft/core/registries/BuiltInRegistries.html", "Block#getRegistryName"),
    t!("Registry", "getKey", "ResourceLocation getKey(T)", "registration", "Resolve the registry key for a value; may return null for an unregistered value.", "net/minecraft/core/Registry.html", "Block#getRegistryName"),
    // Expanded contracts for world data, animals and minecart APIs.
    t!("LevelData", "getGameRules", "GameRules getGameRules()", "world_data", "Access the live GameRules set; preserve rule key identity and typed values.", "net/minecraft/world/level/storage/LevelData.html", "WorldInfo#getGameRulesInstance"),
    t!("LevelData", "getDifficulty", "Difficulty getDifficulty()", "world_data", "Read configured world difficulty, not the local DifficultyInstance at a position.", "net/minecraft/world/level/storage/LevelData.html", "WorldInfo#getDifficulty; MinecraftServer#getDifficulty"),
    t!("LevelData", "getDayTime", "long getDayTime()", "world_data", "Read dimension-local day time, distinct from total game time.", "net/minecraft/world/level/storage/LevelData.html", "WorldInfo#getWorldTime"),
    t!("LevelData", "getGameTime", "long getGameTime()", "world_data", "Read total game time independently from the daylight clock.", "net/minecraft/world/level/storage/LevelData.html", "WorldInfo#getWorldTotalTime"),
    t!("LevelData", "getSpawnPos", "BlockPos getSpawnPos()", "world_data", "Return the world's spawn position as a BlockPos; retain the separate spawn angle.", "net/minecraft/world/level/storage/LevelData.html", "WorldInfo#getSpawnX; WorldInfo#getSpawnY; WorldInfo#getSpawnZ"),
    t!("LevelData", "getSpawnAngle", "float getSpawnAngle()", "world_data", "Return the world spawn rotation angle.", "net/minecraft/world/level/storage/LevelData.html", "WorldInfo#getSpawnAngle"),
    t!("LevelData", "isDifficultyLocked", "boolean isDifficultyLocked()", "world_data", "Read the lock on difficulty changes rather than the difficulty value itself.", "net/minecraft/world/level/storage/LevelData.html", "WorldInfo#isDifficultyLocked"),
    t!("LevelData", "isHardcore", "boolean isHardcore()", "world_data", "Read the saved hardcore flag; do not infer it from the difficulty enum.", "net/minecraft/world/level/storage/LevelData.html", "WorldInfo#isHardcoreModeEnabled"),
    t!("LevelData", "isRaining", "boolean isRaining()", "world_weather", "Read persistent rain state, not interpolated client rain strength.", "net/minecraft/world/level/storage/LevelData.html", "WorldInfo#isRaining"),
    t!("LevelData", "isThundering", "boolean isThundering()", "world_weather", "Read persistent thunder state independently from rain.", "net/minecraft/world/level/storage/LevelData.html", "WorldInfo#isThundering"),
    t!("LevelData", "setRaining", "void setRaining(boolean)", "world_weather", "Set persistent rain state; weather timers and client synchronization may also require updates.", "net/minecraft/world/level/storage/LevelData.html", "WorldInfo#setRaining"),
    t!("ServerLevelData", "getGameType", "GameType getGameType()", "world_data", "Return the world's default game mode, not an individual player's current mode.", "net/minecraft/world/level/storage/ServerLevelData.html", "WorldInfo#getGameType; MinecraftServer#getGameType"),
    t!("ServerLevelData", "setGameType", "void setGameType(GameType)", "world_data", "Set the world's default game mode and preserve when it is applied to existing players.", "net/minecraft/world/level/storage/ServerLevelData.html", "WorldInfo#setGameType"),
    t!("ServerLevelData", "getLevelName", "String getLevelName()", "world_data", "Return the saved display name, not a filesystem folder or registry key.", "net/minecraft/world/level/storage/ServerLevelData.html", "WorldInfo#getWorldName; MinecraftServer#getWorldName"),
    t!("ServerLevelData", "getRainTime", "int getRainTime()", "world_weather", "Return remaining ticks until the next rain transition.", "net/minecraft/world/level/storage/ServerLevelData.html", "WorldInfo#getRainTime"),
    t!("ServerLevelData", "setRainTime", "void setRainTime(int)", "world_weather", "Set remaining rain-transition ticks; preserve countdown semantics.", "net/minecraft/world/level/storage/ServerLevelData.html", "WorldInfo#setRainTime"),
    t!("ServerLevelData", "getThunderTime", "int getThunderTime()", "world_weather", "Return remaining ticks until the next thunder transition.", "net/minecraft/world/level/storage/ServerLevelData.html", "WorldInfo#getThunderTime"),
    t!("ServerLevelData", "setThunderTime", "void setThunderTime(int)", "world_weather", "Set remaining thunder-transition ticks.", "net/minecraft/world/level/storage/ServerLevelData.html", "WorldInfo#setThunderTime"),
    t!("ServerLevelData", "getClearWeatherTime", "int getClearWeatherTime()", "world_weather", "Return the clear-weather timer independently from rain and thunder timers.", "net/minecraft/world/level/storage/ServerLevelData.html", "WorldInfo#getCleanWeatherTime"),
    t!("ServerLevelData", "setClearWeatherTime", "void setClearWeatherTime(int)", "world_weather", "Set remaining clear-weather ticks while preserving interaction with rain/thunder timers.", "net/minecraft/world/level/storage/ServerLevelData.html", "WorldInfo#setCleanWeatherTime"),
    t!("ServerLevelData", "isAllowCommands", "boolean isAllowCommands()", "world_data", "Return whether commands are enabled in the saved world settings.", "net/minecraft/world/level/storage/ServerLevelData.html", "WorldInfo#areCommandsAllowed"),
    t!("ServerLevelData", "isInitialized", "boolean isInitialized()", "world_data", "Read whether initial world preparation has completed.", "net/minecraft/world/level/storage/ServerLevelData.html", "WorldInfo#isInitialized"),
    t!("ServerLevelData", "setInitialized", "void setInitialized(boolean)", "world_data", "Set initialization state at the equivalent point in world startup/spawn preparation.", "net/minecraft/world/level/storage/ServerLevelData.html", "WorldInfo#setServerInitialized"),
    t!("ServerLevelData", "setDayTime", "void setDayTime(long)", "world_data", "Set dimension-local day time, not total game time.", "net/minecraft/world/level/storage/ServerLevelData.html", "WorldInfo#setWorldTime"),
    t!("ServerLevelData", "setGameTime", "void setGameTime(long)", "world_data", "Set total game time independently from the daylight clock.", "net/minecraft/world/level/storage/ServerLevelData.html", "WorldInfo#setWorldTotalTime"),
    t!("ServerLevelData", "setThundering", "void setThundering(boolean)", "world_weather", "Set persistent thunder state; preserve weather timer behavior.", "net/minecraft/world/level/storage/ServerLevelData.html", "WorldInfo#setThundering"),
    t!("ServerLevelData", "getWorldBorder", "WorldBorder.Settings getWorldBorder()", "world_border", "Return an immutable saved border-settings snapshot; mutate the live WorldBorder for changes.", "net/minecraft/world/level/storage/ServerLevelData.html", "WorldInfo#getBorderCenterX; WorldInfo#getBorderCenterZ; WorldInfo#getBorderDamagePerBlock; WorldInfo#getBorderLerpTarget; WorldInfo#getBorderLerpTime; WorldInfo#getBorderSafeZone; WorldInfo#getBorderSize; WorldInfo#getBorderWarningDistance; WorldInfo#getBorderWarningTime"),
    t!("WritableLevelData", "setSpawn", "void setSpawn(BlockPos, float)", "world_data", "Set spawn position and angle together; preserve the existing angle when changing a single coordinate.", "net/minecraft/world/level/storage/WritableLevelData.html", "WorldInfo#setSpawn; WorldInfo#setSpawnPosition; WorldInfo#setSpawnX; WorldInfo#setSpawnY; WorldInfo#setSpawnZ"),
    t!("WorldBorder.Settings", "getCenterX", "double getCenterX()", "world_border", "Read the saved border center X coordinate.", "net/minecraft/world/level/border/WorldBorder.Settings.html", "WorldInfo#getBorderCenterX"),
    t!("WorldBorder.Settings", "getCenterZ", "double getCenterZ()", "world_border", "Read the saved border center Z coordinate.", "net/minecraft/world/level/border/WorldBorder.Settings.html", "WorldInfo#getBorderCenterZ"),
    t!("WorldBorder.Settings", "getDamagePerBlock", "double getDamagePerBlock()", "world_border", "Read damage applied per block outside the border.", "net/minecraft/world/level/border/WorldBorder.Settings.html", "WorldInfo#getBorderDamagePerBlock"),
    t!("WorldBorder.Settings", "getSize", "double getSize()", "world_border", "Read current border diameter rather than a pending interpolation target.", "net/minecraft/world/level/border/WorldBorder.Settings.html", "WorldInfo#getBorderSize"),
    t!("WorldBorder.Settings", "getSizeLerpTarget", "double getSizeLerpTarget()", "world_border", "Read target diameter during border interpolation.", "net/minecraft/world/level/border/WorldBorder.Settings.html", "WorldInfo#getBorderLerpTarget"),
    t!("WorldBorder.Settings", "getSizeLerpTime", "long getSizeLerpTime()", "world_border", "Read the interpolation timing represented by saved border settings.", "net/minecraft/world/level/border/WorldBorder.Settings.html", "WorldInfo#getBorderLerpTime"),
    t!("WorldBorder.Settings", "getSafeZone", "double getSafeZone()", "world_border", "Read the safe-zone distance before border damage applies.", "net/minecraft/world/level/border/WorldBorder.Settings.html", "WorldInfo#getBorderSafeZone"),
    t!("WorldBorder.Settings", "getWarningBlocks", "int getWarningBlocks()", "world_border", "Read the warning distance in blocks.", "net/minecraft/world/level/border/WorldBorder.Settings.html", "WorldInfo#getBorderWarningDistance"),
    t!("WorldBorder.Settings", "getWarningTime", "int getWarningTime()", "world_border", "Read border warning lead time in seconds.", "net/minecraft/world/level/border/WorldBorder.Settings.html", "WorldInfo#getBorderWarningTime"),
    t!("WorldBorder", "setDamagePerBlock", "void setDamagePerBlock(double)", "world_border", "Set damage per block outside the live border.", "net/minecraft/world/level/border/WorldBorder.html", "WorldInfo#setBorderDamagePerBlock"),
    t!("WorldBorder", "setDamageSafeZone", "void setDamageSafeZone(double)", "world_border", "Set the safe-zone distance before border damage applies.", "net/minecraft/world/level/border/WorldBorder.html", "WorldInfo#setBorderSafeZone"),
    t!("WorldBorder", "setSize", "void setSize(double)", "world_border", "Set the live border diameter immediately; use lerpSizeBetween for timed resizing.", "net/minecraft/world/level/border/WorldBorder.html", "WorldInfo#setBorderSize"),
    t!("WorldBorder", "lerpSizeBetween", "void lerpSizeBetween(double, double, long)", "world_border", "Interpolate border diameter from current size to target over milliseconds.", "net/minecraft/world/level/border/WorldBorder.html", "WorldInfo#setBorderLerpTarget; WorldInfo#setBorderLerpTime"),
    t!("WorldBorder", "setWarningBlocks", "void setWarningBlocks(int)", "world_border", "Set border warning distance in blocks.", "net/minecraft/world/level/border/WorldBorder.html", "WorldInfo#setBorderWarningDistance"),
    t!("WorldBorder", "setWarningTime", "void setWarningTime(int)", "world_border", "Set border warning lead time in seconds.", "net/minecraft/world/level/border/WorldBorder.html", "WorldInfo#setBorderWarningTime"),
    t!("Level", "getWorldBorder", "WorldBorder getWorldBorder()", "world_border", "Return the mutable live world-border object; saved snapshots use ServerLevelData#getWorldBorder.", "net/minecraft/world/level/Level.html", "World#isInsideBorder; WorldInfo#setBorderDamagePerBlock; WorldInfo#setBorderLerpTarget; WorldInfo#setBorderLerpTime; WorldInfo#setBorderSafeZone; WorldInfo#setBorderSize; WorldInfo#setBorderWarningDistance; WorldInfo#setBorderWarningTime"),
    t!("Level", "getSunAngle", "float getSunAngle(float)", "world_time", "Return celestial angle in radians for the specified partial tick.", "net/minecraft/world/level/Level.html", "World#getCelestialAngleRadians"),
    t!("Level", "blockEvent", "void blockEvent(BlockPos, Block, int, int)", "block_events", "Schedule a block event with block identity, position, event id and event data; use server level execution.", "net/minecraft/world/level/Level.html", "World#addBlockEvent; WorldServer#addBlockEvent"),
    t!("Level", "getEntities", "<T extends Entity> List<? extends T> getEntities(EntityTypeTest<Entity,T>, Predicate<? super T>)", "entity_query", "Query typed entities through a test and predicate; retain class filtering, exclusions and count semantics.", "net/minecraft/world/level/Level.html", "World#countEntities"),
    t!("ServerLevel", "getAllEntities", "Iterable<Entity> getAllEntities()", "entity_query", "Iterate entities currently managed by the server level; preserve loaded-entity versus all-known-entity distinctions.", "net/minecraft/server/level/ServerLevel.html", "World#getDebugLoadedEntities"),
    t!("ServerLevel", "getSeed", "long getSeed()", "world_data", "Read the seed for this specific server level.", "net/minecraft/server/level/ServerLevel.html", "WorldInfo#getSeed"),
    t!("ServerLevel", "findNearestMapStructure", "BlockPos findNearestMapStructure(TagKey<Structure>, BlockPos, int, boolean)", "worldgen", "Find the nearest structure matching a registry tag; translate source names to structure tags and preserve radius/skip-existing policy.", "net/minecraft/server/level/ServerLevel.html", "World#findClosestStructure; World#findNearestStructure"),
    t!("ServerLevel", "setWeatherParameters", "void setWeatherParameters(int, int, boolean, boolean)", "world_weather", "Set weather timers and rain/thunder flags together; not a direct replacement for a client interpolation float.", "net/minecraft/server/level/ServerLevel.html", "World#setRainStrength; WorldServer#updateWeather"),
    t!("ServerLevel", "blockEvent", "void blockEvent(BlockPos, Block, int, int)", "block_events", "Schedule a block event on the server level and preserve event id/data semantics.", "net/minecraft/server/level/ServerLevel.html", "World#addBlockEvent; WorldServer#addBlockEvent"),
    t!("ServerLevel", "getEntities", "<T extends Entity> List<? extends T> getEntities(EntityTypeTest<Entity,T>, Predicate<? super T>)", "entity_query", "Enumerate matching entities from the server level; preserve source predicates.", "net/minecraft/server/level/ServerLevel.html", "World#countEntities"),
    t!("LevelAccessor", "getBlockTicks", "LevelTickAccess<Block> getBlockTicks()", "block_updates", "Access the level's block scheduled-tick queue without manually executing it twice.", "net/minecraft/world/level/LevelAccessor.html", "WorldServer#tickUpdates"),
    t!("LevelTicks", "tick", "void tick(long, int, BiConsumer<BlockPos,T>)", "block_updates", "Execute due scheduled ticks with a maximum count and callback; preserve scheduling order and failure handling.", "net/minecraft/world/ticks/LevelTicks.html", "WorldServer#tickUpdates"),
    t!("Animal", "canMate", "boolean canMate(Animal)", "breeding", "Check current breeding eligibility and compatibility with the other animal.", "net/minecraft/world/entity/animal/Animal.html", "EntityHorse#canMateWith; EntityWolf#canMateWith; AbstractHorse#canMate; AbstractHorse#canMateWith; EntityAnimal#canMateWith"),
    t!("Animal", "isFood", "boolean isFood(ItemStack)", "breeding", "Check whether a stack is valid breeding food for this animal.", "net/minecraft/world/entity/animal/Animal.html", "EntityWolf#isBreedingItem; EntityHorse#isBreedingItem; AbstractHorse#isBreedingItem; EntityAnimal#isBreedingItem"),
    t!("Animal", "mobInteract", "InteractionResult mobInteract(Player, InteractionHand)", "animal_interaction", "Translate legacy interaction context to a typed result; preserve hand, side and PASS/SUCCESS/FAIL precedence.", "net/minecraft/world/entity/animal/Animal.html", "EntityWolf#processInteract; EntityAnimal#processInteract"),
    t!("AgeableMob", "getBreedOffspring", "AgeableMob getBreedOffspring(ServerLevel, AgeableMob)", "breeding", "Create offspring using server-level registry context and the other parent; preserve inherited variants and ownership.", "net/minecraft/world/entity/AgeableMob.html", "EntityHorse#createChild; EntityWolf#createChild; AbstractHorse#createChild; EntityAgeable#createChild"),
    t!("AgeableMob", "isBaby", "boolean isBaby()", "breeding", "Read age-based baby state.", "net/minecraft/world/entity/AgeableMob.html", "EntityZombie#isChild; EntityAgeable#isChild"),
    t!("Player", "getFoodData", "FoodData getFoodData()", "player_survival", "Convert FoodStats to FoodData; keep hunger, saturation, exhaustion and timer semantics distinct from health.", "net/minecraft/world/entity/player/Player.html", "EntityPlayer#getFoodStats"),
    t!("Player", "canEat", "boolean canEat(boolean)", "player_survival", "Preserve ignoreHunger/canAlwaysEat exactly; do not replace this predicate with a raw food-level threshold.", "net/minecraft/world/entity/player/Player.html", "EntityPlayer#canEat"),
    t!("Player", "causeFoodExhaustion", "void causeFoodExhaustion(float)", "player_survival", "Route legacy exhaustion through modern player food data, preserving amount and server-authoritative updates.", "net/minecraft/world/entity/player/Player.html", "EntityPlayer#addExhaustion"),
    t!("Player", "getCooldowns", "ItemCooldowns getCooldowns()", "player_items", "Convert CooldownTracker to ItemCooldowns; preserve per-item cooldown queries and add/remove timing.", "net/minecraft/world/entity/player/Player.html", "EntityPlayer#getCooldownTracker"),
    t!("Player", "getAttackStrengthScale", "float getAttackStrengthScale(float)", "player_combat", "Preserve adjusted tick interpolation and 0..1 cooled-attack strength; distinct from held-item attack damage.", "net/minecraft/world/entity/player/Player.html", "EntityPlayer#getCooledAttackStrength"),
    t!("Player", "getCurrentItemAttackStrengthDelay", "float getCurrentItemAttackStrengthDelay()", "player_combat", "Preserve attack cooldown delay in ticks; old getCooldownPeriod is a derived attack interval, not item cooldown duration.", "net/minecraft/world/entity/player/Player.html", "EntityPlayer#getCooldownPeriod"),
    t!("Player", "resetAttackStrengthTicker", "void resetAttackStrengthTicker()", "player_combat", "Reset melee attack-strength timer; do not clear item-use cooldowns from ItemCooldowns.", "net/minecraft/world/entity/player/Player.html", "EntityPlayer#resetCooldown"),
    t!("Player", "canHarmPlayer", "boolean canHarmPlayer(Player)", "player_combat", "Adapt player-vs-player attack eligibility and retain team, scoreboard and game-rule restrictions.", "net/minecraft/world/entity/player/Player.html", "EntityPlayer#canAttackPlayer"),
    t!("Player", "mayUseItemAt", "boolean mayUseItemAt(BlockPos, Direction, ItemStack)", "player_permissions", "Translate pos/facing/build permission; preserve legacy facing convention and item context when computing target block.", "net/minecraft/world/entity/player/Player.html", "EntityPlayer#canPlayerEdit"),
    t!("Player", "canUseGameMasterBlocks", "boolean canUseGameMasterBlocks()", "player_permissions", "Translate command-block permission checks; do not assume creative mode grants command-block access.", "net/minecraft/world/entity/player/Player.html", "EntityPlayer#canUseCommandBlock"),
    t!("Player", "getEnderChestInventory", "PlayerEnderChestContainer getEnderChestInventory()", "player_inventory", "Convert InventoryEnderChest to the modern container; preserve separate storage and open-container lifecycle.", "net/minecraft/world/entity/player/Player.html", "EntityPlayer#getInventoryEnderChest"),
    t!("Player", "getGameProfile", "GameProfile getGameProfile()", "player_identity", "Keep authenticated profile UUID/properties; do not rebuild it from mutable display name.", "net/minecraft/world/entity/player/Player.html", "EntityPlayer#getGameProfile"),
    t!("Player", "getEnchantmentSeed", "int getEnchantmentSeed()", "player_enchanting", "Read current enchantment seed; do not confuse with XP random seed or world seed.", "net/minecraft/world/entity/player/Player.html", "EntityPlayer#getXPSeed"),
    t!("Player", "giveExperiencePoints", "void giveExperiencePoints(int)", "player_experience", "Add raw XP points with modern level/progress recalculation; preserve negative XP only when source intended it.", "net/minecraft/world/entity/player/Player.html", "EntityPlayer#addExperience"),
    t!("Player", "giveExperienceLevels", "void giveExperienceLevels(int)", "player_experience", "Add/remove experience levels rather than raw points; preserve level-based semantics.", "net/minecraft/world/entity/player/Player.html", "EntityPlayer#addExperienceLevel"),
    t!("Player", "getXpNeededForNextLevel", "int getXpNeededForNextLevel()", "player_experience", "Return XP points needed for next level; preserve nonlinear thresholds, not a constant XP-per-level assumption.", "net/minecraft/world/entity/player/Player.html", "EntityPlayer#xpBarCap"),
    t!("Player", "getLuck", "float getLuck()", "player_attributes", "Read effective luck including the LUCK attribute and modifiers, including negative luck.", "net/minecraft/world/entity/player/Player.html", "EntityPlayer#getLuck"),
    t!("Player", "awardStat", "void awardStat(Stat<?>)", "player_statistics", "Convert StatBase identities to registered Stat keys and preserve server-side statistic awarding.", "net/minecraft/world/entity/player/Player.html", "EntityPlayer#addStat"),
    t!("Player", "awardStat", "void awardStat(Stat<?>, int)", "player_statistics", "Preserve the legacy increment amount and translate StatBase to the registered typed statistic.", "net/minecraft/world/entity/player/Player.html", "EntityPlayer#addStat"),
    t!("Player", "getArmorSlots", "Iterable<ItemStack> getArmorSlots()", "player_inventory", "Expose armor slots only; do not include held hands or full inventory when adapting getArmorInventoryList.", "net/minecraft/world/entity/player/Player.html", "EntityPlayer#getArmorInventoryList"),
    t!("Player", "isCreative", "boolean isCreative()", "player_game_mode", "Preserve creative state as determined by active game mode, not merely allowFlying.", "net/minecraft/world/entity/player/Player.html", "EntityPlayer#isCreative"),
    t!("Player", "isSpectator", "boolean isSpectator()", "player_game_mode", "Preserve spectator mode as a game-mode check; do not approximate with invisibility or no-clip.", "net/minecraft/world/entity/player/Player.html", "EntityPlayer#isSpectator"),
    t!("Player", "mayBuild", "boolean mayBuild()", "player_permissions", "Translate allowEdit/build permission separately from creative mode; mayBuild does not replace position/stack-aware mayUseItemAt.", "net/minecraft/world/entity/player/Player.html", "EntityPlayer#isAllowEdit"),
    t!("Player", "startSleepInBed", "Either<BedSleepingProblem, Unit> startSleepInBed(BlockPos)", "player_sleep", "Translate SleepResult to typed Either; preserve obstruction/daytime failures instead of reducing to boolean.", "net/minecraft/world/entity/player/Player.html", "EntityPlayer#trySleep"),
    t!("Player", "stopSleepInBed", "void stopSleepInBed(boolean, boolean)", "player_sleep", "Translate immediate wake and sleeping-player update flags; legacy setSpawn behavior migrates separately to ServerPlayer respawn config.", "net/minecraft/world/entity/player/Player.html", "EntityPlayer#wakeUpPlayer"),
    t!("ServerPlayer", "getRespawnPosition", "BlockPos getRespawnPosition()", "player_respawn", "Read nullable respawn position; modern respawn can be bed or anchor and is dimension-specific.", "net/minecraft/server/level/ServerPlayer.html", "EntityPlayer#getBedLocation"),
    t!("ServerPlayer", "getRespawnAngle", "float getRespawnAngle()", "player_respawn", "Read respawn facing separately from block position; preserve yaw degrees and fallback angle.", "net/minecraft/server/level/ServerPlayer.html", "EntityPlayer#getBedOrientationInDegrees"),
    t!("ServerPlayer", "getRespawnDimension", "ResourceKey<Level> getRespawnDimension()", "player_respawn", "Translate numeric dimension IDs to ResourceKey<Level>; avoid assuming integer IDs are stable identifiers.", "net/minecraft/server/level/ServerPlayer.html", "EntityPlayer#getSpawnDimension"),
    t!("ServerPlayer", "isRespawnForced", "boolean isRespawnForced()", "player_respawn", "Read whether respawn bypasses normal bed/anchor validity; distinct from whether position exists.", "net/minecraft/server/level/ServerPlayer.html", "EntityPlayer#isSpawnForced"),
    t!("ServerPlayer", "setRespawnPosition", "void setRespawnPosition(ResourceKey<Level>, BlockPos, float, boolean, boolean)", "player_respawn", "Adapt legacy position/forced/dimension data; preserve dimension key, yaw, forced flag and notification behavior.", "net/minecraft/server/level/ServerPlayer.html", "EntityPlayer#setSpawnPoint; EntityPlayer#setSpawnChunk"),
    t!("ServerPlayer", "setGameMode", "boolean setGameMode(GameType)", "player_game_mode", "Translate GameType and preserve success result plus NeoForge game-mode change hooks.", "net/minecraft/server/level/ServerPlayer.html", "EntityPlayerMP#setGameType"),
    t!("ServerPlayer", "sendSystemMessage", "void sendSystemMessage(Component)", "player_messaging", "Convert ITextComponent to Component; action-bar messages need the separate overlay path because the legacy boolean flag is not represented here.", "net/minecraft/server/level/ServerPlayer.html", "EntityPlayerMP#sendMessage"),
    t!("ServerPlayer", "getAdvancements", "PlayerAdvancements getAdvancements()", "player_progression", "Move direct advancement-manager access to server player only; preserve server authority and trigger-based unlock behavior.", "net/minecraft/server/level/ServerPlayer.html", "EntityPlayerMP#getAdvancements"),
    t!("ServerPlayer", "getRecipeBook", "ServerRecipeBook getRecipeBook()", "player_progression", "Translate RecipeBookServer to modern server recipe book and preserve synchronization during recipe unlock/reset.", "net/minecraft/server/level/ServerPlayer.html", "EntityPlayerMP#getRecipeBook"),
    t!("Player", "attack", "void attack(Entity)", "player_combat", "Translate current-item attack execution; preserve cooldown strength, enchantment effects, critical/sweep behavior and server authority.", "net/minecraft/world/entity/player/Player.html", "EntityPlayer#attackTargetEntityWithCurrentItem"),
    t!("Player", "getDigSpeed", "float getDigSpeed(BlockState, BlockPos)", "player_mining", "Translate block mining speed with the position context; preserve tool enchantments, effects and location-sensitive block behavior.", "net/minecraft/world/entity/player/Player.html", "EntityPlayer#getDigSpeed"),
    t!("Player", "hasCorrectToolForDrops", "boolean hasCorrectToolForDrops(BlockState)", "player_mining", "Legacy canHarvestBlock has no level/position parameters, so this deprecated compatibility overload is the closest direct match; use the three-argument overload when the source has context.", "net/minecraft/world/entity/player/Player.html", "EntityPlayer#canHarvestBlock"),
    t!("Player", "getDisplayName", "Component getDisplayName()", "player_identity", "Convert ITextComponent to Component while preserving formatting and display-name hooks; do not replace with the profile name.", "net/minecraft/world/entity/player/Player.html", "EntityPlayer#getDisplayName"),
    t!("Player", "onEnchantmentPerformed", "void onEnchantmentPerformed(ItemStack, int)", "player_enchanting", "Preserve enchantment cost side effects, XP accounting and enchantment-seed advancement; do not just subtract levels manually.", "net/minecraft/world/entity/player/Player.html", "EntityPlayer#onEnchant"),
    t!("ServerPlayer", "displayClientMessage", "void displayClientMessage(Component, boolean)", "player_messaging", "Directly preserves the legacy actionBar boolean; use this instead of sendSystemMessage when porting sendStatusMessage.", "net/minecraft/server/level/ServerPlayer.html", "EntityPlayer#sendStatusMessage"),
    t!("ServerPlayer", "onUpdateAbilities", "void onUpdateAbilities()", "player_permissions", "Synchronize changed abilities to the client; replace server-side sendPlayerAbilities calls after mutating the abilities object.", "net/minecraft/server/level/ServerPlayer.html", "EntityPlayerMP#sendPlayerAbilities"),
    t!("ServerPlayer", "getLastActionTime", "long getLastActionTime()", "player_session", "Read the last server-observed player action timestamp; keep time units and idle-time comparisons consistent with the server tick clock.", "net/minecraft/server/level/ServerPlayer.html", "EntityPlayerMP#getLastActiveTime"),
    t!("ServerPlayer", "serverLevel", "ServerLevel serverLevel()", "player_world", "Replace WorldServer access with the player's authoritative ServerLevel; this method is server-only and should not be called from common client code.", "net/minecraft/server/level/ServerPlayer.html", "EntityPlayerMP#getServerWorld"),
    t!("AgeableMob", "setBaby", "void setBaby(boolean)", "breeding", "Set baby state and preserve size/attribute recalculation.", "net/minecraft/world/entity/AgeableMob.html", "EntityZombie#setChild"),
    t!("AgeableMob", "getAge", "int getAge()", "breeding", "Read age in ticks; preserve negative baby ages and positive cooldown/growth semantics.", "net/minecraft/world/entity/AgeableMob.html", "EntityAgeable#getGrowingAge"),
    t!("AgeableMob", "setAge", "void setAge(int)", "breeding", "Set age in ticks; preserve negative child ages, positive forced-growth cooldowns and synchronized size recalculation.", "net/minecraft/world/entity/AgeableMob.html", "EntityAgeable#setGrowingAge"),
    t!("AgeableMob", "ageUp", "void ageUp(int, boolean)", "breeding", "Legacy ageUp accepts growth seconds and converts to ticks; multiply the legacy duration by 20 before calling this target and preserve updateForcedAge/particle behavior.", "net/minecraft/world/entity/AgeableMob.html", "EntityAgeable#ageUp"),
    t!("AgeableMob", "ageUp", "void ageUp(int)", "breeding", "Apply legacy addGrowth tick amounts without converting to seconds; preserve adult-boundary and forced-age bookkeeping.", "net/minecraft/world/entity/AgeableMob.html", "EntityAgeable#addGrowth"),
    t!("AgeableMob", "ageBoundaryReached", "void ageBoundaryReached()", "breeding", "Move the legacy adult-transition callback here; it runs when age crosses the baby/adult boundary, not on every age tick.", "net/minecraft/world/entity/AgeableMob.html", "EntityAgeable#onGrowingAdult"),
    t!("AgeableMob", "getDefaultDimensions", "EntityDimensions getDefaultDimensions(Pose)", "entity_geometry", "Replace setScaleForAge size mutation with age-aware dimension selection; preserve both baby and adult dimensions for each pose.", "net/minecraft/world/entity/AgeableMob.html", "EntityAgeable#setScaleForAge"),
    t!("Horse", "getVariant", "Horse.Variant getVariant()", "entity_variant", "Return modern horse coat/markings variant; unpack the legacy packed integer into the registry-backed variant representation.", "net/minecraft/world/entity/animal/horse/Horse.html", "EntityHorse#getHorseVariant"),
    t!("Horse", "setVariant", "void setVariant(Horse.Variant)", "entity_variant", "Set the modern horse variant; preserve coat and marking combinations when converting the legacy packed value.", "net/minecraft/world/entity/animal/horse/Horse.html", "EntityHorse#setHorseVariant"),
    t!("AbstractHorse", "containerChanged", "void containerChanged(Container)", "inventory", "Notify the horse that its inventory container changed; preserve saddle, armor and chest synchronization.", "net/minecraft/world/entity/animal/horse/AbstractHorse.html", "EntityHorse#onInventoryChanged"),
    t!("TamableAnimal", "setTame", "void setTame(boolean, boolean)", "taming", "Set tame state and explicitly decide whether modern attribute/side effects run.", "net/minecraft/world/entity/TamableAnimal.html", "EntityWolf#setTamed"),
    t!("Wolf", "getCollarColor", "DyeColor getCollarColor()", "entity_variant", "Read collar dye color and preserve legacy EnumDyeColor ordinal/name conversion.", "net/minecraft/world/entity/animal/Wolf.html", "EntityWolf#getCollarColor"),
    t!("Wolf", "isInterested", "boolean isInterested()", "entity_animation", "Read the synchronized interested/begging animation state.", "net/minecraft/world/entity/animal/Wolf.html", "EntityWolf#isBegging"),
    t!("Wolf", "setIsInterested", "void setIsInterested(boolean)", "entity_animation", "Set the synchronized interested/begging animation state.", "net/minecraft/world/entity/animal/Wolf.html", "EntityWolf#setBegging"),
    t!("Wolf", "getRemainingPersistentAngerTime", "int getRemainingPersistentAngerTime()", "entity_ai", "Read remaining persistent-anger timer; adapt legacy boolean anger state carefully.", "net/minecraft/world/entity/animal/Wolf.html", "EntityWolf#isAngry"),
    t!("Wolf", "setRemainingPersistentAngerTime", "void setRemainingPersistentAngerTime(int)", "entity_ai", "Set remaining persistent anger ticks; true maps to a positive timer and false clears it.", "net/minecraft/world/entity/animal/Wolf.html", "EntityWolf#setAngry"),
    t!("Zombie", "canBreakDoors", "boolean canBreakDoors()", "entity_ai", "Read whether zombie door-breaking AI is enabled.", "net/minecraft/world/entity/monster/Zombie.html", "EntityZombie#isBreakDoorsTaskSet"),
    t!("Zombie", "setCanBreakDoors", "void setCanBreakDoors(boolean)", "entity_ai", "Enable or remove the zombie door-breaking goal without duplicating target selector registrations.", "net/minecraft/world/entity/monster/Zombie.html", "EntityZombie#setBreakDoorsAItask"),
    t!("LivingEntity", "getDeathSound", "SoundEvent getDeathSound()", "audio", "Return the death SoundEvent; preserve subtype-specific sound selection and protected override visibility.", "net/minecraft/world/entity/LivingEntity.html", "EntityHorse#getDeathSound; EntityWolf#getDeathSound; EntityZombie#getDeathSound; AbstractHorse#getDeathSound"),
    t!("LivingEntity", "getHurtSound", "SoundEvent getHurtSound(DamageSource)", "audio", "Return the damage-sensitive hurt SoundEvent; preserve source-specific sound selection.", "net/minecraft/world/entity/LivingEntity.html", "EntityHorse#getHurtSound; EntityWolf#getHurtSound; EntityZombie#getHurtSound; AbstractHorse#getHurtSound"),
    t!("LivingEntity", "getExperienceReward", "int getExperienceReward(ServerLevel, Entity)", "combat", "Compute experience reward with server-level and killer context; adapt the legacy player parameter when present and preserve recently-hit/custom reward conditions.", "net/minecraft/world/entity/LivingEntity.html", "EntityZombie#getExperiencePoints; EntityLivingBase#getExperiencePoints"),
    t!("LivingEntity", "animateHurt", "void animateHurt(float)", "vehicle_animation", "Start hurt animation using the damage yaw; convert source direction into modern yaw degrees.", "net/minecraft/world/entity/LivingEntity.html", "EntityMinecart#performHurtAnimation"),
    t!("Mob", "killedEntity", "void killedEntity(ServerLevel, LivingEntity)", "combat", "Handle the server-side callback when this mob kills a living entity; preserve zombie conversion/reinforcement side effects.", "net/minecraft/world/entity/Mob.html", "EntityZombie#onKillEntity"),
    t!("VehicleEntity", "getDamage", "float getDamage()", "vehicle", "Read synchronized vehicle damage as a float.", "net/minecraft/world/entity/vehicle/VehicleEntity.html", "EntityMinecart#getDamage; EntityBoat#getDamageTaken"),
    t!("VehicleEntity", "setDamage", "void setDamage(float)", "vehicle", "Set synchronized damage while preserving decay/destruction thresholds.", "net/minecraft/world/entity/vehicle/VehicleEntity.html", "EntityMinecart#setDamage; EntityBoat#setDamageTaken"),
    t!("VehicleEntity", "getHurtDir", "int getHurtDir()", "vehicle", "Read the sign of the vehicle hurt-animation direction.", "net/minecraft/world/entity/vehicle/VehicleEntity.html", "EntityMinecart#getRollingDirection; EntityBoat#getForwardDirection"),
    t!("VehicleEntity", "setHurtDir", "void setHurtDir(int)", "vehicle", "Set the sign of the vehicle hurt-animation direction.", "net/minecraft/world/entity/vehicle/VehicleEntity.html", "EntityMinecart#setRollingDirection; EntityBoat#setForwardDirection"),
    t!("VehicleEntity", "getHurtTime", "int getHurtTime()", "vehicle", "Read the remaining vehicle hurt-animation countdown.", "net/minecraft/world/entity/vehicle/VehicleEntity.html", "EntityMinecart#getRollingAmplitude; EntityBoat#getTimeSinceHit"),
    t!("VehicleEntity", "setHurtTime", "void setHurtTime(int)", "vehicle", "Set the remaining vehicle hurt-animation countdown.", "net/minecraft/world/entity/vehicle/VehicleEntity.html", "EntityMinecart#setRollingAmplitude; EntityBoat#setTimeSinceHit"),
    t!("VehicleEntity", "hurt", "boolean hurt(DamageSource, float)", "vehicle", "Apply vehicle damage with source attribution and cart-specific destruction behavior.", "net/minecraft/world/entity/vehicle/VehicleEntity.html", "EntityMinecart#attackEntityFrom; EntityBoat#attackEntityFrom"),
    t!("VehicleEntity", "destroy", "void destroy(Item)", "vehicle", "Destroy the vehicle while dropping the supplied item; select the correct cart item and preserve server-side removal.", "net/minecraft/world/entity/vehicle/VehicleEntity.html", "EntityMinecart#killMinecart"),
    t!("AbstractMinecart", "applyNaturalSlowdown", "void applyNaturalSlowdown()", "vehicle_movement", "Apply vanilla minecart drag/slope slowdown; custom drag logic remains a separate adapter.", "net/minecraft/world/entity/vehicle/AbstractMinecart.html", "EntityMinecart#applyDrag"),
    t!("AbstractMinecart", "canUseRail", "boolean canUseRail()", "vehicle_movement", "Read whether this cart can currently follow rails.", "net/minecraft/world/entity/vehicle/AbstractMinecart.html", "EntityMinecart#canUseRail"),
    t!("AbstractMinecart", "activateMinecart", "void activateMinecart(int, int, int, boolean)", "vehicle_movement", "Handle activator-rail behavior using block coordinates and powered state.", "net/minecraft/world/entity/vehicle/AbstractMinecart.html", "EntityMinecart#onActivatorRailPass"),
    t!("AbstractMinecart", "getDefaultDisplayOffset", "int getDefaultDisplayOffset()", "vehicle_rendering", "Read default block display offset for this cart type.", "net/minecraft/world/entity/vehicle/AbstractMinecart.html", "EntityMinecart#getDefaultDisplayTileOffset"),
    t!("AbstractMinecart", "getDisplayOffset", "int getDisplayOffset()", "vehicle_rendering", "Read explicit display-block vertical offset.", "net/minecraft/world/entity/vehicle/AbstractMinecart.html", "EntityMinecart#getDisplayTileOffset"),
    t!("AbstractMinecart", "setDisplayOffset", "void setDisplayOffset(int)", "vehicle_rendering", "Set explicit display-block vertical offset.", "net/minecraft/world/entity/vehicle/AbstractMinecart.html", "EntityMinecart#setDisplayTileOffset"),
    t!("AbstractMinecart", "getDisplayBlockState", "BlockState getDisplayBlockState()", "vehicle_rendering", "Read the full block state rendered inside the cart.", "net/minecraft/world/entity/vehicle/AbstractMinecart.html", "EntityMinecart#getDisplayTile"),
    t!("AbstractMinecart", "setDisplayBlockState", "void setDisplayBlockState(BlockState)", "vehicle_rendering", "Set the full display BlockState; preserve registry and state property identity.", "net/minecraft/world/entity/vehicle/AbstractMinecart.html", "EntityMinecart#setDisplayTile"),
    t!("AbstractMinecart", "getDragAir", "double getDragAir()", "vehicle_movement", "Read configurable minecart air drag.", "net/minecraft/world/entity/vehicle/AbstractMinecart.html", "EntityMinecart#getDragAir"),
    t!("AbstractMinecart", "setDragAir", "void setDragAir(double)", "vehicle_movement", "Set configurable minecart air drag.", "net/minecraft/world/entity/vehicle/AbstractMinecart.html", "EntityMinecart#setDragAir"),
    t!("AbstractMinecart", "getMaxSpeed", "double getMaxSpeed()", "vehicle_movement", "Read the cart maximum speed; preserve target blocks-per-tick units.", "net/minecraft/world/entity/vehicle/AbstractMinecart.html", "EntityMinecart#getMaxSpeed"),
    t!("AbstractMinecart", "getMaxSpeedAirLateral", "double getMaxSpeedAirLateral()", "vehicle_movement", "Read maximum lateral air speed.", "net/minecraft/world/entity/vehicle/AbstractMinecart.html", "EntityMinecart#getMaxSpeedAirLateral"),
    t!("AbstractMinecart", "setMaxSpeedAirLateral", "void setMaxSpeedAirLateral(double)", "vehicle_movement", "Set maximum lateral air speed without changing rail speed caps.", "net/minecraft/world/entity/vehicle/AbstractMinecart.html", "EntityMinecart#setMaxSpeedAirLateral"),
    t!("AbstractMinecart", "getMaxSpeedAirVertical", "double getMaxSpeedAirVertical()", "vehicle_movement", "Read maximum vertical air speed.", "net/minecraft/world/entity/vehicle/AbstractMinecart.html", "EntityMinecart#getMaxSpeedAirVertical"),
    t!("AbstractMinecart", "setMaxSpeedAirVertical", "void setMaxSpeedAirVertical(double)", "vehicle_movement", "Set maximum vertical air speed without changing rail speed caps.", "net/minecraft/world/entity/vehicle/AbstractMinecart.html", "EntityMinecart#setMaxSpeedAirVertical"),
    t!("AbstractMinecart", "hasCustomDisplay", "boolean hasCustomDisplay()", "vehicle_rendering", "Read whether cart uses an explicit block display instead of its cart-type default.", "net/minecraft/world/entity/vehicle/AbstractMinecart.html", "EntityMinecart#hasDisplayTile"),
    t!("AbstractMinecart", "setCustomDisplay", "void setCustomDisplay(boolean)", "vehicle_rendering", "Toggle use of custom display state independently from display block value.", "net/minecraft/world/entity/vehicle/AbstractMinecart.html", "EntityMinecart#setHasDisplayTile"),
    // Inherited Netty ByteBuf primitives exposed through FriendlyByteBuf.
    t!("FriendlyByteBuf", "alloc", "ByteBufAllocator alloc()", "networking", "Return the buffer's allocator; preserve direct and pooled allocation behavior.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#alloc"),
    t!("FriendlyByteBuf", "array", "byte[] array()", "networking", "Expose the backing array only when hasArray is true; not all buffers are heap-backed.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#array"),
    t!("FriendlyByteBuf", "arrayOffset", "int arrayOffset()", "networking", "Return the accessible backing array offset independently of readerIndex.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#arrayOffset"),
    t!("FriendlyByteBuf", "capacity", "int capacity()", "networking", "Return total buffer capacity, not readable bytes or maximum capacity.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#capacity"),
    t!("FriendlyByteBuf", "clear", "FriendlyByteBuf clear()", "networking", "Reset reader and writer indices without zeroing stored bytes.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#clear"),
    t!("FriendlyByteBuf", "compareTo", "int compareTo(ByteBuf)", "networking", "Compare readable byte sequences and preserve lexicographic/signed-byte ordering.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#compareTo"),
    t!("FriendlyByteBuf", "copy", "ByteBuf copy()", "networking", "Copy the readable region into independent storage; unlike duplicate, do not share content.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#copy"),
    t!("FriendlyByteBuf", "discardReadBytes", "FriendlyByteBuf discardReadBytes()", "networking", "Discard consumed bytes and compact remaining readable bytes while adjusting indices.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#discardReadBytes"),
    t!("FriendlyByteBuf", "discardSomeReadBytes", "FriendlyByteBuf discardSomeReadBytes()", "networking", "Perform best-effort compaction; preserve that the call is not guaranteed to compact every time.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#discardSomeReadBytes"),
    t!("FriendlyByteBuf", "duplicate", "ByteBuf duplicate()", "networking", "Create a shared-content view with independent reader and writer indices.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#duplicate"),
    t!("FriendlyByteBuf", "ensureWritable", "FriendlyByteBuf ensureWritable(int)", "networking", "Ensure requested writable capacity while preserving max-capacity expansion and return semantics.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#ensureWritable"),
    t!("FriendlyByteBuf", "getBoolean", "boolean getBoolean(int)", "networking", "Read a boolean at an absolute index without changing readerIndex.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#getBoolean"),
    t!("FriendlyByteBuf", "getByte", "byte getByte(int)", "networking", "Read a signed byte at an absolute index without advancing readerIndex.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#getByte"),
    t!("FriendlyByteBuf", "getBytes", "FriendlyByteBuf getBytes(int, byte[])", "networking", "Copy bytes from an absolute index without changing readerIndex; preserve destination offset and length overloads.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#getBytes"),
    t!("FriendlyByteBuf", "getChar", "char getChar(int)", "networking", "Read a two-byte character at an absolute index using the buffer byte order.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#getChar"),
    t!("FriendlyByteBuf", "getDouble", "double getDouble(int)", "networking", "Read an IEEE-754 double at an absolute index without changing readerIndex.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#getDouble"),
    t!("FriendlyByteBuf", "getFloat", "float getFloat(int)", "networking", "Read an IEEE-754 float at an absolute index without changing readerIndex.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#getFloat"),
    t!("FriendlyByteBuf", "getInt", "int getInt(int)", "networking", "Read a 32-bit integer at an absolute index without advancing readerIndex.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#getInt"),
    t!("FriendlyByteBuf", "getLong", "long getLong(int)", "networking", "Read a 64-bit integer at an absolute index without advancing readerIndex.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#getLong"),
    t!("FriendlyByteBuf", "getMedium", "int getMedium(int)", "networking", "Read a signed three-byte integer at an absolute index with sign extension.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#getMedium"),
    t!("FriendlyByteBuf", "getShort", "short getShort(int)", "networking", "Read a signed 16-bit value at an absolute index without moving readerIndex.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#getShort"),
    t!("FriendlyByteBuf", "getUnsignedByte", "short getUnsignedByte(int)", "networking", "Read an unsigned byte and preserve widening to the target numeric type.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#getUnsignedByte"),
    t!("FriendlyByteBuf", "getUnsignedInt", "long getUnsignedInt(int)", "networking", "Read an unsigned 32-bit value at an absolute index and widen to long.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#getUnsignedInt"),
    t!("FriendlyByteBuf", "getUnsignedMedium", "int getUnsignedMedium(int)", "networking", "Read an unsigned three-byte integer at an absolute index.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#getUnsignedMedium"),
    t!("FriendlyByteBuf", "getUnsignedShort", "int getUnsignedShort(int)", "networking", "Read an unsigned 16-bit value at an absolute index and widen to int.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#getUnsignedShort"),
    t!("FriendlyByteBuf", "isReadable", "boolean isReadable()", "networking", "Check whether unread bytes remain; preserve minimum-byte overloads and non-mutating behavior.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#isReadable"),
    t!("FriendlyByteBuf", "isWritable", "boolean isWritable()", "networking", "Check writable capacity without modifying writerIndex.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#isWritable"),
    t!("FriendlyByteBuf", "markReaderIndex", "FriendlyByteBuf markReaderIndex()", "networking", "Save the current reader index for a later resetReaderIndex call.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#markReaderIndex"),
    t!("FriendlyByteBuf", "markWriterIndex", "FriendlyByteBuf markWriterIndex()", "networking", "Save the current writer index for a later resetWriterIndex call.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#markWriterIndex"),
    t!("FriendlyByteBuf", "maxCapacity", "int maxCapacity()", "networking", "Read the maximum expandable buffer capacity, distinct from current capacity.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#maxCapacity"),
    t!("FriendlyByteBuf", "maxWritableBytes", "int maxWritableBytes()", "networking", "Read the maximum additional writable bytes before reaching max capacity.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#maxWritableBytes"),
    t!("FriendlyByteBuf", "readableBytes", "int readableBytes()", "networking", "Return writerIndex minus readerIndex without consuming the buffer.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#readableBytes"),
    t!("FriendlyByteBuf", "readBoolean", "boolean readBoolean()", "networking", "Read a boolean byte and advance readerIndex.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#readBoolean"),
    t!("FriendlyByteBuf", "readByte", "byte readByte()", "networking", "Read a signed byte and advance readerIndex.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#readByte"),
    t!("FriendlyByteBuf", "readBytes", "FriendlyByteBuf readBytes(byte[])", "networking", "Read bytes into the destination array and advance readerIndex; preserve offset/length overloads.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#readBytes"),
    t!("FriendlyByteBuf", "readChar", "char readChar()", "networking", "Read a two-byte character using the buffer byte order and advance readerIndex.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#readChar"),
    t!("FriendlyByteBuf", "readDouble", "double readDouble()", "networking", "Read an IEEE-754 double and advance readerIndex by eight bytes.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#readDouble"),
    t!("FriendlyByteBuf", "readFloat", "float readFloat()", "networking", "Read an IEEE-754 float and advance readerIndex by four bytes.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#readFloat"),
    t!("FriendlyByteBuf", "readInt", "int readInt()", "networking", "Read a 32-bit integer and advance readerIndex by four bytes.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#readInt"),
    t!("FriendlyByteBuf", "readerIndex", "int readerIndex()", "networking", "Read the current reader index without modifying it.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#readerIndex"),
    t!("FriendlyByteBuf", "readLong", "long readLong()", "networking", "Read a 64-bit integer and advance readerIndex by eight bytes.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#readLong"),
    t!("FriendlyByteBuf", "readMedium", "int readMedium()", "networking", "Read a signed three-byte integer and preserve sign extension.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#readMedium"),
    t!("FriendlyByteBuf", "readShort", "short readShort()", "networking", "Read a signed 16-bit integer and advance readerIndex by two bytes.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#readShort"),
    t!("FriendlyByteBuf", "readUnsignedByte", "short readUnsignedByte()", "networking", "Read an unsigned byte and preserve its 0..255 range when widening.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#readUnsignedByte"),
    t!("FriendlyByteBuf", "readUnsignedInt", "long readUnsignedInt()", "networking", "Read an unsigned 32-bit integer and widen to long.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#readUnsignedInt"),
    t!("FriendlyByteBuf", "readUnsignedMedium", "int readUnsignedMedium()", "networking", "Read an unsigned three-byte integer and widen to int.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#readUnsignedMedium"),
    t!("FriendlyByteBuf", "readUnsignedShort", "int readUnsignedShort()", "networking", "Read an unsigned 16-bit integer and widen to int.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#readUnsignedShort"),
    t!("FriendlyByteBuf", "writeBoolean", "FriendlyByteBuf writeBoolean(boolean)", "networking", "Write a boolean as one byte and advance writerIndex.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#writeBoolean"),
    t!("FriendlyByteBuf", "writeByte", "FriendlyByteBuf writeByte(int)", "networking", "Write the low eight bits and preserve byte truncation semantics.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#writeByte"),
    t!("FriendlyByteBuf", "writeBytes", "FriendlyByteBuf writeBytes(byte[])", "networking", "Write all source array bytes and advance writerIndex.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#writeBytes"),
    t!("FriendlyByteBuf", "writeChar", "FriendlyByteBuf writeChar(int)", "networking", "Write a two-byte character using the buffer byte order.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#writeChar"),
    t!("FriendlyByteBuf", "writeDouble", "FriendlyByteBuf writeDouble(double)", "networking", "Write an IEEE-754 double and advance writerIndex by eight bytes.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#writeDouble"),
    t!("FriendlyByteBuf", "writeFloat", "FriendlyByteBuf writeFloat(float)", "networking", "Write an IEEE-754 float and advance writerIndex by four bytes.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#writeFloat"),
    t!("FriendlyByteBuf", "writeInt", "FriendlyByteBuf writeInt(int)", "networking", "Write a 32-bit integer using the buffer byte order and advance writerIndex.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#writeInt"),
    t!("FriendlyByteBuf", "writeLong", "FriendlyByteBuf writeLong(long)", "networking", "Write a 64-bit integer and advance writerIndex by eight bytes.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#writeLong"),
    t!("FriendlyByteBuf", "writeMedium", "FriendlyByteBuf writeMedium(int)", "networking", "Write the low three bytes and preserve truncation behavior.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#writeMedium"),
    t!("FriendlyByteBuf", "writeShort", "FriendlyByteBuf writeShort(int)", "networking", "Write the low 16 bits as a short while preserving byte order.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#writeShort"),
    t!("FriendlyByteBuf", "writeZero", "FriendlyByteBuf writeZero(int)", "networking", "Write the requested number of zero bytes and advance writerIndex.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#writeZero"),
    t!("FriendlyByteBuf", "writerIndex", "int writerIndex()", "networking", "Read the current writer index without changing it.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#writerIndex"),
    // Remaining reference-counted, read-only and little-endian ByteBuf contracts.
    t!("FriendlyByteBuf", "bytesBefore", "int bytesBefore(byte)", "netty_buffer", "Count bytes before the first matching byte without consuming the buffer.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#bytesBefore"),
    t!("FriendlyByteBuf", "equals", "boolean equals(Object)", "netty_buffer", "Compare readable content and preserve Netty's buffer content equality rather than Java object identity.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#equals"),
    t!("FriendlyByteBuf", "forEachByte", "int forEachByte(ByteProcessor)", "netty_buffer", "Scan readable bytes until ByteProcessor stops; preserve processor callback and index return semantics.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#forEachByte"),
    t!("FriendlyByteBuf", "forEachByteDesc", "int forEachByteDesc(ByteProcessor)", "netty_buffer", "Scan readable bytes in reverse until ByteProcessor stops; preserve reverse-index semantics.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#forEachByteDesc"),
    t!("FriendlyByteBuf", "getVarIntSize", "int getVarIntSize(int)", "networking", "Return the encoded VarInt byte count without writing to the buffer.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#getVarIntSize"),
    t!("FriendlyByteBuf", "hasArray", "boolean hasArray()", "netty_buffer", "Check whether the buffer exposes a heap backing array before calling array/arrayOffset.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#hasArray"),
    t!("FriendlyByteBuf", "hasMemoryAddress", "boolean hasMemoryAddress()", "netty_buffer", "Check whether a native memory address is accessible before calling memoryAddress.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#hasMemoryAddress"),
    t!("FriendlyByteBuf", "hashCode", "int hashCode()", "netty_buffer", "Hash readable bytes according to Netty buffer content semantics; preserve reader/writer range.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#hashCode"),
    t!("FriendlyByteBuf", "indexOf", "int indexOf(int, int, byte)", "netty_buffer", "Search an index range for a byte; preserve start/end ordering and -1 not-found behavior.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#indexOf"),
    t!("FriendlyByteBuf", "internalNioBuffer", "ByteBuffer internalNioBuffer(int, int)", "netty_buffer", "Return an internal NIO view with shared storage and restricted lifecycle; do not use as an owned copy.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#internalNioBuffer"),
    t!("FriendlyByteBuf", "isDirect", "boolean isDirect()", "netty_buffer", "Check whether the backing storage is direct/native rather than heap-backed.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#isDirect"),
    t!("FriendlyByteBuf", "memoryAddress", "long memoryAddress()", "netty_buffer", "Read native memory address only after hasMemoryAddress succeeds; preserve unsafe/native access guards.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#memoryAddress"),
    t!("FriendlyByteBuf", "nioBuffer", "ByteBuffer nioBuffer()", "netty_buffer", "Create a NIO view over readable bytes; preserve shared backing storage rather than copying.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#nioBuffer"),
    t!("FriendlyByteBuf", "nioBufferCount", "int nioBufferCount()", "netty_buffer", "Return how many NIO buffers represent the readable byte sequence; composite buffers may return more than one.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#nioBufferCount"),
    t!("FriendlyByteBuf", "nioBuffers", "ByteBuffer[] nioBuffers()", "netty_buffer", "Return NIO views covering readable bytes; preserve multiple-region behavior for composite buffers.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#nioBuffers"),
    t!("FriendlyByteBuf", "order", "ByteOrder order()", "netty_buffer", "Read the buffer byte order used by primitive numeric reads/writes.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#order"),
    t!("FriendlyByteBuf", "refCnt", "int refCnt()", "netty_buffer", "Read the reference count; do not assume the buffer remains accessible after it reaches zero.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#refCnt"),
    t!("FriendlyByteBuf", "release", "boolean release()", "netty_buffer", "Decrease the reference count and deallocate when it reaches zero; preserve retain/release ownership balance.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#release"),
    t!("FriendlyByteBuf", "resetReaderIndex", "FriendlyByteBuf resetReaderIndex()", "netty_buffer", "Restore the previously marked reader index; retain the mark/reset pairing semantics.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#resetReaderIndex"),
    t!("FriendlyByteBuf", "resetWriterIndex", "FriendlyByteBuf resetWriterIndex()", "netty_buffer", "Restore the previously marked writer index; retain the mark/reset pairing semantics.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#resetWriterIndex"),
    t!("FriendlyByteBuf", "retain", "FriendlyByteBuf retain()", "netty_buffer", "Increment the reference count and preserve ownership balance across retained views.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#retain"),
    t!("FriendlyByteBuf", "setBoolean", "FriendlyByteBuf setBoolean(int, boolean)", "netty_buffer", "Write a boolean at an absolute index without changing writerIndex.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#setBoolean"),
    t!("FriendlyByteBuf", "setByte", "FriendlyByteBuf setByte(int, int)", "netty_buffer", "Write the low eight bits at an absolute index without changing writerIndex.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#setByte"),
    t!("FriendlyByteBuf", "setBytes", "FriendlyByteBuf setBytes(int, byte[])", "netty_buffer", "Write bytes at an absolute index without changing writerIndex; preserve source offset/length overloads.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#setBytes"),
    t!("FriendlyByteBuf", "setChar", "FriendlyByteBuf setChar(int, int)", "netty_buffer", "Write a two-byte character at an absolute index using buffer byte order.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#setChar"),
    t!("FriendlyByteBuf", "setDouble", "FriendlyByteBuf setDouble(int, double)", "netty_buffer", "Write an IEEE-754 double at an absolute index without changing writerIndex.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#setDouble"),
    t!("FriendlyByteBuf", "setFloat", "FriendlyByteBuf setFloat(int, float)", "netty_buffer", "Write an IEEE-754 float at an absolute index without changing writerIndex.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#setFloat"),
    t!("FriendlyByteBuf", "setIndex", "FriendlyByteBuf setIndex(int, int)", "netty_buffer", "Set reader and writer indices together; validate 0 <= readerIndex <= writerIndex <= capacity.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#setIndex"),
    t!("FriendlyByteBuf", "setInt", "FriendlyByteBuf setInt(int, int)", "netty_buffer", "Write a 32-bit integer at an absolute index using buffer byte order.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#setInt"),
    t!("FriendlyByteBuf", "setLong", "FriendlyByteBuf setLong(int, long)", "netty_buffer", "Write a 64-bit integer at an absolute index using buffer byte order.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#setLong"),
    t!("FriendlyByteBuf", "setMedium", "FriendlyByteBuf setMedium(int, int)", "netty_buffer", "Write the low three bytes at an absolute index and preserve truncation semantics.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#setMedium"),
    t!("FriendlyByteBuf", "setShort", "FriendlyByteBuf setShort(int, int)", "netty_buffer", "Write the low sixteen bits at an absolute index using buffer byte order.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#setShort"),
    t!("FriendlyByteBuf", "setZero", "FriendlyByteBuf setZero(int, int)", "netty_buffer", "Zero a requested range at an absolute index without changing writerIndex.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#setZero"),
    t!("FriendlyByteBuf", "skipBytes", "FriendlyByteBuf skipBytes(int)", "netty_buffer", "Advance readerIndex by the requested count; preserve underflow behavior when fewer bytes are readable.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#skipBytes"),
    t!("FriendlyByteBuf", "toString", "String toString(Charset)", "netty_buffer", "Decode the readable byte range using the supplied charset; do not assume UTF-8 unless the source does.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#toString"),
    t!("FriendlyByteBuf", "unwrap", "ByteBuf unwrap()", "netty_buffer", "Return the wrapped underlying ByteBuf when present; preserve null/unwrapped handling.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#unwrap"),
    t!("FriendlyByteBuf", "writableBytes", "int writableBytes()", "netty_buffer", "Return current writable space (capacity minus writerIndex) without expanding the buffer.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#writableBytes"),
    t!("FriendlyByteBuf", "asReadOnly", "ByteBuf asReadOnly()", "netty_buffer", "Create a read-only view sharing storage; mutations through the view must fail while other aliases may still change content.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#asReadOnly"),
    t!("FriendlyByteBuf", "getCharSequence", "CharSequence getCharSequence(int, int, Charset)", "netty_buffer", "Decode a character sequence at an absolute index without advancing readerIndex.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#getCharSequence"),
    t!("FriendlyByteBuf", "getIntLE", "int getIntLE(int)", "netty_buffer", "Read a 32-bit integer at an absolute index using little-endian byte order.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#getIntLE"),
    t!("FriendlyByteBuf", "getLongLE", "long getLongLE(int)", "netty_buffer", "Read a 64-bit integer at an absolute index using little-endian byte order.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#getLongLE"),
    t!("FriendlyByteBuf", "getMediumLE", "int getMediumLE(int)", "netty_buffer", "Read a signed 24-bit integer at an absolute index using little-endian byte order.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#getMediumLE"),
    t!("FriendlyByteBuf", "getShortLE", "short getShortLE(int)", "netty_buffer", "Read a signed 16-bit integer at an absolute index using little-endian byte order.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#getShortLE"),
    t!("FriendlyByteBuf", "getUnsignedIntLE", "long getUnsignedIntLE(int)", "netty_buffer", "Read an unsigned 32-bit value at an absolute index using little-endian order and widen to long.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#getUnsignedIntLE"),
    t!("FriendlyByteBuf", "getUnsignedMediumLE", "int getUnsignedMediumLE(int)", "netty_buffer", "Read an unsigned 24-bit value at an absolute index using little-endian byte order.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#getUnsignedMediumLE"),
    t!("FriendlyByteBuf", "getUnsignedShortLE", "int getUnsignedShortLE(int)", "netty_buffer", "Read an unsigned 16-bit value at an absolute index using little-endian order and widen to int.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#getUnsignedShortLE"),
    t!("FriendlyByteBuf", "isReadOnly", "boolean isReadOnly()", "netty_buffer", "Check whether writes through this view are prohibited.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#isReadOnly"),
    t!("FriendlyByteBuf", "readCharSequence", "CharSequence readCharSequence(int, Charset)", "netty_buffer", "Decode the requested number of bytes using the supplied charset and advance readerIndex.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#readCharSequence"),
    t!("FriendlyByteBuf", "readIntLE", "int readIntLE()", "netty_buffer", "Read a 32-bit integer using little-endian byte order and advance readerIndex.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#readIntLE"),
    t!("FriendlyByteBuf", "readLongLE", "long readLongLE()", "netty_buffer", "Read a 64-bit integer using little-endian byte order and advance readerIndex.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#readLongLE"),
    t!("FriendlyByteBuf", "readMediumLE", "int readMediumLE()", "netty_buffer", "Read a signed 24-bit integer using little-endian byte order with sign extension.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#readMediumLE"),
    t!("FriendlyByteBuf", "readRetainedSlice", "ByteBuf readRetainedSlice(int)", "netty_buffer", "Create a retained view of the next bytes and advance readerIndex; ensure the extra reference is eventually released.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#readRetainedSlice"),
    t!("FriendlyByteBuf", "readShortLE", "short readShortLE()", "netty_buffer", "Read a signed 16-bit integer using little-endian byte order and advance readerIndex.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#readShortLE"),
    t!("FriendlyByteBuf", "readTime", "long readTime()", "networking", "Read the packet buffer's encoded time value and preserve its exact wire format.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#readTime"),
    t!("FriendlyByteBuf", "readUnsignedIntLE", "long readUnsignedIntLE()", "netty_buffer", "Read an unsigned 32-bit integer using little-endian byte order and widen to long.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#readUnsignedIntLE"),
    t!("FriendlyByteBuf", "readUnsignedMediumLE", "int readUnsignedMediumLE()", "netty_buffer", "Read an unsigned 24-bit integer using little-endian byte order.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#readUnsignedMediumLE"),
    t!("FriendlyByteBuf", "readUnsignedShortLE", "int readUnsignedShortLE()", "netty_buffer", "Read an unsigned 16-bit integer using little-endian byte order and widen to int.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#readUnsignedShortLE"),
    t!("FriendlyByteBuf", "retainedDuplicate", "ByteBuf retainedDuplicate()", "netty_buffer", "Create a shared-content view with independent indices and increment the reference count.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#retainedDuplicate"),
    t!("FriendlyByteBuf", "retainedSlice", "ByteBuf retainedSlice()", "netty_buffer", "Create a retained view over the readable region without copying and increment the reference count.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#retainedSlice"),
    t!("FriendlyByteBuf", "setCharSequence", "int setCharSequence(int, CharSequence, Charset)", "netty_buffer", "Encode a character sequence at an absolute index without changing writerIndex; return bytes written.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#setCharSequence"),
    t!("FriendlyByteBuf", "setIntLE", "FriendlyByteBuf setIntLE(int, int)", "netty_buffer", "Write a 32-bit integer at an absolute index using little-endian order.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#setIntLE"),
    t!("FriendlyByteBuf", "setLongLE", "FriendlyByteBuf setLongLE(int, long)", "netty_buffer", "Write a 64-bit integer at an absolute index using little-endian order.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#setLongLE"),
    t!("FriendlyByteBuf", "setMediumLE", "FriendlyByteBuf setMediumLE(int, int)", "netty_buffer", "Write a 24-bit integer at an absolute index using little-endian order.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#setMediumLE"),
    t!("FriendlyByteBuf", "setShortLE", "FriendlyByteBuf setShortLE(int, int)", "netty_buffer", "Write a 16-bit integer at an absolute index using little-endian order.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#setShortLE"),
    t!("FriendlyByteBuf", "touch", "FriendlyByteBuf touch()", "netty_buffer", "Attach reference-count tracking hints for leak diagnostics; no data bytes are changed.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#touch"),
    t!("FriendlyByteBuf", "writeCharSequence", "int writeCharSequence(CharSequence, Charset)", "netty_buffer", "Encode a character sequence using the supplied charset and advance writerIndex by the bytes written.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#writeCharSequence"),
    t!("FriendlyByteBuf", "writeIntLE", "FriendlyByteBuf writeIntLE(int)", "netty_buffer", "Write a 32-bit integer using little-endian byte order.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#writeIntLE"),
    t!("FriendlyByteBuf", "writeLongLE", "FriendlyByteBuf writeLongLE(long)", "netty_buffer", "Write a 64-bit integer using little-endian byte order.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#writeLongLE"),
    t!("FriendlyByteBuf", "writeMediumLE", "FriendlyByteBuf writeMediumLE(int)", "netty_buffer", "Write a 24-bit integer using little-endian byte order.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#writeMediumLE"),
    t!("FriendlyByteBuf", "writeShortLE", "FriendlyByteBuf writeShortLE(int)", "netty_buffer", "Write a 16-bit integer using little-endian byte order.", "net/minecraft/network/FriendlyByteBuf.html", "PacketBuffer#writeShortLE"),
    // NeoForge 1.21.1 server and event-loop contracts for legacy MinecraftServer calls.
    t!("MinecraftServer", "getCommands", "Commands getCommands()", "commands", "Return the modern command dispatcher facade; translate legacy ICommandManager operations rather than copying the object.", "net/minecraft/server/MinecraftServer.html", "MinecraftServer#getCommandManager"),
    t!("MinecraftServer", "isSpawningMonsters", "boolean isSpawningMonsters()", "server_spawning", "Read the global hostile-mob spawning policy.", "net/minecraft/server/MinecraftServer.html", "MinecraftServer#allowSpawnMonsters"),
    t!("MinecraftServer", "isSpawningAnimals", "boolean isSpawningAnimals()", "server_spawning", "Read global animal spawning policy.", "net/minecraft/server/MinecraftServer.html", "MinecraftServer#getCanSpawnAnimals"),
    t!("MinecraftServer", "areNpcsEnabled", "boolean areNpcsEnabled()", "server_spawning", "Read NPC spawning separately from animals and monsters.", "net/minecraft/server/MinecraftServer.html", "MinecraftServer#getCanSpawnNPCs"),
    t!("MinecraftServer", "getPlayerCount", "int getPlayerCount()", "server_players", "Return connected-player count, not configured capacity.", "net/minecraft/server/MinecraftServer.html", "MinecraftServer#getCurrentPlayerCount"),
    t!("MinecraftServer", "getServerDirectory", "Path getServerDirectory()", "server_files", "Return the root server path; per-world save paths are resolved separately.", "net/minecraft/server/MinecraftServer.html", "MinecraftServer#getDataDirectory"),
    t!("MinecraftServer", "getFile", "Path getFile(String)", "server_files", "Resolve a relative path under the server root while preserving validation semantics.", "net/minecraft/server/MinecraftServer.html", "MinecraftServer#getFile"),
    t!("MinecraftServer", "getServerVersion", "String getServerVersion()", "server_status", "Return server version string, separate from network protocol and loader versions.", "net/minecraft/server/MinecraftServer.html", "MinecraftServer#getMinecraftVersion"),
    t!("MinecraftServer", "getMotd", "String getMotd()", "server_status", "Return the message of the day advertised in server status.", "net/minecraft/server/MinecraftServer.html", "MinecraftServer#getMOTD"),
    t!("MinecraftServer", "getPlayerNames", "String[] getPlayerNames()", "server_players", "Return currently online player names in PlayerList order.", "net/minecraft/server/MinecraftServer.html", "MinecraftServer#getOnlinePlayerNames"),
    t!("MinecraftServer", "getSpawnProtectionRadius", "int getSpawnProtectionRadius()", "server_spawning", "Return global spawn-protection radius in blocks.", "net/minecraft/server/MinecraftServer.html", "MinecraftServer#getSpawnProtectionSize"),
    t!("MinecraftServer", "isDedicatedServer", "boolean isDedicatedServer()", "server_environment", "Identify a dedicated server rather than inferring from logical side.", "net/minecraft/server/MinecraftServer.html", "MinecraftServer#isDedicatedServer"),
    t!("MinecraftServer", "isPvpAllowed", "boolean isPvpAllowed()", "server_permissions", "Read global PvP policy separately from team and player damage checks.", "net/minecraft/server/MinecraftServer.html", "MinecraftServer#isPVPEnabled"),
    t!("MinecraftServer", "isRunning", "boolean isRunning()", "server_lifecycle", "Read whether the main server loop is running.", "net/minecraft/server/MinecraftServer.html", "MinecraftServer#isServerRunning"),
    t!("MinecraftServer", "isStopped", "boolean isStopped()", "server_lifecycle", "Read stopped state independently of the running loop flag.", "net/minecraft/server/MinecraftServer.html", "MinecraftServer#isServerStopped"),
    t!("MinecraftServer", "isSingleplayer", "boolean isSingleplayer()", "server_environment", "Identify the integrated singleplayer server.", "net/minecraft/server/MinecraftServer.html", "MinecraftServer#isSinglePlayer"),
    t!("MinecraftServer", "setPvpAllowed", "void setPvpAllowed(boolean)", "server_permissions", "Update global PvP policy while preserving validation/synchronization.", "net/minecraft/server/MinecraftServer.html", "MinecraftServer#setAllowPvp"),
    t!("MinecraftServer", "setMotd", "void setMotd(String)", "server_status", "Set the advertised message of the day and preserve status cache refresh semantics.", "net/minecraft/server/MinecraftServer.html", "MinecraftServer#setMOTD"),
    t!("MinecraftServer", "setPlayerIdleTimeout", "void setPlayerIdleTimeout(int)", "server_players", "Set timeout in minutes; preserve zero-as-disabled semantics.", "net/minecraft/server/MinecraftServer.html", "MinecraftServer#setPlayerIdleTimeout"),
    t!("MinecraftServer", "halt", "void halt(boolean)", "server_lifecycle", "Request controlled server shutdown; preserve wait-for-server option and never directly exit the JVM.", "net/minecraft/server/MinecraftServer.html", "MinecraftServer#initiateShutdown"),
    t!("MinecraftServer", "addTickable", "void addTickable(Runnable)", "server_tick", "Register work in the server tickable list and preserve lifecycle ownership.", "net/minecraft/server/MinecraftServer.html", "MinecraftServer#registerTickable"),
    t!("MinecraftServer", "tickServer", "void tickServer(BooleanSupplier)", "server_tick", "Execute the central server tick with a time-budget predicate; migrate source effects to the matching tick phases.", "net/minecraft/server/MinecraftServer.html", "MinecraftServer#tick"),
    t!("MinecraftServer", "tickChildren", "void tickChildren(BooleanSupplier)", "server_tick", "Tick child levels within the server time budget; do not run in addition to a complete central tick.", "net/minecraft/server/MinecraftServer.html", "MinecraftServer#updateTimeLightAndEntities"),
    t!("MinecraftServer", "getAdvancements", "ServerAdvancementManager getAdvancements()", "advancements", "Return registry-backed advancement definitions and progress manager.", "net/minecraft/server/MinecraftServer.html", "MinecraftServer#getAdvancementManager"),
    t!("MinecraftServer", "getStatus", "ServerStatus getStatus()", "server_status", "Return immutable modern status data; translate legacy status response construction and serialization.", "net/minecraft/server/MinecraftServer.html", "MinecraftServer#getServerStatusResponse"),
    t!("MinecraftServer", "getTickCount", "int getTickCount()", "server_tick", "Return elapsed server tick count for timing and periodic work.", "net/minecraft/server/MinecraftServer.html", "MinecraftServer#getTickCounter"),
    t!("MinecraftServer", "getServerResourcePack", "Optional<MinecraftServer.ServerResourcePackInfo> getServerResourcePack()", "resources", "Return optional server pack metadata including URL/hash; preserve absent-pack and required-prompt flags.", "net/minecraft/server/MinecraftServer.html", "MinecraftServer#getResourcePackUrl; MinecraftServer#getResourcePackHash"),
    t!("MinecraftServer", "setDifficulty", "void setDifficulty(Difficulty, boolean)", "world_data", "Set server difficulty with explicit force semantics; update loaded levels and honor the difficulty lock.", "net/minecraft/server/MinecraftServer.html", "MinecraftServer#setDifficultyForAllWorlds"),
    t!("MinecraftServer", "getServerModName", "String getServerModName()", "server_status", "Return the client-visible server brand separately from game and loader versions.", "net/minecraft/server/MinecraftServer.html", "MinecraftServer#getServerModName"),
    t!("MinecraftServer", "getPreventProxyConnections", "boolean getPreventProxyConnections()", "server_permissions", "Read proxy-connection enforcement policy.", "net/minecraft/server/MinecraftServer.html", "MinecraftServer#getPreventProxyConnections"),
    t!("MinecraftServer", "setPreventProxyConnections", "void setPreventProxyConnections(boolean)", "server_permissions", "Set proxy-connection enforcement policy and preserve handshake enforcement.", "net/minecraft/server/MinecraftServer.html", "MinecraftServer#setPreventProxyConnections"),
    t!("MinecraftServer", "isFlightAllowed", "boolean isFlightAllowed()", "server_permissions", "Read server-wide flight allowance.", "net/minecraft/server/MinecraftServer.html", "MinecraftServer#isFlightAllowed"),
    t!("MinecraftServer", "setFlightAllowed", "void setFlightAllowed(boolean)", "server_permissions", "Set server-wide flight allowance; player ability updates may be required.", "net/minecraft/server/MinecraftServer.html", "MinecraftServer#setAllowFlight"),
    t!("MinecraftServer", "isDemo", "boolean isDemo()", "server_environment", "Read whether this server is configured as a demo world.", "net/minecraft/server/MinecraftServer.html", "MinecraftServer#isDemo"),
    t!("MinecraftServer", "setDemo", "void setDemo(boolean)", "server_environment", "Set demo state according to modern server lifecycle behavior.", "net/minecraft/server/MinecraftServer.html", "MinecraftServer#setDemo"),
    t!("BlockableEventLoop", "isSameThread", "boolean isSameThread()", "threading", "Check whether the caller is executing on the event loop's owning thread.", "net/minecraft/util/thread/BlockableEventLoop.html", "MinecraftServer#isCallingFromMinecraftThread"),
    // Damage sources, biome predicates, chunk checks and combat mitigation.
    t!("DamageSources", "arrow", "DamageSource arrow(AbstractArrow, Entity)", "combat", "Keep the immediate arrow distinct from its responsible owner.", "net/minecraft/world/damagesource/DamageSources.html", "DamageSource#causeArrowDamage"),
    t!("DamageSources", "fireball", "DamageSource fireball(Fireball, Entity)", "combat", "Preserve the fireball as direct source and its shooter as responsible entity.", "net/minecraft/world/damagesource/DamageSources.html", "DamageSource#causeFireballDamage"),
    t!("DamageSources", "indirectMagic", "DamageSource indirectMagic(Entity, Entity)", "combat", "Preserve direct and indirect source identities for magic projectile damage.", "net/minecraft/world/damagesource/DamageSources.html", "DamageSource#causeIndirectMagicDamage"),
    t!("DamageSources", "mobProjectile", "DamageSource mobProjectile(Entity, LivingEntity)", "combat", "Preserve the projectile entity and owning living entity as distinct identities.", "net/minecraft/world/damagesource/DamageSources.html", "DamageSource#causeIndirectDamage"),
    t!("DamageSources", "mobAttack", "DamageSource mobAttack(LivingEntity)", "combat", "Create a direct mob attack source attributed to the living attacker.", "net/minecraft/world/damagesource/DamageSources.html", "DamageSource#causeMobDamage"),
    t!("DamageSources", "playerAttack", "DamageSource playerAttack(Player)", "combat", "Create a player attack source while retaining player-specific damage semantics.", "net/minecraft/world/damagesource/DamageSources.html", "DamageSource#causePlayerDamage"),
    t!("DamageSources", "thorns", "DamageSource thorns(Entity)", "combat", "Attribute reflected thorns damage to the responsible entity.", "net/minecraft/world/damagesource/DamageSources.html", "DamageSource#causeThornsDamage"),
    t!("DamageSources", "thrown", "DamageSource thrown(Entity, Entity)", "combat", "Preserve thrown object and thrower as separate direct/indirect sources.", "net/minecraft/world/damagesource/DamageSources.html", "DamageSource#causeThrownDamage"),
    t!("DamageSources", "explosion", "DamageSource explosion(Explosion)", "combat", "Build explosion damage from its context and preserve indirect ownership.", "net/minecraft/world/damagesource/DamageSources.html", "DamageSource#causeExplosionDamage"),
    t!("DamageSources", "explosion", "DamageSource explosion(Entity, Entity)", "combat", "Use this overload when source code provides direct and causing entities rather than an Explosion object.", "net/minecraft/world/damagesource/DamageSources.html", "DamageSource#causeExplosionDamage"),
    t!("DamageSource", "getDirectEntity", "Entity getDirectEntity()", "combat", "Return the immediate damaging entity, not necessarily the responsible shooter.", "net/minecraft/world/damagesource/DamageSource.html", "DamageSource#getImmediateSource"),
    t!("DamageSource", "getEntity", "Entity getEntity()", "combat", "Return the responsible entity separately from the direct projectile or damaging object.", "net/minecraft/world/damagesource/DamageSource.html", "DamageSource#getTrueSource"),
    t!("DamageSource", "getLocalizedDeathMessage", "Component getLocalizedDeathMessage(LivingEntity)", "combat", "Convert the legacy message to Component while retaining the damaged entity and attacker-specific translation.", "net/minecraft/world/damagesource/DamageSource.html", "DamageSource#getDeathMessage"),
    t!("DamageSource", "getFoodExhaustion", "float getFoodExhaustion()", "combat", "Preserve the source-specific exhaustion amount.", "net/minecraft/world/damagesource/DamageSource.html", "DamageSource#getHungerDamage"),
    t!("DamageSource", "getSourcePosition", "Vec3 getSourcePosition()", "combat", "Preserve an absent source position rather than inventing coordinates.", "net/minecraft/world/damagesource/DamageSource.html", "DamageSource#getDamageLocation"),
    t!("DamageSource", "isCreativePlayer", "boolean isCreativePlayer()", "combat", "Preserve creative-player attribution for source-specific damage behavior.", "net/minecraft/world/damagesource/DamageSource.html", "DamageSource#isCreativePlayer"),
    t!("Biome", "shouldFreeze", "boolean shouldFreeze(LevelReader, BlockPos, boolean)", "world_environment", "Translate the legacy water-edge flag to the target flag after checking its polarity in source code.", "net/minecraft/world/level/biome/Biome.html", "World#canBlockFreezeBody; World#canBlockFreezeNoWater; World#canBlockFreezeWater"),
    t!("Biome", "shouldSnow", "boolean shouldSnow(LevelReader, BlockPos)", "world_environment", "Preserve source sky visibility, precipitation and block-state preconditions.", "net/minecraft/world/level/biome/Biome.html", "World#canSnowAt; World#canSnowAtBody"),
    t!("LevelReader", "hasChunksAt", "boolean hasChunksAt(BlockPos, BlockPos)", "chunk", "Convert legacy center/radius coordinates into inclusive min/max positions and preserve loaded-only semantics.", "net/minecraft/world/level/LevelReader.html", "World#doChunksNearChunkExist"),
    t!("LevelReader", "hasChunk", "boolean hasChunk(int, int)", "chunk", "Check chunk presence without forcing a load; legacy allow-empty behavior needs an explicit policy.", "net/minecraft/world/level/LevelReader.html", "WorldServer#isChunkLoaded"),
    t!("LevelReader", "containsAnyLiquid", "boolean containsAnyLiquid(AABB)", "world_environment", "This only answers liquid presence; arbitrary legacy Material filters require an explicit block/fluid scan.", "net/minecraft/world/level/LevelReader.html", "World#isAABBInMaterial"),
    t!("BlockableEventLoop", "execute", "void execute(Runnable)", "threading", "Enqueue work on the owning event loop and preserve callers' synchronous/future expectations.", "net/minecraft/util/thread/BlockableEventLoop.html", "WorldServer#addScheduledTask"),
    t!("ServerLevel", "getEntity", "Entity getEntity(int)", "entity_query", "Look up by runtime entity id; UUID lookup is a separate overload.", "net/minecraft/server/level/ServerLevel.html", "WorldServer#getEntityByID"),
    t!("ServerLevel", "mayInteract", "boolean mayInteract(Player, BlockPos)", "block_interaction", "Preserve player context, spawn protection and custom permission checks.", "net/minecraft/server/level/ServerLevel.html", "WorldServer#canMineBlock; WorldServer#canMineBlockBody; WorldServer#isBlockModifiable"),
    t!("ServerLevel", "wakeUpAllPlayers", "void wakeUpAllPlayers()", "sleep", "Wake sleeping players while preserving sleep-status and weather/day transition logic.", "net/minecraft/server/level/ServerLevel.html", "WorldServer#wakeAllPlayers"),
    t!("LivingEntity", "getDamageAfterArmorAbsorb", "float getDamageAfterArmorAbsorb(DamageSource, float)", "combat", "Apply armor mitigation with full source context; keep this separate from magic mitigation.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#applyArmorCalculations; AbstractHorse#attackEntityFrom"),
    t!("LivingEntity", "getDamageAfterMagicAbsorb", "float getDamageAfterMagicAbsorb(DamageSource, float)", "combat", "Apply magic/protection mitigation after armor and retain source-specific enchantment protection.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#applyPotionDamageCalculations"),
    t!("LivingEntity", "blockUsingShield", "void blockUsingShield(LivingEntity)", "combat", "Preserve attacker context and 1.12 shield-disable/knockback side effects.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#blockUsingShield"),
    t!("LivingEntity", "hurtArmor", "void hurtArmor(DamageSource, float)", "combat", "Preserve source, damage amount and armor-slot iteration.", "net/minecraft/world/entity/LivingEntity.html", "EntityPlayer#damageArmor"),
    t!("LivingEntity", "hurtCurrentlyUsedShield", "void hurtCurrentlyUsedShield(float)", "combat", "Preserve absorbed amount, active-hand shield selection and shield-disable behavior.", "net/minecraft/world/entity/LivingEntity.html", "EntityPlayer#damageShield"),
    // Horse/animal behavior, rider control, taming, chest and saddle contracts.
    t!("AbstractHorse", "canEatGrass", "boolean canEatGrass()", "horse_behavior", "Preserve horse-specific grass-eating eligibility rather than reducing this to generic food checks.", "net/minecraft/world/entity/animal/horse/AbstractHorse.html", "AbstractHorse#canEatGrass"),
    t!("AbstractHorse", "canJump", "boolean canJump()", "horse_movement", "Preserve readiness and charge state; this is not the same as starting a rider jump.", "net/minecraft/world/entity/animal/horse/AbstractHorse.html", "AbstractHorse#canJump"),
    t!("AbstractHorse", "getAngrySound", "SoundEvent getAngrySound()", "horse_audio", "Return the registered anger SoundEvent; legacy string names need resource/registry resolution.", "net/minecraft/world/entity/animal/horse/AbstractHorse.html", "EntityHorse#getAngrySoundName; EntityHorse#getAngrySound; AbstractHorse#getAngrySound"),
    t!("AbstractHorse", "getEatAnim", "float getEatAnim(float)", "horse_animation", "Return interpolated eating animation progress for the supplied partial tick.", "net/minecraft/world/entity/animal/horse/AbstractHorse.html", "EntityHorse#getGrassEatingAmount; AbstractHorse#getGrassEatingAmount"),
    t!("AbstractHorse", "getInventorySize", "int getInventorySize()", "horse_inventory", "Return the subtype's inventory size including chest extensions where supported.", "net/minecraft/world/entity/animal/horse/AbstractHorse.html", "AbstractHorse#getInventorySize"),
    t!("AbstractHorse", "getMaxTemper", "int getMaxTemper()", "horse_taming", "Return the maximum temper threshold separately from current temper.", "net/minecraft/world/entity/animal/horse/AbstractHorse.html", "EntityHorse#getMaxTemper; AbstractHorse#getMaxTemper"),
    t!("AbstractHorse", "getMouthAnim", "float getMouthAnim(float)", "horse_animation", "Return mouth animation progress using partial-tick interpolation.", "net/minecraft/world/entity/animal/horse/AbstractHorse.html", "EntityHorse#getMouthOpennessAngle; AbstractHorse#getMouthOpennessAngle"),
    t!("AbstractHorse", "getOwnerUUID", "UUID getOwnerUUID()", "horse_ownership", "Return the owner UUID and preserve an absent owner rather than inventing a sentinel UUID.", "net/minecraft/world/entity/animal/horse/AbstractHorse.html", "EntityHorse#getOwnerId; AbstractHorse#getOwnerUniqueId"),
    t!("AbstractHorse", "getRiddenInput", "Vec3 getRiddenInput(Player, Vec3)", "horse_movement", "Transform rider input with horse-specific steering; do not replace with ordinary player movement input.", "net/minecraft/world/entity/animal/horse/AbstractHorse.html", "EntityHorse#moveEntityWithHeading; AbstractHorse#travel"),
    t!("AbstractHorse", "getRiddenSpeed", "float getRiddenSpeed(Player)", "horse_movement", "Return rider-controlled speed separately from jump strength and base movement attributes.", "net/minecraft/world/entity/animal/horse/AbstractHorse.html", "EntityHorse#moveEntityWithHeading; AbstractHorse#travel"),
    t!("AbstractHorse", "getStandAnim", "float getStandAnim(float)", "horse_animation", "Return rearing/standing animation progress with partial-tick interpolation.", "net/minecraft/world/entity/animal/horse/AbstractHorse.html", "EntityHorse#getRearingAmount; AbstractHorse#getRearingAmount"),
    t!("AbstractHorse", "getTemper", "int getTemper()", "horse_taming", "Read current taming temper independently of the maximum threshold.", "net/minecraft/world/entity/animal/horse/AbstractHorse.html", "EntityHorse#getTemper; AbstractHorse#getTemper"),
    t!("AbstractHorse", "handleEating", "boolean handleEating(Player, ItemStack)", "horse_interaction", "Preserve player and stack context, food consumption, healing/age/taming effects and handled result.", "net/minecraft/world/entity/animal/horse/AbstractHorse.html", "AbstractHorse#handleEating"),
    t!("AbstractHorse", "handleEntityEvent", "void handleEntityEvent(byte)", "horse_animation", "Preserve legacy status-byte meaning and client-only particles/animations for each event id.", "net/minecraft/world/entity/animal/horse/AbstractHorse.html", "EntityHorse#handleHealthUpdate; EntityHorse#handleStatusUpdate; AbstractHorse#handleStatusUpdate"),
    t!("AbstractHorse", "handleLeashAtDistance", "boolean handleLeashAtDistance(Entity, float)", "horse_leash", "Preserve leash-holder identity, distance threshold and returned handled/cancellation state.", "net/minecraft/world/entity/animal/horse/AbstractHorse.html", "AbstractHorse#onLeashDistance"),
    t!("AbstractHorse", "handleStartJump", "void handleStartJump(int)", "horse_movement", "Start a charged horse jump using the supplied jump power and preserve charge scaling/eligibility.", "net/minecraft/world/entity/animal/horse/AbstractHorse.html", "EntityHorse#setJumpPower; AbstractHorse#setJumpPower"),
    t!("AbstractHorse", "handleStopJump", "void handleStopJump()", "horse_movement", "Stop active rider jump handling and clear stale jump/charge state.", "net/minecraft/world/entity/animal/horse/AbstractHorse.html", "AbstractHorse#handleStopJump"),
    t!("AbstractHorse", "isEating", "boolean isEating()", "horse_behavior", "Read synchronized eating state, not merely whether food is held.", "net/minecraft/world/entity/animal/horse/AbstractHorse.html", "EntityHorse#isEatingHaystack; AbstractHorse#isEatingHaystack"),
    t!("AbstractHorse", "isFood", "boolean isFood(ItemStack)", "horse_breeding", "Check horse-specific food eligibility and preserve subtype differences.", "net/minecraft/world/entity/animal/horse/AbstractHorse.html", "EntityHorse#isBreedingItem; AbstractHorse#isBreedingItem"),
    t!("AbstractHorse", "isJumping", "boolean isJumping()", "horse_movement", "Read synchronized jumping state separately from jump readiness and charge.", "net/minecraft/world/entity/animal/horse/AbstractHorse.html", "EntityHorse#isHorseJumping; AbstractHorse#isHorseJumping"),
    t!("AbstractHorse", "isSaddled", "boolean isSaddled()", "horse_equipment", "Read the actual saddle equipment state.", "net/minecraft/world/entity/animal/horse/AbstractHorse.html", "EntityHorse#isHorseSaddled; AbstractHorse#isHorseSaddled"),
    t!("AbstractHorse", "isStanding", "boolean isStanding()", "horse_behavior", "Read rearing/standing state independently from immobility or breeding.", "net/minecraft/world/entity/animal/horse/AbstractHorse.html", "EntityHorse#isRearing; AbstractHorse#isRearing"),
    t!("AbstractHorse", "isTamed", "boolean isTamed()", "horse_taming", "Read tame state independently of owner UUID presence and current temper.", "net/minecraft/world/entity/animal/horse/AbstractHorse.html", "EntityHorse#isTame; AbstractHorse#isTame"),
    t!("AbstractHorse", "makeMad", "void makeMad()", "horse_taming", "Preserve angry/untamed state transition and associated taming behavior.", "net/minecraft/world/entity/animal/horse/AbstractHorse.html", "AbstractHorse#makeMad"),
    t!("AbstractHorse", "mobInteract", "InteractionResult mobInteract(Player, InteractionHand)", "horse_interaction", "Translate legacy interaction result ordering and preserve hand-specific saddle, food, mount and inventory precedence.", "net/minecraft/world/entity/animal/horse/AbstractHorse.html", "EntityHorse#interact; EntityHorse#processInteract"),
    t!("AbstractHorse", "modifyTemper", "int modifyTemper(int)", "horse_taming", "Apply temper change and preserve the clamped resulting value used by taming probability.", "net/minecraft/world/entity/animal/horse/AbstractHorse.html", "EntityHorse#increaseTemper; AbstractHorse#increaseTemper"),
    t!("AbstractHorse", "openCustomInventoryScreen", "void openCustomInventoryScreen(Player)", "horse_inventory", "Open the horse menu for the requesting player and preserve menu/container synchronization.", "net/minecraft/world/entity/animal/horse/AbstractHorse.html", "EntityHorse#openGUI; AbstractHorse#openGUI"),
    t!("AbstractHorse", "playGallopSound", "void playGallopSound(SoundType)", "horse_audio", "Select gallop sound from contacted block sound type and preserve cadence/volume.", "net/minecraft/world/entity/animal/horse/AbstractHorse.html", "EntityHorse#playGallopSound; AbstractHorse#playGallopSound"),
    t!("AbstractHorse", "playStepSound", "void playStepSound(BlockPos, BlockState)", "horse_audio", "Use actual supporting block state and preserve server/client sound behavior.", "net/minecraft/world/entity/animal/horse/AbstractHorse.html", "EntityHorse#playStepSound; AbstractHorse#playStepSound"),
    t!("AbstractHorse", "setBred", "void setBred(boolean)", "horse_breeding", "Set bred state while preserving parent age and offspring lifecycle transitions.", "net/minecraft/world/entity/animal/horse/AbstractHorse.html", "EntityHorse#setHasReproduced; AbstractHorse#setBreeding"),
    t!("AbstractHorse", "setEating", "void setEating(boolean)", "horse_behavior", "Set synchronized eating state and preserve animation/status updates.", "net/minecraft/world/entity/animal/horse/AbstractHorse.html", "EntityHorse#setEating; EntityHorse#setEatingHaystack; AbstractHorse#setEatingHaystack"),
    t!("AbstractHorse", "setFlag", "void setFlag(int, boolean)", "horse_entity_data", "Write a horse-specific packed flag and preserve the legacy bit-index meaning/synchronization.", "net/minecraft/world/entity/animal/horse/AbstractHorse.html", "AbstractHorse#setHorseWatchableBoolean"),
    t!("AbstractHorse", "setIsJumping", "void setIsJumping(boolean)", "horse_movement", "Set synchronized jump state while preserving rider jump sequencing.", "net/minecraft/world/entity/animal/horse/AbstractHorse.html", "EntityHorse#setHorseJumping; AbstractHorse#setHorseJumping"),
    t!("AbstractHorse", "setOffspringAttributes", "void setOffspringAttributes(AgeableMob, AbstractHorse)", "horse_breeding", "Initialize child attributes from both parents and retain legacy inheritance/randomization rules.", "net/minecraft/world/entity/animal/horse/AbstractHorse.html", "AbstractHorse#setOffspringAttributes"),
    t!("AbstractHorse", "setOwnerUUID", "void setOwnerUUID(UUID)", "horse_ownership", "Set owner UUID while preserving tame-state and ownership synchronization.", "net/minecraft/world/entity/animal/horse/AbstractHorse.html", "EntityHorse#setOwnerId; AbstractHorse#setOwnerUniqueId"),
    t!("AbstractHorse", "setStanding", "void setStanding(boolean)", "horse_behavior", "Set synchronized standing/rearing flag and retain animation/AI side effects.", "net/minecraft/world/entity/animal/horse/AbstractHorse.html", "EntityHorse#setRearing; AbstractHorse#setRearing"),
    t!("AbstractHorse", "setTamed", "void setTamed(boolean)", "horse_taming", "Change tame state while preserving owner, attributes and synchronization side effects.", "net/minecraft/world/entity/animal/horse/AbstractHorse.html", "EntityHorse#setHorseTamed; AbstractHorse#setHorseTamed"),
    t!("AbstractHorse", "setTemper", "void setTemper(int)", "horse_taming", "Set temper with source bounds and taming-state semantics.", "net/minecraft/world/entity/animal/horse/AbstractHorse.html", "EntityHorse#setTemper; AbstractHorse#setTemper"),
    t!("AbstractHorse", "tameWithName", "boolean tameWithName(Player)", "horse_taming", "Perform tame/ownership transition with player context and preserve success result.", "net/minecraft/world/entity/animal/horse/AbstractHorse.html", "EntityHorse#setTamedBy; AbstractHorse#setTamedBy"),
    t!("AbstractHorse", "followMommy", "void followMommy()", "horse_ai", "Preserve juvenile parent-follow target selection and behavior.", "net/minecraft/world/entity/animal/horse/AbstractHorse.html", "AbstractHorse#followMother"),
    t!("AbstractHorse", "createInventory", "void createInventory()", "horse_inventory", "Create correct base inventory and subtype-specific chest/armor slots.", "net/minecraft/world/entity/animal/horse/AbstractHorse.html", "AbstractHorse#initHorseChest"),
    t!("AbstractHorse", "getControllingPassenger", "LivingEntity getControllingPassenger()", "horse_movement", "Return the passenger that actually controls this horse, not simply the first passenger.", "net/minecraft/world/entity/animal/horse/AbstractHorse.html", "AbstractHorse#canBeSteered"),
    t!("AbstractHorse", "equipBodyArmor", "void equipBodyArmor(Player, ItemStack)", "horse_equipment", "Equip supplied body armor with player context and preserve slot validation, sound and synchronization.", "net/minecraft/world/entity/animal/horse/AbstractHorse.html", "EntityHorse#setHorseArmorStack; AbstractHorse#setHorseArmorStack"),
    t!("AbstractChestedHorse", "hasChest", "boolean hasChest()", "horse_inventory", "Read whether this chested-horse subtype has a chest; unsupported horse types are distinct from an empty chest.", "net/minecraft/world/entity/animal/horse/AbstractChestedHorse.html", "EntityHorse#isChested"),
    t!("AbstractChestedHorse", "setChest", "void setChest(boolean)", "horse_inventory", "Preserve chest inventory resizing, synced flag and chest equip sound.", "net/minecraft/world/entity/animal/horse/AbstractChestedHorse.html", "EntityHorse#setChested"),
    t!("Saddleable", "isSaddleable", "boolean isSaddleable()", "horse_equipment", "Check whether saddle can be applied in the entity's current state, not whether it is already equipped.", "net/minecraft/world/entity/Saddleable.html", "AbstractHorse#canBeSaddled"),
    t!("Saddleable", "isSaddled", "boolean isSaddled()", "horse_equipment", "Read saddle state independently from whether the entity currently has a controlling passenger.", "net/minecraft/world/entity/Saddleable.html", "EntityHorse#isHorseSaddled; AbstractHorse#isHorseSaddled"),
    t!("Saddleable", "equipSaddle", "void equipSaddle(ItemStack, SoundSource)", "horse_equipment", "Equip the supplied saddle stack and preserve sound category, consumption and equipment synchronization.", "net/minecraft/world/entity/Saddleable.html", "EntityHorse#setHorseSaddled; AbstractHorse#setHorseSaddled"),
    t!("Mob", "getAmbientSound", "SoundEvent getAmbientSound()", "audio", "Return subtype-selected ambient SoundEvent; preserve sound interval and logical-side behavior.", "net/minecraft/world/entity/Mob.html", "EntityHorse#getLivingSound; EntityHorse#getAmbientSound; AbstractHorse#getAmbientSound"),
    t!("Mob", "getAmbientSoundInterval", "int getAmbientSoundInterval()", "audio", "Return ambient sound interval in ticks and preserve randomized/state-dependent cadence.", "net/minecraft/world/entity/Mob.html", "EntityHorse#getTalkInterval; AbstractHorse#getTalkInterval; EntityAnimal#getTalkInterval"),
    t!("Mob", "getMaxSpawnClusterSize", "int getMaxSpawnClusterSize()", "spawning", "Return group-size cap without dropping independent biome/world spawn-list checks.", "net/minecraft/world/entity/Mob.html", "EntityHorse#getMaxSpawnedInChunk; AbstractHorse#getMaxSpawnedInChunk"),
    t!("Mob", "canBeLeashed", "boolean canBeLeashed()", "horse_leash", "Check base leash eligibility; preserve player-specific permission logic separately.", "net/minecraft/world/entity/Mob.html", "AbstractHorse#canBeLeashedTo"),
    t!("Mob", "isBodyArmorItem", "boolean isBodyArmorItem(ItemStack)", "horse_equipment", "Check item eligibility for body armor, not whether armor is already equipped.", "net/minecraft/world/entity/Mob.html", "EntityHorse#isArmorItem; EntityHorse#isArmor; AbstractHorse#isArmor"),
    t!("Mob", "isWearingBodyArmor", "boolean isWearingBodyArmor()", "horse_equipment", "Read equipped body armor state separately from armor-item eligibility.", "net/minecraft/world/entity/Mob.html", "EntityHorse#wearsArmor; AbstractHorse#wearsArmor"),
    t!("Mob", "setBodyArmorItem", "void setBodyArmorItem(ItemStack)", "horse_equipment", "Set body armor slot while preserving item validation and equipment-change synchronization.", "net/minecraft/world/entity/Mob.html", "EntityHorse#setHorseArmorStack; AbstractHorse#setHorseArmorStack"),
    t!("Animal", "isInLove", "boolean isInLove()", "horse_breeding", "Read active love timer separately from pair compatibility and food eligibility.", "net/minecraft/world/entity/animal/Animal.html", "EntityHorse#isBreeding; AbstractHorse#isBreeding; EntityAnimal#isInLove"),
    t!("Animal", "setInLove", "void setInLove(Player)", "breeding", "Preserve the player cause for breeding and convert EntityPlayerMP to ServerPlayer where available; keep state mutation server-side.", "net/minecraft/world/entity/animal/Animal.html", "EntityAnimal#setInLove"),
    t!("Animal", "resetLove", "void resetLove()", "breeding", "Clear love state and breeding cause; preserve server synchronization and the post-breeding reset sequence.", "net/minecraft/world/entity/animal/Animal.html", "EntityAnimal#resetInLove"),
    t!("Animal", "getLoveCause", "ServerPlayer getLoveCause()", "breeding", "Resolve the breeding player as a ServerPlayer; the old EntityPlayerMP result cannot be populated on a client, so preserve nullable/side-aware behavior.", "net/minecraft/world/entity/animal/Animal.html", "EntityAnimal#getLoveCause"),
    t!("Animal", "getBaseExperienceReward", "int getBaseExperienceReward()", "combat", "Port species-specific base XP reward; the modern hook has no EntityPlayer parameter, so killer-dependent reward logic needs contextual handling.", "net/minecraft/world/entity/animal/Animal.html", "EntityAnimal#getExperiencePoints"),
    t!("Animal", "aiStep", "void aiStep()", "entity_ai", "Port animal per-tick behavior to its AI step, preserving server/client branching, love timer and parent/offspring behavior.", "net/minecraft/world/entity/animal/Animal.html", "EntityAnimal#onLivingUpdate"),
    t!("Animal", "customServerAiStep", "void customServerAiStep()", "entity_ai", "Port server-only animal AI updates; do not move client animations or synchronized-data updates into this server-only hook.", "net/minecraft/world/entity/animal/Animal.html", "EntityAnimal#updateAITasks"),
    t!("Animal", "handleEntityEvent", "void handleEntityEvent(byte)", "entity_animation", "Translate entity status packets while preserving status byte and client-side particle/sound response.", "net/minecraft/world/entity/animal/Animal.html", "EntityAnimal#handleStatusUpdate"),
    t!("Animal", "usePlayerItem", "void usePlayerItem(Player, InteractionHand, ItemStack)", "animal_interaction", "Adapt held-stack consumption to the hand-aware hook; preserve creative-mode non-consumption and item remainder behavior.", "net/minecraft/world/entity/animal/Animal.html", "EntityAnimal#consumeItemFromStack"),
    t!("LivingEntity", "getJumpPower", "float getJumpPower()", "horse_movement", "Protected hook: use the correct horse jump attribute and preserve jump-boost/charge scaling.", "net/minecraft/world/entity/LivingEntity.html", "EntityHorse#getHorseJumpStrength; AbstractHorse#getHorseJumpStrength"),
    t!("LivingEntity", "getScale", "float getScale()", "entity_attributes", "Return age/pose-adjusted scale; preserve source horse size calculations and do not apply legacy scaling twice.", "net/minecraft/world/entity/LivingEntity.html", "EntityHorse#getHorseSize; AbstractHorse#getHorseSize"),
    t!("LivingEntity", "getAttributeValue", "double getAttributeValue(Holder<Attribute>)", "entity_attributes", "Read the specific registered attribute and preserve parent-derived/randomized modifiers.", "net/minecraft/world/entity/LivingEntity.html", "AbstractHorse#getModifiedJumpStrength; AbstractHorse#getModifiedMaxHealth; AbstractHorse#getModifiedMovementSpeed"),
    t!("LivingEntity", "getSoundVolume", "float getSoundVolume()", "audio", "Protected hook: preserve subtype/age-adjusted sound volume rather than a global constant.", "net/minecraft/world/entity/LivingEntity.html", "EntityHorse#getSoundVolume; AbstractHorse#getSoundVolume"),
    t!("LivingEntity", "isImmobile", "boolean isImmobile()", "entity_movement", "Protected hook: preserve source override visibility and standing, taming, passenger and AI movement restrictions.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#isMovementBlocked; EntityHorse#isMovementBlocked; AbstractHorse#isMovementBlocked"),
    t!("LivingEntity", "die", "void die(DamageSource)", "combat", "Preserve final DamageSource, drops, score, owner and death-event side effects.", "net/minecraft/world/entity/LivingEntity.html", "EntityLivingBase#onDeath; EntityHorse#onDeath; AbstractHorse#onDeath"),
    t!("Entity", "startRiding", "boolean startRiding(Entity)", "horse_interaction", "Preserve passenger capacity, ordering, mounting cooldown and interaction cancellation.", "net/minecraft/world/entity/Entity.html", "AbstractHorse#mountTo; Entity#startRiding"),
    t!("Entity", "positionRider", "void positionRider(Entity)", "horse_movement", "Update passenger position at the vehicle attachment point and preserve rider offsets/orientation.", "net/minecraft/world/entity/Entity.html", "EntityHorse#updateRiderPosition; AbstractHorse#updatePassenger"),
    // Armor stand pose/equipment and boat movement/passenger APIs.
    t!("ArmorStand", "attackable", "boolean attackable()", "armor_stand", "Preserve whether this stand may be attacked separately from pickable/collision state.", "net/minecraft/world/entity/decoration/ArmorStand.html", "EntityArmorStand#attackable"),
    t!("ArmorStand", "canTakeItem", "boolean canTakeItem(ItemStack)", "armor_stand_equipment", "Validate whether this stand accepts the offered equipment stack and preserve slot/item restrictions.", "net/minecraft/world/entity/decoration/ArmorStand.html", ""),
    t!("ArmorStand", "defineSynchedData", "void defineSynchedData(SynchedEntityData.Builder)", "entity_data", "Register pose and client-flag accessors with matching defaults and bit positions.", "net/minecraft/world/entity/decoration/ArmorStand.html", "EntityArmorStand#entityInit"),
    t!("ArmorStand", "doPush", "void doPush(Entity)", "entity_collision", "Handle one push interaction against the stand while preserving marker/collision rules.", "net/minecraft/world/entity/decoration/ArmorStand.html", "EntityArmorStand#collideWithEntity"),
    t!("ArmorStand", "getArmorSlots", "Iterable<ItemStack> getArmorSlots()", "armor_stand_equipment", "Iterate armor slots in EquipmentSlot order rather than legacy numeric indices.", "net/minecraft/world/entity/decoration/ArmorStand.html", "EntityArmorStand#getArmorInventoryList"),
    t!("ArmorStand", "getBodyPose", "Rotations getBodyPose()", "armor_stand_pose", "Read full pitch/yaw/roll rotation rather than reducing the pose to one yaw.", "net/minecraft/world/entity/decoration/ArmorStand.html", "EntityArmorStand#getBodyRotation"),
    t!("ArmorStand", "getDeathSound", "SoundEvent getDeathSound()", "audio", "Return the registered death SoundEvent for stand destruction.", "net/minecraft/world/entity/decoration/ArmorStand.html", "EntityArmorStand#getDeathSound"),
    t!("ArmorStand", "getFallSounds", "LivingEntity.Fallsounds getFallSounds()", "audio", "Return the modern fall sound set; reconstruct individual legacy fall branches where needed.", "net/minecraft/world/entity/decoration/ArmorStand.html", "EntityArmorStand#getFallSound"),
    t!("ArmorStand", "getHandSlots", "Iterable<ItemStack> getHandSlots()", "armor_stand_equipment", "Iterate hand equipment separately from armor slots and preserve main/offhand order.", "net/minecraft/world/entity/decoration/ArmorStand.html", "EntityArmorStand#getHeldEquipment"),
    t!("ArmorStand", "getHeadPose", "Rotations getHeadPose()", "armor_stand_pose", "Read complete head rotation and preserve all three components.", "net/minecraft/world/entity/decoration/ArmorStand.html", "EntityArmorStand#getHeadRotation"),
    t!("ArmorStand", "getHurtSound", "SoundEvent getHurtSound(DamageSource)", "audio", "Preserve DamageSource-sensitive sound selection where legacy subclasses distinguish hurt causes.", "net/minecraft/world/entity/decoration/ArmorStand.html", "EntityArmorStand#getHurtSound"),
    t!("ArmorStand", "getLeftArmPose", "Rotations getLeftArmPose()", "armor_stand_pose", "Read complete left-arm pose rotation.", "net/minecraft/world/entity/decoration/ArmorStand.html", "EntityArmorStand#getLeftArmRotation"),
    t!("ArmorStand", "getLeftLegPose", "Rotations getLeftLegPose()", "armor_stand_pose", "Read complete left-leg pose rotation.", "net/minecraft/world/entity/decoration/ArmorStand.html", "EntityArmorStand#getLeftLegRotation"),
    t!("ArmorStand", "getRightArmPose", "Rotations getRightArmPose()", "armor_stand_pose", "Read complete right-arm pose rotation.", "net/minecraft/world/entity/decoration/ArmorStand.html", "EntityArmorStand#getRightArmRotation"),
    t!("ArmorStand", "getRightLegPose", "Rotations getRightLegPose()", "armor_stand_pose", "Read complete right-leg pose rotation.", "net/minecraft/world/entity/decoration/ArmorStand.html", "EntityArmorStand#getRightLegRotation"),
    t!("ArmorStand", "handleEntityEvent", "void handleEntityEvent(byte)", "armor_stand_events", "Preserve status-byte meanings and client-side break/hit animation effects.", "net/minecraft/world/entity/decoration/ArmorStand.html", "EntityArmorStand#handleStatusUpdate"),
    t!("ArmorStand", "hurt", "boolean hurt(DamageSource, float)", "combat", "Preserve stand-specific damage, invulnerability windows and break/drop thresholds.", "net/minecraft/world/entity/decoration/ArmorStand.html", "EntityArmorStand#attackEntityFrom"),
    t!("ArmorStand", "interactAt", "InteractionResult interactAt(Player, Vec3, InteractionHand)", "armor_stand_interaction", "Translate hit vector/player/hand while preserving equipment swap order and handled result.", "net/minecraft/world/entity/decoration/ArmorStand.html", "EntityArmorStand#interactAt; EntityArmorStand#applyPlayerInteraction"),
    t!("ArmorStand", "isMarker", "boolean isMarker()", "armor_stand_flags", "Read marker mode; it changes dimensions and interaction/render behavior.", "net/minecraft/world/entity/decoration/ArmorStand.html", "EntityArmorStand#hasMarker"),
    t!("ArmorStand", "isNoBasePlate", "boolean isNoBasePlate()", "armor_stand_flags", "Read no-base-plate flag independently from marker and small flags.", "net/minecraft/world/entity/decoration/ArmorStand.html", "EntityArmorStand#hasNoBasePlate"),
    t!("ArmorStand", "isPickable", "boolean isPickable()", "armor_stand_collision", "Preserve selection/picking separately from physical pushability.", "net/minecraft/world/entity/decoration/ArmorStand.html", "EntityArmorStand#canBeCollidedWith"),
    t!("ArmorStand", "isPushable", "boolean isPushable()", "armor_stand_collision", "Preserve physical pushability separately from selection and attack eligibility.", "net/minecraft/world/entity/decoration/ArmorStand.html", "EntityArmorStand#canBePushed"),
    t!("ArmorStand", "isShowArms", "boolean isShowArms()", "armor_stand_flags", "Read synchronized show-arms flag used by rendering and equipment interaction.", "net/minecraft/world/entity/decoration/ArmorStand.html", "EntityArmorStand#getShowArms"),
    t!("ArmorStand", "isSmall", "boolean isSmall()", "armor_stand_dimensions", "Read small-stand state and preserve reduced dimensions and offsets.", "net/minecraft/world/entity/decoration/ArmorStand.html", "EntityArmorStand#isSmall"),
    t!("ArmorStand", "onSyncedDataUpdated", "void onSyncedDataUpdated(EntityDataAccessor<?>)", "entity_data", "Recompute pose/dimensions/render state when a synchronized flag or pose changes.", "net/minecraft/world/entity/decoration/ArmorStand.html", "EntityArmorStand#notifyDataManagerChange"),
    t!("ArmorStand", "pushEntities", "void pushEntities()", "armor_stand_collision", "Process nearby entity push interactions without replacing per-entity doPush behavior.", "net/minecraft/world/entity/decoration/ArmorStand.html", "EntityArmorStand#collideWithNearbyEntities"),
    t!("ArmorStand", "readAdditionalSaveData", "void readAdditionalSaveData(CompoundTag)", "persistence", "Read stand flags, poses and equipment while retaining inherited entity persistence.", "net/minecraft/world/entity/decoration/ArmorStand.html", "EntityArmorStand#readEntityFromNBT"),
    t!("ArmorStand", "setBodyPose", "void setBodyPose(Rotations)", "armor_stand_pose", "Write full body pose and preserve synchronized rotation updates.", "net/minecraft/world/entity/decoration/ArmorStand.html", "EntityArmorStand#setBodyRotation"),
    t!("ArmorStand", "setHeadPose", "void setHeadPose(Rotations)", "armor_stand_pose", "Write full head pose and preserve synchronized rotation updates.", "net/minecraft/world/entity/decoration/ArmorStand.html", "EntityArmorStand#setHeadRotation"),
    t!("ArmorStand", "setInvisible", "void setInvisible(boolean)", "armor_stand_flags", "Change visibility while preserving stand-specific client state/render behavior.", "net/minecraft/world/entity/decoration/ArmorStand.html", "EntityArmorStand#setInvisible"),
    t!("ArmorStand", "setItemSlot", "void setItemSlot(EquipmentSlot, ItemStack)", "armor_stand_equipment", "Set a specific armor/hand slot while preserving validation and equipment synchronization.", "net/minecraft/world/entity/decoration/ArmorStand.html", "EntityArmorStand#setCurrentItemOrArmor; EntityArmorStand#setItemStackToSlot"),
    t!("ArmorStand", "setLeftArmPose", "void setLeftArmPose(Rotations)", "armor_stand_pose", "Write complete left-arm pose and preserve synchronized updates.", "net/minecraft/world/entity/decoration/ArmorStand.html", "EntityArmorStand#setLeftArmRotation"),
    t!("ArmorStand", "setLeftLegPose", "void setLeftLegPose(Rotations)", "armor_stand_pose", "Write complete left-leg pose and preserve synchronized updates.", "net/minecraft/world/entity/decoration/ArmorStand.html", "EntityArmorStand#setLeftLegRotation"),
    t!("ArmorStand", "setNoBasePlate", "void setNoBasePlate(boolean)", "armor_stand_flags", "Write no-base-plate flag independently from marker and small state.", "net/minecraft/world/entity/decoration/ArmorStand.html", "EntityArmorStand#setNoBasePlate"),
    t!("ArmorStand", "setRightArmPose", "void setRightArmPose(Rotations)", "armor_stand_pose", "Write complete right-arm pose and preserve synchronized updates.", "net/minecraft/world/entity/decoration/ArmorStand.html", "EntityArmorStand#setRightArmRotation"),
    t!("ArmorStand", "setRightLegPose", "void setRightLegPose(Rotations)", "armor_stand_pose", "Write complete right-leg pose and preserve synchronized updates.", "net/minecraft/world/entity/decoration/ArmorStand.html", "EntityArmorStand#setRightLegRotation"),
    t!("ArmorStand", "setShowArms", "void setShowArms(boolean)", "armor_stand_flags", "Write synchronized show-arms flag and preserve rendering/equipment interaction.", "net/minecraft/world/entity/decoration/ArmorStand.html", "EntityArmorStand#setShowArms"),
    t!("ArmorStand", "skipAttackInteraction", "boolean skipAttackInteraction(Entity)", "armor_stand_interaction", "Preserve stand-specific suppression of ordinary attack interaction.", "net/minecraft/world/entity/decoration/ArmorStand.html", ""),
    t!("ArmorStand", "thunderHit", "void thunderHit(ServerLevel, LightningBolt)", "armor_stand_events", "Preserve lightning strike side effects and server-side damage/state changes.", "net/minecraft/world/entity/decoration/ArmorStand.html", "EntityArmorStand#onStruckByLightning"),
    t!("ArmorStand", "tick", "void tick()", "armor_stand_lifecycle", "Preserve stand tick ordering, hit cooldown and pose/dimension updates.", "net/minecraft/world/entity/decoration/ArmorStand.html", "EntityArmorStand#onUpdate"),
    t!("ArmorStand", "travel", "void travel(Vec3)", "armor_stand_movement", "Preserve stand-specific no-movement behavior; do not apply ordinary living movement physics blindly.", "net/minecraft/world/entity/decoration/ArmorStand.html", "EntityArmorStand#travel"),
    t!("ArmorStand", "addAdditionalSaveData", "void addAdditionalSaveData(CompoundTag)", "persistence", "Write stand flags, poses and equipment without replacing inherited entity data.", "net/minecraft/world/entity/decoration/ArmorStand.html", "EntityArmorStand#writeEntityToNBT"),
    t!("ArmorStand", "ignoreExplosion", "boolean ignoreExplosion(Explosion)", "combat", "Preserve stand-specific explosion immunity separately from general damage-source immunity.", "net/minecraft/world/entity/decoration/ArmorStand.html", "EntityArmorStand#isImmuneToExplosions"),
    t!("ArmorStand", "shouldRenderAtSqrDistance", "boolean shouldRenderAtSqrDistance(double)", "rendering", "Preserve source distance threshold while adapting squared-distance units.", "net/minecraft/world/entity/decoration/ArmorStand.html", "EntityArmorStand#isInRangeToRenderDist"),
    t!("LivingEntity", "getMainArm", "HumanoidArm getMainArm()", "armor_stand_equipment", "Return primary hand as HumanoidArm; translate EnumHandSide without swapping hand stacks.", "net/minecraft/world/entity/LivingEntity.html", "EntityArmorStand#getPrimaryHand; EntityLivingBase#getPrimaryHand; EntityLiving#getPrimaryHand"),
    t!("Boat", "animateHurt", "void animateHurt(float)", "vehicle_animation", "Trigger boat hurt animation using direction supplied by the damage packet.", "net/minecraft/world/entity/vehicle/Boat.html", "EntityBoat#performHurtAnimation"),
    t!("Boat", "canAddPassenger", "boolean canAddPassenger(Entity)", "vehicle_passengers", "Check passenger capacity for a specific entity and preserve legacy passenger-count restrictions.", "net/minecraft/world/entity/vehicle/Boat.html", "EntityBoat#canFitPassenger"),
    t!("Boat", "canBeCollidedWith", "boolean canBeCollidedWith()", "vehicle_collision", "Preserve boat collision eligibility separately from pushability.", "net/minecraft/world/entity/vehicle/Boat.html", "EntityBoat#canBeCollidedWith"),
    t!("Boat", "canCollideWith", "boolean canCollideWith(Entity)", "vehicle_collision", "Check pairwise boat/entity collision eligibility and preserve passenger filtering.", "net/minecraft/world/entity/vehicle/Boat.html", "EntityBoat#canCollideWith"),
    t!("Boat", "checkFallDamage", "void checkFallDamage(double, boolean, BlockState, BlockPos)", "vehicle_physics", "Apply boat landing/fall state using actual block state and ground contact.", "net/minecraft/world/entity/vehicle/Boat.html", "EntityBoat#updateFallState"),
    t!("Boat", "defineSynchedData", "void defineSynchedData(SynchedEntityData.Builder)", "entity_data", "Register boat type, paddle and bubble synchronized data with matching defaults.", "net/minecraft/world/entity/vehicle/Boat.html", "EntityBoat#entityInit"),
    t!("Boat", "getControllingPassenger", "LivingEntity getControllingPassenger()", "vehicle_passengers", "Return passenger that controls boat input, not just the first passenger.", "net/minecraft/world/entity/vehicle/Boat.html", "EntityBoat#getControllingPassenger"),
    t!("Boat", "getDropItem", "Item getDropItem()", "vehicle_drops", "Return correct boat item for the current wood/type variant.", "net/minecraft/world/entity/vehicle/Boat.html", "EntityBoat#getItemBoat"),
    t!("Boat", "getGroundFriction", "float getGroundFriction()", "vehicle_physics", "Read ground friction for boat movement and preserve the source glide coefficient.", "net/minecraft/world/entity/vehicle/Boat.html", "EntityBoat#getBoatGlide"),
    t!("Boat", "getPaddleSound", "SoundEvent getPaddleSound()", "vehicle_audio", "Return registered paddle sound while retaining side-dependent sound selection.", "net/minecraft/world/entity/vehicle/Boat.html", "EntityBoat#getPaddleSound"),
    t!("Boat", "getPaddleState", "boolean getPaddleState(int)", "vehicle_input", "Read left/right synchronized paddle state using correct side index.", "net/minecraft/world/entity/vehicle/Boat.html", "EntityBoat#getPaddleState"),
    t!("Boat", "getRowingTime", "float getRowingTime(int, float)", "vehicle_animation", "Return paddle animation timing for side and supplied limb swing.", "net/minecraft/world/entity/vehicle/Boat.html", "EntityBoat#getRowingTime"),
    t!("Boat", "getSinglePassengerXOffset", "float getSinglePassengerXOffset()", "vehicle_passengers", "Return single-passenger horizontal attachment offset, not full legacy mounted Y offset.", "net/minecraft/world/entity/vehicle/Boat.html", "EntityBoat#getMountedYOffset"),
    t!("Boat", "getVariant", "Boat.Type getVariant()", "vehicle_variant", "Read wood/type variant and preserve all legacy boat material IDs.", "net/minecraft/world/entity/vehicle/Boat.html", "EntityBoat#getBoatType"),
    t!("Boat", "getWaterLevelAbove", "float getWaterLevelAbove()", "vehicle_physics", "Return current water surface level for flotation and steering calculations.", "net/minecraft/world/entity/vehicle/Boat.html", "EntityBoat#getWaterLevelAbove"),
    t!("Boat", "hasEnoughSpaceFor", "boolean hasEnoughSpaceFor(Entity)", "vehicle_passengers", "Check passenger space using entity dimensions and boat passenger rules.", "net/minecraft/world/entity/vehicle/Boat.html", "EntityBoat#canFitPassenger"),
    t!("Boat", "interact", "InteractionResult interact(Player, InteractionHand)", "vehicle_interaction", "Translate legacy result and preserve boat mounting hand/sneak behavior.", "net/minecraft/world/entity/vehicle/Boat.html", "EntityBoat#interactFirst; EntityBoat#processInitialInteract"),
    t!("Boat", "lerpTo", "void lerpTo(double, double, double, float, float, int)", "vehicle_networking", "Interpolate network position/rotation and preserve legacy empty-boat/client interpolation state.", "net/minecraft/world/entity/vehicle/Boat.html", "EntityBoat#setPositionAndRotation2; EntityBoat#setPositionAndRotationDirect; EntityBoat#setIsBoatEmpty"),
    t!("Boat", "onPassengerTurned", "void onPassengerTurned(Entity)", "vehicle_passengers", "Apply boat orientation to passenger and preserve yaw/pitch update ordering.", "net/minecraft/world/entity/vehicle/Boat.html", "EntityBoat#applyOrientationToEntity; EntityBoat#applyYawToEntity"),
    t!("Boat", "positionRider", "void positionRider(Entity, Entity.MoveFunction)", "vehicle_passengers", "Position passenger through modern move callback and preserve custom rider offsets.", "net/minecraft/world/entity/vehicle/Boat.html", "EntityBoat#updateRiderPosition; EntityBoat#updatePassenger"),
    t!("Boat", "readAdditionalSaveData", "void readAdditionalSaveData(CompoundTag)", "persistence", "Read boat type and custom state without replacing inherited entity serialization.", "net/minecraft/world/entity/vehicle/Boat.html", "EntityBoat#readEntityFromNBT"),
    t!("Boat", "setInput", "void setInput(boolean, boolean, boolean, boolean)", "vehicle_input", "Set left/right/up/down input flags and preserve input-to-paddle mapping.", "net/minecraft/world/entity/vehicle/Boat.html", "EntityBoat#updateInputs"),
    t!("Boat", "setPaddleState", "void setPaddleState(boolean, boolean)", "vehicle_input", "Set both synchronized paddle flags and preserve client/server propagation.", "net/minecraft/world/entity/vehicle/Boat.html", "EntityBoat#setPaddleState"),
    t!("Boat", "setVariant", "void setVariant(Boat.Type)", "vehicle_variant", "Set wood/type variant and preserve item/drop/render identity.", "net/minecraft/world/entity/vehicle/Boat.html", "EntityBoat#setBoatType"),
    t!("Boat", "tick", "void tick()", "vehicle_lifecycle", "Preserve boat status/float/input/paddle tick ordering and client interpolation.", "net/minecraft/world/entity/vehicle/Boat.html", "EntityBoat#onUpdate"),
    t!("Boat", "addAdditionalSaveData", "void addAdditionalSaveData(CompoundTag)", "persistence", "Write boat type and persistent fields while preserving inherited vehicle/entity data.", "net/minecraft/world/entity/vehicle/Boat.html", "EntityBoat#writeEntityToNBT"),
    t!("Boat", "push", "void push(Entity)", "vehicle_collision", "Apply boat/entity collision impulse while preserving passenger and boat-specific exclusions.", "net/minecraft/world/entity/vehicle/Boat.html", "EntityBoat#applyEntityCollision"),
    // Entity passenger attachment and piston reaction helpers.
    t!("Entity", "getPassengerRidingPosition", "Vec3 getPassengerRidingPosition(Entity)", "vehicle_passengers", "Compute the final passenger world position from the vehicle attachment point and passenger dimensions; replaces scalar legacy mount offsets only with a positional adapter.", "net/minecraft/world/entity/Entity.html", "EntityBoat#getMountedYOffset"),
    t!("Entity", "getPistonPushReaction", "PushReaction getPistonPushReaction()", "entity_physics", "Return the modern piston push reaction; translate legacy enum values without conflating them with collision or pickability.", "net/minecraft/world/entity/Entity.html", "EntityArmorStand#getPushReaction"),
    // Legacy block-access, block-state container and render registration contracts.
    t!("BlockGetter", "getBlockState", "BlockState getBlockState(BlockPos)", "block_access", "Read the block state without requiring a full Level; preserve nullable/loaded-region behavior in the surrounding adapter.", "net/minecraft/world/level/BlockGetter.html", "IBlockAccess#getBlockState"),
    t!("BlockGetter", "getBlockEntity", "BlockEntity getBlockEntity(BlockPos)", "block_access", "Read a nullable block entity at a position without forcing chunk loads.", "net/minecraft/world/level/BlockGetter.html", "IBlockAccess#getTileEntity"),
    t!("LevelReader", "getBiome", "Holder<Biome> getBiome(BlockPos)", "world_environment", "Biome access is registry-backed and returns a Holder; preserve the holder when passing biome references across APIs.", "net/minecraft/world/level/LevelReader.html", "IBlockAccess#getBiome; BiomeProvider#getBiome; WorldChunkManager#getBiomeGenAt; WorldChunkManager#getBiomeGenerator"),
    t!("SignalGetter", "getDirectSignal", "int getDirectSignal(BlockPos, Direction)", "redstone", "Read the direct strong signal emitted from a position and direction; preserve the API's direction convention.", "net/minecraft/world/level/SignalGetter.html", "IBlockAccess#getStrongPower"),
    t!("BlockAndTintGetter", "getBrightness", "int getBrightness(LightLayer, BlockPos)", "lighting", "Read the requested block or sky light channel independently before packing a legacy combined-light value.", "net/minecraft/world/level/BlockAndTintGetter.html", "IBlockAccess#getCombinedLight"),
    t!("LightTexture", "pack", "int pack(int blockLight, int skyLight)", "lighting", "Pack block and sky light channels using the renderer's packed-light encoding; do not swap the channel order.", "net/minecraft/client/renderer/LightTexture.html", "IBlockAccess#getCombinedLight"),
    t!("BlockBehaviour.BlockStateBase", "isAir", "boolean isAir()", "block_state", "Tests the state's air flag only; it is distinct from replaceability and empty collision geometry.", "net/minecraft/world/level/block/state/BlockBehaviour.BlockStateBase.html", "IBlockAccess#isAirBlock"),
    t!("BlockBehaviour.BlockStateBase", "getBlock", "Block getBlock()", "block_state", "Return the owning registered block for a concrete state.", "net/minecraft/world/level/block/state/BlockBehaviour.BlockStateBase.html", "IBlockState#getBlock"),
    t!("StateHolder", "getValue", "<T extends Comparable<T>> T getValue(Property<T>)", "block_state", "Read a typed property value; convert the legacy IProperty instance to the corresponding Property without losing its generic value type.", "net/minecraft/world/level/block/state/StateHolder.html", "IBlockState#getValue"),
    t!("StateHolder", "setValue", "<T extends Comparable<T>, V extends T> S setValue(Property<T>, V)", "block_state", "Return the new immutable state produced by assigning the property value.", "net/minecraft/world/level/block/state/StateHolder.html", "IBlockState#withProperty"),
    t!("StateHolder", "cycle", "<T extends Comparable<T>> S cycle(Property<T>)", "block_state", "Cycle to the next legal value for the property using the declared property order.", "net/minecraft/world/level/block/state/StateHolder.html", "IBlockState#cycleProperty"),
    t!("StateHolder", "getProperties", "Collection<Property<?>> getProperties()", "block_state", "Return the declared property schema for this state definition, not the values currently stored in a state.", "net/minecraft/world/level/block/state/StateHolder.html", "IBlockState#getPropertyKeys"),
    t!("BlockBehaviour.BlockStateBase", "isCollisionShapeFullBlock", "boolean isCollisionShapeFullBlock(BlockGetter, BlockPos)", "block_shape", "Evaluate the collision shape as a full block using the relevant world and position context.", "net/minecraft/world/level/block/state/BlockBehaviour.BlockStateBase.html", "IBlockState#isFullBlock; IBlockState#isFullCube"),
    t!("BlockBehaviour.BlockStateBase", "getCollisionShape", "VoxelShape getCollisionShape(BlockGetter, BlockPos)", "block_shape", "Retrieve the entity collision shape; convert legacy AxisAlignedBB results only at the boundary and preserve contextual shape behavior.", "net/minecraft/world/level/block/state/BlockBehaviour.BlockStateBase.html", "IBlockState#getCollisionBoundingBox"),
    t!("BlockBehaviour.BlockStateBase", "getShape", "VoxelShape getShape(BlockGetter, BlockPos)", "block_shape", "Retrieve the outline/selection shape, not the entity collision shape; convert legacy AABB-based callers explicitly.", "net/minecraft/world/level/block/state/BlockBehaviour.BlockStateBase.html", "IBlockState#getBoundingBox"),
    t!("BlockBehaviour.BlockStateBase", "getDestroySpeed", "float getDestroySpeed(BlockGetter, BlockPos)", "block_properties", "Return state hardness/speed at the specified location; player-relative mining progress is a separate query.", "net/minecraft/world/level/block/state/BlockBehaviour.BlockStateBase.html", "IBlockState#getBlockHardness; Block#getBlockHardness"),
    t!("IBlockStateExtension", "getLightEmission", "int getLightEmission(BlockGetter, BlockPos)", "block_properties", "Return the state-dependent emitted light at the position; this Forge extension replaces the deprecated context-free accessor.", "net/neoforged/neoforge/common/extensions/IBlockStateExtension.html", "IBlockState#getLightValue"),
    t!("BlockBehaviour.BlockStateBase", "getMapColor", "MapColor getMapColor(BlockGetter, BlockPos)", "block_rendering", "Preserve position-sensitive map color selection and do not substitute an item tint handler.", "net/minecraft/world/level/block/state/BlockBehaviour.BlockStateBase.html", "IBlockState#getMapColor"),
    t!("BlockBehaviour.BlockStateBase", "rotate", "BlockState rotate(Rotation)", "block_state", "Apply the state rotation while preserving directional property updates; NeoForge also exposes a world-aware extension when position context is required.", "net/minecraft/world/level/block/state/BlockBehaviour.BlockStateBase.html", "IBlockState#rotate"),
    t!("BlockBehaviour.BlockStateBase", "mirror", "BlockState mirror(Mirror)", "block_state", "Apply the mirror transform to directional state properties and return the resulting immutable state.", "net/minecraft/world/level/block/state/BlockBehaviour.BlockStateBase.html", "IBlockState#withMirror"),
    t!("StateDefinition", "any", "S any()", "block_state", "Return the first generated state in the finite state definition; this is distinct from a block's configured default state.", "net/minecraft/world/level/block/state/StateDefinition.html", "BlockStateContainer#getBaseState"),
    t!("StateDefinition", "getPossibleStates", "ImmutableList<S> getPossibleStates()", "block_state", "Enumerate every legal precomputed state in the definition. Legacy metadata requires an explicit property/bitfield encoder and decoder; never assume metadata equals a state-list index.", "net/minecraft/world/level/block/state/StateDefinition.html", "BlockStateContainer#getValidStates; Block#getStateFromMeta; Block#getMetaFromState"),
    t!("StateDefinition", "getProperties", "Collection<Property<?>> getProperties()", "block_state", "Return the state's property definitions, not a particular state's values.", "net/minecraft/world/level/block/state/StateDefinition.html", "BlockStateContainer#getProperties"),
    t!("StateDefinition", "getProperty", "Property<?> getProperty(String)", "block_state", "Look up a declared property by its registered name and preserve null for unknown names.", "net/minecraft/world/level/block/state/StateDefinition.html", "BlockStateContainer#getProperty"),
    t!("StateDefinition", "getOwner", "O getOwner()", "block_state", "Return the block or other owner whose legal state space is represented by this definition.", "net/minecraft/world/level/block/state/StateDefinition.html", "BlockStateContainer#getBlock"),
    t!("Block", "defaultBlockState", "BlockState defaultBlockState()", "block_state", "Return the owning block's configured default state, preserving any state values registered during block construction.", "net/minecraft/world/level/block/Block.html", "Block#getDefaultState"),
    t!("Block", "registerDefaultState", "void registerDefaultState(BlockState)", "block_state", "Set the block's configured default state during initialization after the state definition has been created.", "net/minecraft/world/level/block/Block.html", "Block#setDefaultState"),
    t!("Block", "getStateDefinition", "StateDefinition<Block, BlockState> getStateDefinition()", "block_state", "Return the block's declared state definition; do not confuse it with the current state instance.", "net/minecraft/world/level/block/Block.html", "IBlockState#getBlockState"),
    t!("RegisterColorHandlersEvent.Item", "register", "void register(ItemColor, ItemLike...)", "rendering", "Register item stack tint providers on the logical client through the mod-specific event bus.", "net/neoforged/neoforge/client/event/RegisterColorHandlersEvent.Item.html", "ItemColors#registerItemColorHandler"),
];

fn to_public(entry: &Definition) -> TargetApiMethod {
    let aliases = entry.aliases.split(';')
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .collect();
    TargetApiMethod {
        minecraft_version: "1.21.1".to_owned(),
        loader: "NeoForge".to_owned(),
        owner: entry.owner.to_owned(),
        method: entry.method.to_owned(),
        signature: entry.signature.to_owned(),
        category: entry.category.to_owned(),
        semantic_contract: entry.contract.to_owned(),
        documentation_url: format!("https://lexxie.dev/neoforge/1.21.1/{}", entry.docs),
        legacy_aliases: aliases,
    }
}

/// Return the full structured target API reference used for NeoForge 1.21.1 ports.
pub fn target_api_dictionary() -> Vec<TargetApiMethod> {
    DEFINITIONS.iter().map(to_public).collect()
}

/// Return target methods matching the owner and method name exactly.
pub fn find_target_api_methods(owner: &str, method: &str) -> Vec<TargetApiMethod> {
    DEFINITIONS.iter()
        .filter(|entry| entry.owner == owner && entry.method == method)
        .map(to_public)
        .collect()
}

/// Return target contracts that explicitly list a legacy owner/method alias.
pub fn find_target_api_methods_by_legacy_alias(alias: &str) -> Vec<TargetApiMethod> {
    DEFINITIONS.iter()
        .filter(|entry| entry.aliases.split(';').any(|value| value.trim() == alias))
        .map(to_public)
        .collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn target_carver_dictionary_covers_custom_cave_translation_contracts() {
        let entries = target_api_dictionary();
        let has = |owner: &str, method: &str| entries.iter()
            .any(|entry| entry.owner == owner && entry.method == method);
        for (owner, method) in [
            ("WorldCarver", "carveBlock"),
            ("WorldCarver", "canReplaceBlock"),
            ("CaveWorldCarver", "carve"),
            ("CaveWorldCarver", "createRoom"),
            ("CaveWorldCarver", "createTunnel"),
            ("CarvingMask", "set"),
            ("CarvingMask", "get"),
        ] {
            assert!(has(owner, method), "missing target cave API contract {owner}#{method}");
        }
    }

    #[test]
    fn target_worldgen_dictionary_keeps_heightmap_and_position_temperature_contracts() {
        let entries = target_api_dictionary();
        let has = |owner: &str, method: &str| entries.iter()
            .any(|entry| entry.owner == owner && entry.method == method);
        for (owner, method) in [
            ("Heightmap.Types", "isOpaque"),
            ("Biome", "coldEnoughToSnow"),
            ("PositionalRandomFactory", "at"),
            ("RandomSource", "nextLong"),
        ] {
            assert!(has(owner, method), "missing target worldgen contract {owner}#{method}");
        }
    }


    use super::*;

    #[test]
    fn target_dictionary_has_broad_cross_domain_coverage() {
        let entries = target_api_dictionary();
        assert!(entries.len() >= 270, "target API reference too small: {}", entries.len());
        for category in [
            "item_interaction", "block_shape", "entity_ai", "world", "block_entity",
            "inventory", "fluids", "networking", "menus", "worldgen",
        ] {
            assert!(entries.iter().any(|entry| entry.category == category), "missing target category {category}");
        }
    }

    #[test]
    fn worldgen_dictionary_covers_legacy_generator_biome_feature_carver_and_structure_paths() {
        let entries = target_api_dictionary();
        let worldgen_count = entries.iter().filter(|entry| entry.category == "worldgen").count();
        assert!(worldgen_count >= 55, "worldgen target coverage is too small: {worldgen_count}");

        for (alias, owner, method) in [
            ("IChunkGenerator#generateChunk", "ChunkGenerator", "fillFromNoise"),
            ("IChunkGenerator#populate", "ChunkGenerator", "applyBiomeDecoration"),
            ("IChunkGenerator#recreateStructures", "ChunkGenerator", "createStructures"),
            ("MapGenBase#func_151539_a", "ChunkGenerator", "applyCarvers"),
            ("WorldProvider#registerWorldChunkManager", "BiomeSource", "getNoiseBiome"),
            ("BiomeGenBase#decorate", "ChunkGenerator", "applyBiomeDecoration"),
            ("BiomeGenBase#getSpawnableList", "MobSpawnSettings", "getMobs"),
            ("IChunkGenerator#getPossibleCreatures", "ChunkGenerator", "getMobsAt"),
            ("IChunkGenerator#getNearestStructurePos", "ChunkGenerator", "findNearestMapStructure"),
            ("WorldGenerator#generate", "Feature", "place"),
            ("WorldGenMinable#generate", "Feature", "place"),
            ("StructureComponent#addComponentParts", "StructurePiece", "postProcess"),
            ("NoiseGeneratorOctaves#generateNoiseOctaves", "NormalNoise", "getValue"),
            ("NoiseGeneratorPerlin#getRegion", "NormalNoise", "getValue"),
            ("NoiseGeneratorPerlin#getValue", "NormalNoise", "getValue"),
            ("NoiseGeneratorImproved#populateNoiseArray", "NormalNoise", "getValue"),
            ("BiomeProvider#getBiome", "LevelReader", "getBiome"),
            ("BiomeProvider#getBiomes", "BiomeSource", "getBiomesWithin"),
            ("BiomeProvider#getBiomesForGeneration", "BiomeSource", "getNoiseBiome"),
            ("BiomeProvider#findBiomePosition", "BiomeSource", "findBiomeHorizontal"),
            ("BiomeProvider#areBiomesViable", "BiomeSource", "getBiomesWithin"),
            ("BiomeProvider#getBiomesToSpawnIn", "BiomeSource", "possibleBiomes"),
            ("GenLayer#getInts", "BiomeSource", "getNoiseBiome"),
            ("MapGenCaves#recursiveGenerate", "ConfiguredWorldCarver", "carve"),
            ("MapGenRavine#recursiveGenerate", "ConfiguredWorldCarver", "carve"),
            ("WorldGenLiquids#generate", "Feature", "place"),
            ("WorldGenDungeons#generate", "Feature", "place"),
            ("WorldGenStructure#generate", "StructureTemplate", "placeInWorld"),
            ("WorldGenStructure#loadTemplate", "MinecraftServer", "getStructureManager"),
            ("IStructure#worldServer", "MinecraftServer", "getStructureManager"),
            ("Template#addBlocksToWorld", "StructureTemplate", "placeInWorld"),
        ] {
            let matches = find_target_api_methods_by_legacy_alias(alias);
            assert!(
                matches.iter().any(|entry| entry.owner == owner && entry.method == method),
                "missing worldgen contract for {alias} -> {owner}#{method}"
            );
        }

        for (owner, method) in [
            ("ChunkGenerator", "fillFromNoise"),
            ("ChunkGenerator", "buildSurface"),
            ("ChunkGenerator", "applyCarvers"),
            ("ChunkGenerator", "applyBiomeDecoration"),
            ("BiomeSource", "getNoiseBiome"),
            ("Biome.ClimateSettings", "temperature"),
            ("Biome.ClimateSettings", "downfall"),
            ("Biome", "getModifiedClimateSettings"),
            ("PlacedFeature", "place"),
            ("ConfiguredWorldCarver", "carve"),
            ("StructureStart", "placeInChunk"),
            ("RandomState", "getOrCreateRandomFactory"),
            ("NoiseRouter", "finalDensity"),
            ("StructurePlacement", "isStructureChunk"),
            ("ChunkGeneratorStructureState", "getPlacementsForStructure"),
            ("ChunkGeneratorStructureState", "hasStructureChunkInRange"),
            ("RandomSpreadStructurePlacement", "getPotentialStructureChunk"),
            ("RandomSpreadStructurePlacement", "spacing"),
            ("RandomSpreadStructurePlacement", "separation"),
            ("StructureSet", "structures"),
            ("StructureSet", "placement"),
            ("ServerLevel", "getStructureManager"),
            ("MinecraftServer", "getStructureManager"),
            ("StructurePlaceSettings", "setMirror"),
            ("StructurePlaceSettings", "setIgnoreEntities"),
            ("StructureTemplateManager", "get"),
            ("StructureTemplate", "placeInWorld"),
            ("StructureTemplate", "getBoundingBox"),
            ("StructurePlaceSettings", "setRotation"),
            ("LevelStem", "generator"),
            ("LevelStem", "type"),
            ("DimensionType", "minY"),
            ("DimensionType", "height"),
            ("DimensionType", "coordinateScale"),
            ("DimensionType", "hasSkyLight"),
            ("DimensionType", "ultraWarm"),
            ("DimensionType", "effectsLocation"),
            ("DimensionType", "bedWorks"),
            ("DimensionType", "respawnAnchorWorks"),
            ("DimensionType", "logicalHeight"),
        ] {
            assert!(
                find_target_api_methods(owner, method).iter().any(|entry| entry.category == "worldgen"),
                "missing worldgen API entry {owner}#{method}"
            );
        }
    }

    #[test]
    fn target_symbols_have_javadoc_links_and_legacy_cross_references() {
        for entry in target_api_dictionary() {
            assert!(entry.documentation_url.starts_with("https://lexxie.dev/neoforge/1.21.1/"));
            assert!(entry.documentation_url.ends_with(".html"));
            assert!(!entry.signature.is_empty());
            assert!(!entry.semantic_contract.is_empty());
        }
        let matches = find_target_api_methods("IItemExtension", "getBurnTime");
        assert_eq!(matches.len(), 1);
        assert!(matches[0].legacy_aliases.iter().any(|alias| alias == "Item#getItemBurnTime"));
    }


    #[test]
    fn path_cursor_and_length_operations_match_neoforge_1211_contracts() {
        for (alias, method) in [
            ("PathEntity#getCurrentPathLength", "getNodeCount"),
            ("Path#getCurrentPathLength", "getNodeCount"),
            ("PathEntity#getCurrentPathIndex", "getNextNodeIndex"),
            ("Path#getCurrentPathIndex", "getNextNodeIndex"),
            ("PathEntity#setCurrentPathIndex", "setNextNodeIndex"),
            ("Path#setCurrentPathIndex", "setNextNodeIndex"),
            ("Path#setCurrentPathLength", "truncateNodes"),
            ("PathEntity#getFinalPathPoint", "getEndNode"),
            ("Path#getFinalPathPoint", "getEndNode"),
            ("PathEntity#getPathPointFromIndex", "getNode"),
            ("Path#getPathPointFromIndex", "getNode"),
            ("PathEntity#isFinished", "isDone"),
            ("Path#isFinished", "isDone"),
            ("PathEntity#isSamePath", "sameAs"),
            ("Path#isSamePath", "sameAs"),
        ] {
            let matches = find_target_api_methods_by_legacy_alias(alias);
            assert!(
                matches.iter().any(|entry| entry.owner == "Path" && entry.method == method),
                "missing NeoForge Path migration contract for {alias} -> Path#{method}"
            );
        }
    }

    #[test]
    fn common_legacy_block_property_aliases_resolve_to_native_properties() {
        for (alias, method) in [
            ("Block#setBlockUnbreakable", "strength"),
            ("Block#setHardness", "strength"),
            ("Block#setResistance", "strength"),
            ("Block#setTickRandomly", "randomTicks"),
            ("Block#setLightLevel", "lightLevel"),
            ("Block#setStepSound", "sound"),
            ("Block#setSoundType", "sound"),
            ("Block#setHarvestLevel", "requiresCorrectToolForDrops"),
        ] {
            let matches = find_target_api_methods_by_legacy_alias(alias);
            assert!(
                matches.iter().any(|entry|
                    entry.owner == "BlockBehaviour.Properties" && entry.method == method
                ),
                "missing native construction contract for {alias}"
            );
        }
    }


    #[test]
    fn common_legacy_item_property_aliases_resolve_to_native_properties() {
        for (alias, method) in [
            ("Item#setMaxStackSize", "stacksTo"),
            ("Item#setMaxDamage", "durability"),
            ("Item#setContainerItem", "craftRemainder"),
            ("Item#setNoRepair", "setNoRepair"),
        ] {
            let matches = find_target_api_methods_by_legacy_alias(alias);
            assert!(
                matches.iter().any(|entry|
                    entry.owner == "Item.Properties" && entry.method == method
                ),
                "missing native item property contract for {alias}"
            );
        }
    }

    #[test]
    fn stack_sensitive_legacy_item_limit_maps_to_the_neoforge_item_extension() {
        let matches = find_target_api_methods("IItemExtension", "getMaxStackSize");
        assert!(matches.iter().any(|entry|
            entry.signature == "int getMaxStackSize(ItemStack)"
                && entry.category == "stacking"
                && entry.legacy_aliases.iter().any(|alias| alias == "Item#getItemStackLimit")
        ));
    }

    #[test]
    fn dictionary_does_not_repeat_same_owner_and_method_contract() {
        let mut seen = BTreeSet::new();
        for entry in target_api_dictionary() {
            let key = format!("{}#{}#{}", entry.owner, entry.method, entry.signature);
            assert!(seen.insert(key.clone()), "duplicate target API entry {key}");
        }
    }

    #[test]
    fn block_access_state_and_client_registration_contracts_are_indexed() {
        for (owner, method, alias) in [
            ("BlockGetter", "getBlockState", "IBlockAccess#getBlockState"),
            ("BlockGetter", "getBlockEntity", "IBlockAccess#getTileEntity"),
            ("LevelReader", "getBiome", "IBlockAccess#getBiome"),
            ("SignalGetter", "getDirectSignal", "IBlockAccess#getStrongPower"),
            ("BlockAndTintGetter", "getBrightness", "IBlockAccess#getCombinedLight"),
            ("LightTexture", "pack", "IBlockAccess#getCombinedLight"),
            ("BlockBehaviour.BlockStateBase", "isAir", "IBlockAccess#isAirBlock"),
            ("StateHolder", "getValue", "IBlockState#getValue"),
            ("StateHolder", "setValue", "IBlockState#withProperty"),
            ("StateDefinition", "any", "BlockStateContainer#getBaseState"),
            ("StateDefinition", "getPossibleStates", "BlockStateContainer#getValidStates"),
            ("StateDefinition", "getProperties", "BlockStateContainer#getProperties"),
            ("RegisterColorHandlersEvent.Item", "register", "ItemColors#registerItemColorHandler"),
        ] {
            let matches = find_target_api_methods(owner, method);
            assert!(
                matches.iter().any(|entry| entry.legacy_aliases.iter().any(|value| value == alias)),
                "missing target contract or legacy link for {owner}#{method} ({alias})"
            );
        }
    }

    #[test]
    fn block_extension_environmental_and_interaction_hooks_are_indexed() {
        for (alias, owner, method) in [
            ("Block#onBlockDestroyedByPlayer", "Block", "destroy"),
            ("Block#harvestBlock", "Block", "playerDestroy"),
            ("Block#dropBlockAsItem", "Block", "dropResources"),
            ("Block#getStateAtViewpoint", "IBlockExtension", "getStateAtViewpoint"),
            ("Block#getOffset", "BlockBehaviour.BlockStateBase", "getOffset"),
            ("Block#getRenderType", "BlockBehaviour.BlockStateBase", "getRenderShape"),
            ("Block#getItemDropped", "Block", "getDrops"),
            ("Block#quantityDroppedWithBonus", "Block", "getDrops"),
            ("Block#addLandingEffects", "IBlockExtension", "addLandingEffects"),
            ("Block#addRunningEffects", "IBlockExtension", "addRunningEffects"),
            ("Block#canConnectRedstone", "IBlockExtension", "canConnectRedstone"),
            ("Block#canDropFromExplosion", "IBlockExtension", "canDropFromExplosion"),
            ("Block#canEntityDestroy", "IBlockExtension", "canEntityDestroy"),
            ("Block#canHarvestBlock", "IBlockExtension", "canHarvestBlock"),
            ("Block#canSustainPlant", "IBlockExtension", "canSustainPlant"),
            ("Block#getBeaconColorMultiplier", "IBlockExtension", "getBeaconColorMultiplier"),
            ("Block#getBedDirection", "IBlockExtension", "getBedDirection"),
            ("Block#getAiPathNodeType", "IBlockExtension", "getBlockPathType"),
            ("Block#getEnchantPowerBonus", "IBlockExtension", "getEnchantPowerBonus"),
            ("Block#getExplosionResistance", "IBlockExtension", "getExplosionResistance"),
            ("Block#getFireSpreadSpeed", "IBlockExtension", "getFireSpreadSpeed"),
            ("Block#getFlammability", "IBlockExtension", "getFlammability"),
            ("Block#getSlipperiness", "IBlockExtension", "getFriction"),
            ("Block#getLightValue", "IBlockExtension", "getLightEmission"),
            ("Block#getMapColor", "IBlockExtension", "getMapColor"),
            ("Block#getMobilityFlag", "IBlockExtension", "getPistonPushReaction"),
            ("Block#getSoundType", "IBlockExtension", "getSoundType"),
            ("Block#isBurning", "IBlockExtension", "isBurning"),
            ("Block#isFertile", "IBlockExtension", "isFertile"),
            ("Block#isFireSource", "IBlockExtension", "isFireSource"),
            ("Block#isFlammable", "IBlockExtension", "isFlammable"),
            ("Block#isLadder", "IBlockExtension", "isLadder"),
            ("Block#isStickyBlock", "IBlockExtension", "isStickyBlock"),
            ("Block#removedByPlayer", "IBlockExtension", "onDestroyedByPlayer"),
            ("Block#onNeighborChange", "IBlockExtension", "onNeighborChange"),
            ("Block#onPlantGrow", "IBlockExtension", "onTreeGrow"),
            ("Block#onBlockClicked", "BlockBehaviour.BlockStateBase", "attack"),
            ("Block#isReplaceable", "BlockBehaviour.BlockStateBase", "canBeReplaced"),
            ("Block#canPlaceBlockAt", "BlockBehaviour.BlockStateBase", "canSurvive"),
            ("Block#canBlockStay", "BlockBehaviour.BlockStateBase", "canSurvive"),
            ("Block#getBlockFaceShape", "BlockBehaviour.BlockStateBase", "getBlockSupportShape"),
            ("Block#hasTileEntity", "BlockBehaviour.BlockStateBase", "hasBlockEntity"),
            ("Block#canPlaceTorchOnTop", "BlockBehaviour.BlockStateBase", "isFaceSturdy"),
            ("Block#getMetaFromState", "StateDefinition", "getPossibleStates"),
            ("Block#getStateFromMeta", "StateDefinition", "getPossibleStates"),
            ("Block#getPlayerRelativeBlockHardness", "BlockBehaviour.BlockStateBase", "getDestroyProgress"),
            ("Block#getLightOpacity", "BlockBehaviour.BlockStateBase", "getLightBlock"),
            ("Block#isPassable", "BlockBehaviour.BlockStateBase", "isPathfindable"),
            ("Block#canCreatureSpawn", "BlockBehaviour.BlockStateBase", "isValidSpawn"),
        ] {
            let matches = find_target_api_methods_by_legacy_alias(alias);
            assert!(
                matches.iter().any(|entry| entry.owner == owner && entry.method == method),
                "missing block behavior migration target for {alias} -> {owner}#{method}"
            );
        }
    }

    #[test]
    fn dynamic_block_queries_are_not_collapsed_into_static_properties() {
        let friction = find_target_api_methods("IBlockExtension", "getFriction");
        assert_eq!(friction.len(), 1);
        assert!(friction[0].semantic_contract.contains("dynamic"));
        let static_friction = find_target_api_methods("BlockBehaviour.Properties", "friction");
        assert_eq!(static_friction.len(), 1);
        assert_ne!(friction[0].owner, static_friction[0].owner);

        let light = find_target_api_methods("IBlockExtension", "getLightEmission");
        assert_eq!(light.len(), 1);
        assert!(light[0].semantic_contract.contains("position-dependent"));
        let opacity = find_target_api_methods("BlockBehaviour.BlockStateBase", "getLightBlock");
        assert_eq!(opacity.len(), 1);
        assert!(opacity[0].semantic_contract.contains("light opacity"));
    }

    #[test]
    fn living_entity_combat_state_health_and_effect_helpers_are_indexed() {
        for (alias, owner, method) in [
            ("EntityLivingBase#getHealth", "LivingEntity", "getHealth"),
            ("EntityLivingBase#setHealth", "LivingEntity", "setHealth"),
            ("EntityLivingBase#getMaxHealth", "LivingEntity", "getMaxHealth"),
            ("EntityLivingBase#getTotalArmorValue", "LivingEntity", "getArmorValue"),
            ("EntityLivingBase#getAbsorptionAmount", "LivingEntity", "getAbsorptionAmount"),
            ("EntityLivingBase#setAbsorptionAmount", "LivingEntity", "setAbsorptionAmount"),
            ("EntityLivingBase#getActivePotionEffects", "LivingEntity", "getActiveEffects"),
            ("EntityLivingBase#clearActivePotions", "LivingEntity", "removeAllEffects"),
            ("EntityLivingBase#getArrowCountInEntity", "LivingEntity", "getArrowCount"),
            ("EntityLivingBase#setArrowCountInEntity", "LivingEntity", "setArrowCount"),
            ("EntityLivingBase#getRevengeTarget", "LivingEntity", "getLastHurtByMob"),
            ("EntityLivingBase#setRevengeTarget", "LivingEntity", "setLastHurtByMob"),
            ("EntityLivingBase#getRevengeTimer", "LivingEntity", "getLastHurtByMobTimestamp"),
            ("EntityLivingBase#getLastAttackedEntity", "LivingEntity", "getLastHurtMob"),
            ("EntityLivingBase#setLastAttackedEntity", "LivingEntity", "setLastHurtMob"),
            ("EntityLivingBase#getLastAttackedEntityTime", "LivingEntity", "getLastHurtMobTimestamp"),
            ("EntityLivingBase#getIdleTime", "LivingEntity", "getNoActionTime"),
            ("EntityLivingBase#getAIMoveSpeed", "LivingEntity", "getSpeed"),
            ("EntityLivingBase#setAIMoveSpeed", "LivingEntity", "setSpeed"),
            ("EntityLivingBase#canBreatheUnderwater", "LivingEntity", "canBreatheUnderwater"),
            ("EntityLivingBase#isEntityAlive", "LivingEntity", "isAlive"),
            ("EntityLiving#canPickUpLoot", "Mob", "canPickUpLoot"),
            ("EntityLiving#setCanPickUpLoot", "Mob", "setCanPickUpLoot"),
            ("EntityLiving#canAttackClass", "Mob", "canAttackType"),
            ("EntityLiving#isNoDespawnRequired", "Mob", "isPersistenceRequired"),
            ("EntityLiving#enablePersistence", "Mob", "setPersistenceRequired"),
            ("EntityLiving#isAIDisabled", "Mob", "isNoAi"),
            ("EntityLiving#setNoAI", "Mob", "setNoAi"),
        ] {
            let matches = find_target_api_methods_by_legacy_alias(alias);
            assert!(
                matches.iter().any(|entry| entry.owner == owner && entry.method == method),
                "missing living/entity migration target for {alias} -> {owner}#{method}"
            );
        }
    }

    #[test]
    fn entity_attack_timestamps_are_not_reported_as_elapsed_counters() {
        for method in ["getLastHurtByMobTimestamp", "getLastHurtMobTimestamp"] {
            let matches = find_target_api_methods("LivingEntity", method);
            assert_eq!(matches.len(), 1, "expected one {method} mapping");
            assert!(matches[0].semantic_contract.contains("timestamp"));
        }
    }

    #[test]
    fn potion_callbacks_and_pathfinding_leash_hooks_are_indexed() {
        for (alias, owner, method) in [
            ("EntityLivingBase#isPotionApplicable", "CommonHooks", "canMobEffectBeApplied"),
            ("EntityLivingBase#onNewPotionEffect", "LivingEntity", "onEffectAdded"),
            ("EntityLivingBase#onChangedPotionEffect", "LivingEntity", "onEffectUpdated"),
            ("EntityLivingBase#onFinishedPotionEffect", "LivingEntity", "onEffectRemoved"),
            ("EntityLivingBase#removeActivePotionEffect", "LivingEntity", "removeEffectNoUpdate"),
            ("EntityLivingBase#getActivePotionMap", "LivingEntity", "getActiveEffectsMap"),
            ("EntityLiving#getPathPriority", "Mob", "getPathfindingMalus"),
            ("EntityLiving#setPathPriority", "Mob", "setPathfindingMalus"),
            ("EntityLiving#isLeftHanded", "Mob", "isLeftHanded"),
            ("EntityLiving#setLeftHanded", "Mob", "setLeftHanded"),
            ("EntityLiving#getLeashed", "Leashable", "isLeashed"),
            ("EntityLiving#getLeashHolder", "Leashable", "getLeashHolder"),
            ("EntityLiving#setLeashHolder", "Leashable", "setLeashedTo"),
            ("EntityLiving#clearLeashed", "Leashable", "dropLeash"),
        ] {
            let matches = find_target_api_methods_by_legacy_alias(alias);
            assert!(
                matches.iter().any(|entry| entry.owner == owner && entry.method == method),
                "missing entity behavior migration for {alias} -> {owner}#{method}"
            );
        }
    }

    #[test]
    fn legacy_leash_flags_are_explicitly_preserved() {
        let drop = find_target_api_methods("Leashable", "dropLeash");
        assert_eq!(drop.len(), 1);
        assert!(drop[0].semantic_contract.contains("sendPacket"));
        assert!(drop[0].semantic_contract.contains("dropLead"));
        let attach = find_target_api_methods("Leashable", "setLeashedTo");
        assert_eq!(attach.len(), 1);
        assert!(attach[0].semantic_contract.contains("sendAttachNotification"));
    }

    #[test]
    fn base_entity_position_motion_vehicle_and_environment_apis_are_indexed() {
        for (alias, owner, method) in [
            ("Entity#setVelocity", "Entity", "setDeltaMovement"),
            ("Entity#setPosition", "Entity", "setPos"),
            ("Entity#setLocationAndAngles", "Entity", "moveTo"),
            ("Entity#setPositionAndRotation", "Entity", "moveTo"),
            ("Entity#setPositionAndUpdate", "Entity", "teleportTo"),
            ("Entity#setPositionAndRotationDirect", "Entity", "lerpTo"),
            ("Entity#getEntityBoundingBox", "Entity", "getBoundingBox"),
            ("Entity#setEntityBoundingBox", "Entity", "setBoundingBox"),
            ("Entity#getPositionVector", "Entity", "position"),
            ("Entity#getPosition", "Entity", "blockPosition"),
            ("Entity#getDistance", "Entity", "distanceTo"),
            ("Entity#getDistanceSq", "Entity", "distanceToSqr"),
            ("Entity#getDistanceSqToCenter", "Entity", "distanceToSqr"),
            ("Entity#getRidingEntity", "Entity", "getVehicle"),
            ("Entity#isRiding", "Entity", "isPassenger"),
            ("Entity#isBeingRidden", "Entity", "isVehicle"),
            ("Entity#startRiding", "Entity", "startRiding"),
            ("Entity#dismountRidingEntity", "Entity", "stopRiding"),
            ("Entity#removePassengers", "Entity", "ejectPassengers"),
            ("Entity#setFire", "Entity", "igniteForSeconds"),
            ("Entity#extinguish", "Entity", "clearFire"),
            ("Entity#isBurning", "Entity", "isOnFire"),
            ("Entity#isWet", "Entity", "isInWaterOrRain"),
            ("Entity#isInWater", "Entity", "isInWater"),
            ("Entity#handleWaterMovement", "Entity", "updateInWaterStateAndDoFluidPushing"),
            ("Entity#isImmuneToFire", "Entity", "fireImmune"),
            ("Entity#isInLava", "Entity", "isInLava"),
            ("Entity#isSneaking", "Entity", "isShiftKeyDown"),
            ("Entity#setSneaking", "Entity", "setShiftKeyDown"),
            ("Entity#isSprinting", "Entity", "isSprinting"),
            ("Entity#isEntityAlive", "Entity", "isAlive"),
            ("Entity#getAir", "Entity", "getAirSupply"),
            ("Entity#setAir", "Entity", "setAirSupply"),
            ("Entity#getUniqueID", "Entity", "getUUID"),
            ("Entity#setUniqueId", "Entity", "setUUID"),
            ("Entity#isInvisible", "Entity", "isInvisible"),
            ("Entity#setInvisible", "Entity", "setInvisible"),
            ("Entity#isSilent", "Entity", "isSilent"),
            ("Entity#setSilent", "Entity", "setSilent"),
        ] {
            let matches = find_target_api_methods_by_legacy_alias(alias);
            assert!(
                matches.iter().any(|entry| entry.owner == owner && entry.method == method),
                "missing base entity migration for {alias} -> {owner}#{method}"
            );
        }
    }

    #[test]
    fn base_entity_motion_and_interpolation_contracts_preserve_side_effects() {
        let velocity = find_target_api_methods("Entity", "setDeltaMovement");
        assert_eq!(velocity.len(), 2);
        assert!(velocity.iter().any(|entry| entry.signature == "void setDeltaMovement(double, double, double)"));
        assert!(velocity.iter().any(|entry| entry.signature == "void setDeltaMovement(Vec3)"));
        assert!(velocity.iter().any(|entry| entry.semantic_contract.contains("entire velocity")));
        let interpolation = find_target_api_methods("Entity", "lerpTo");
        assert_eq!(interpolation.len(), 1);
        assert!(interpolation[0].semantic_contract.contains("teleport flag"));
        let water = find_target_api_methods("Entity", "updateInWaterStateAndDoFluidPushing");
        assert_eq!(water.len(), 1);
        assert!(water[0].semantic_contract.contains("Protected visibility"));
    }

    #[test]
    fn living_entity_attribute_combat_and_movement_hooks_are_indexed() {
        for (alias, owner, method) in [
            ("EntityLivingBase#getEntityAttribute", "LivingEntity", "getAttribute"),
            ("EntityLivingBase#getAttributeMap", "LivingEntity", "getAttributes"),
            ("EntityLivingBase#getCombatTracker", "LivingEntity", "getCombatTracker"),
            ("EntityLivingBase#getAttackingEntity", "LivingEntity", "getLastAttacker"),
            ("EntityLivingBase#attackable", "LivingEntity", "attackable"),
            ("EntityLivingBase#canEntityBeSeen", "LivingEntity", "hasLineOfSight"),
            ("EntityLivingBase#isElytraFlying", "LivingEntity", "isFallFlying"),
            ("EntityLivingBase#getTicksElytraFlying", "LivingEntity", "getFallFlyingTicks"),
            ("EntityLivingBase#isMovementBlocked", "LivingEntity", "isImmobile"),
            ("EntityLivingBase#jump", "LivingEntity", "jumpFromGround"),
            ("EntityLivingBase#isOnLadder", "LivingEntity", "onClimbable"),
            ("EntityLivingBase#isPlayerSleeping", "LivingEntity", "isSleeping"),
            ("EntityLivingBase#canBeHitWithPotion", "LivingEntity", "isAffectedByPotions"),
            ("EntityLivingBase#onDeath", "LivingEntity", "die"),
            ("EntityLivingBase#onDeathUpdate", "LivingEntity", "tickDeath"),
            ("EntityLivingBase#getExperiencePoints", "LivingEntity", "getExperienceReward"),
            ("EntityLivingBase#getPrimaryHand", "LivingEntity", "getMainArm"),
            ("EntityLiving#getPrimaryHand", "LivingEntity", "getMainArm"),
            ("EntityLiving#despawnEntity", "Mob", "checkDespawn"),
            ("EntityLiving#getJumpHelper", "Mob", "getJumpControl"),
            ("EntityLiving#getHorizontalFaceSpeed", "Mob", "getHeadRotSpeed"),
            ("EntityLiving#faceEntity", "Mob", "lookAt"),
            ("EntityLiving#getMaxFallHeight", "Mob", "getMaxFallDistance"),
            ("EntityLiving#isNotColliding", "Mob", "checkSpawnObstruction"),
            ("EntityLiving#getLootTable", "Mob", "getLootTable"),
            ("EntityLivingBase#dropEquipment", "LivingEntity", "dropEquipment"),
            ("EntityLiving#dropEquipment", "LivingEntity", "dropEquipment"),
            ("EntityLivingBase#dropFewItems", "Mob", "dropCustomDeathLoot"),
            ("EntityLiving#dropFewItems", "Mob", "dropCustomDeathLoot"),
            ("EntityLivingBase#dropLoot", "LivingEntity", "dropAllDeathLoot"),
            ("EntityLiving#dropLoot", "LivingEntity", "dropAllDeathLoot"),
        ] {
            let matches = find_target_api_methods_by_legacy_alias(alias);
            assert!(
                matches.iter().any(|entry| entry.owner == owner && entry.method == method),
                "missing entity migration for {alias} -> {owner}#{method}"
            );
        }
    }

    #[test]
    fn attribute_instances_and_death_loot_stages_remain_distinct() {
        let attribute = find_target_api_methods("LivingEntity", "getAttribute");
        assert_eq!(attribute.len(), 1);
        assert!(attribute[0].signature.contains("AttributeInstance"));
        assert!(!attribute[0].signature.starts_with("double"));

        let map = find_target_api_methods("LivingEntity", "getAttributes");
        assert_eq!(map.len(), 1);
        assert!(map[0].signature.contains("AttributeMap"));

        let custom = find_target_api_methods("Mob", "dropCustomDeathLoot");
        let all = find_target_api_methods("LivingEntity", "dropAllDeathLoot");
        assert_eq!(custom.len(), 1);
        assert_eq!(all.len(), 1);
        assert!(custom[0].semantic_contract.contains("without duplicating"));
        assert!(all[0].semantic_contract.contains("orchestration"));
    }

    #[test]
    fn animal_ageable_and_home_restriction_hooks_are_indexed() {
        for (alias, owner, method) in [
            ("EntityAgeable#createChild", "AgeableMob", "getBreedOffspring"),
            ("EntityAgeable#isChild", "AgeableMob", "isBaby"),
            ("EntityAgeable#getGrowingAge", "AgeableMob", "getAge"),
            ("EntityAgeable#setGrowingAge", "AgeableMob", "setAge"),
            ("EntityAgeable#ageUp", "AgeableMob", "ageUp"),
            ("EntityAgeable#addGrowth", "AgeableMob", "ageUp"),
            ("EntityAgeable#onGrowingAdult", "AgeableMob", "ageBoundaryReached"),
            ("EntityAgeable#setScaleForAge", "AgeableMob", "getDefaultDimensions"),
            ("EntityAnimal#canMateWith", "Animal", "canMate"),
            ("EntityAnimal#isBreedingItem", "Animal", "isFood"),
            ("EntityAnimal#isInLove", "Animal", "isInLove"),
            ("EntityAnimal#setInLove", "Animal", "setInLove"),
            ("EntityAnimal#resetInLove", "Animal", "resetLove"),
            ("EntityAnimal#getLoveCause", "Animal", "getLoveCause"),
            ("EntityAnimal#processInteract", "Animal", "mobInteract"),
            ("EntityAnimal#consumeItemFromStack", "Animal", "usePlayerItem"),
            ("EntityAnimal#getBlockPathWeight", "PathfinderMob", "getWalkTargetValue"),
            ("EntityAnimal#onLivingUpdate", "Animal", "aiStep"),
            ("EntityAnimal#updateAITasks", "Animal", "customServerAiStep"),
            ("EntityAnimal#handleStatusUpdate", "Animal", "handleEntityEvent"),
            ("EntityAnimal#canDespawn", "Mob", "removeWhenFarAway"),
            ("EntityAnimal#getExperiencePoints", "Animal", "getBaseExperienceReward"),
            ("EntityCreature#getBlockPathWeight", "PathfinderMob", "getWalkTargetValue"),
            ("EntityCreature#followLeashSpeed", "PathfinderMob", "followLeashSpeed"),
            ("EntityCreature#setHomePosAndDistance", "Mob", "restrictTo"),
            ("EntityCreature#getHomePosition", "Mob", "getRestrictCenter"),
            ("EntityCreature#getMaximumHomeDistance", "Mob", "getRestrictRadius"),
            ("EntityCreature#hasHome", "Mob", "hasRestriction"),
            ("EntityCreature#isWithinHomeDistanceCurrentPosition", "Mob", "isWithinRestriction"),
            ("EntityCreature#isWithinHomeDistanceFromPosition", "Mob", "isWithinRestriction"),
            ("EntityCreature#detachHome", "Mob", "clearRestriction"),
        ] {
            let matches = find_target_api_methods_by_legacy_alias(alias);
            assert!(
                matches.iter().any(|entry| entry.owner == owner && entry.method == method),
                "missing animal/age/home migration for {alias} -> {owner}#{method}"
            );
        }
    }

    #[test]
    fn breeding_and_home_contracts_keep_tick_units_and_absent_home_state() {
        let age = find_target_api_methods("AgeableMob", "setAge");
        assert_eq!(age.len(), 1);
        assert!(age[0].semantic_contract.contains("ticks"));

        let age_up = find_target_api_methods("AgeableMob", "ageUp");
        assert_eq!(age_up.len(), 2);
        assert!(age_up.iter().any(|entry| entry.semantic_contract.contains("multiply the legacy duration by 20")));

        let center = find_target_api_methods("Mob", "getRestrictCenter");
        assert_eq!(center.len(), 1);
        assert!(center[0].semantic_contract.contains("hasRestriction"));

        let home = find_target_api_methods("Mob", "clearRestriction");
        assert_eq!(home.len(), 1);
        assert!(home[0].semantic_contract.contains("radius-zero"));
    }

    #[test]
    fn legacy_player_survival_combat_experience_and_inventory_methods_are_indexed() {
        for (alias, owner, method) in [
            ("EntityPlayer#getFoodStats", "Player", "getFoodData"),
            ("EntityPlayer#canEat", "Player", "canEat"),
            ("EntityPlayer#addExhaustion", "Player", "causeFoodExhaustion"),
            ("EntityPlayer#getCooldownTracker", "Player", "getCooldowns"),
            ("EntityPlayer#getCooledAttackStrength", "Player", "getAttackStrengthScale"),
            ("EntityPlayer#getCooldownPeriod", "Player", "getCurrentItemAttackStrengthDelay"),
            ("EntityPlayer#resetCooldown", "Player", "resetAttackStrengthTicker"),
            ("EntityPlayer#canAttackPlayer", "Player", "canHarmPlayer"),
            ("EntityPlayer#canPlayerEdit", "Player", "mayUseItemAt"),
            ("EntityPlayer#canUseCommandBlock", "Player", "canUseGameMasterBlocks"),
            ("EntityPlayer#getInventoryEnderChest", "Player", "getEnderChestInventory"),
            ("EntityPlayer#getGameProfile", "Player", "getGameProfile"),
            ("EntityPlayer#getXPSeed", "Player", "getEnchantmentSeed"),
            ("EntityPlayer#addExperience", "Player", "giveExperiencePoints"),
            ("EntityPlayer#addExperienceLevel", "Player", "giveExperienceLevels"),
            ("EntityPlayer#xpBarCap", "Player", "getXpNeededForNextLevel"),
            ("EntityPlayer#getLuck", "Player", "getLuck"),
            ("EntityPlayer#addStat", "Player", "awardStat"),
            ("EntityPlayer#getArmorInventoryList", "Player", "getArmorSlots"),
            ("EntityPlayer#isCreative", "Player", "isCreative"),
            ("EntityPlayer#isSpectator", "Player", "isSpectator"),
            ("EntityPlayer#isAllowEdit", "Player", "mayBuild"),
            ("EntityPlayer#trySleep", "Player", "startSleepInBed"),
            ("EntityPlayer#wakeUpPlayer", "Player", "stopSleepInBed"),
            ("EntityPlayer#getBedLocation", "ServerPlayer", "getRespawnPosition"),
            ("EntityPlayer#getBedOrientationInDegrees", "ServerPlayer", "getRespawnAngle"),
            ("EntityPlayer#getSpawnDimension", "ServerPlayer", "getRespawnDimension"),
            ("EntityPlayer#isSpawnForced", "ServerPlayer", "isRespawnForced"),
            ("EntityPlayer#setSpawnPoint", "ServerPlayer", "setRespawnPosition"),
            ("EntityPlayer#setSpawnChunk", "ServerPlayer", "setRespawnPosition"),
            ("EntityPlayerMP#setGameType", "ServerPlayer", "setGameMode"),
            ("EntityPlayerMP#sendMessage", "ServerPlayer", "sendSystemMessage"),
            ("EntityPlayerMP#getAdvancements", "ServerPlayer", "getAdvancements"),
            ("EntityPlayerMP#getRecipeBook", "ServerPlayer", "getRecipeBook"),
            ("EntityPlayer#attackTargetEntityWithCurrentItem", "Player", "attack"),
        ] {
            let matches = find_target_api_methods_by_legacy_alias(alias);
            assert!(
                matches.iter().any(|entry| entry.owner == owner && entry.method == method),
                "missing player migration for {alias} -> {owner}#{method}"
            );
        }
    }

    #[test]
    fn player_respawn_and_message_adapters_keep_server_only_semantics() {
        let respawn = find_target_api_methods("ServerPlayer", "setRespawnPosition");
        assert_eq!(respawn.len(), 1);
        assert!(respawn[0].semantic_contract.contains("dimension key"));
        let message = find_target_api_methods("ServerPlayer", "sendSystemMessage");
        assert_eq!(message.len(), 1);
        assert!(message[0].semantic_contract.contains("action-bar"));
        let exhaustion = find_target_api_methods("Player", "causeFoodExhaustion");
        assert_eq!(exhaustion.len(), 1);
        assert!(exhaustion[0].semantic_contract.contains("exhaustion"));
    }

    #[test]
    fn remaining_player_mining_messaging_and_server_session_hooks_are_indexed() {
        for (alias, owner, method) in [
            ("EntityPlayer#getDigSpeed", "Player", "getDigSpeed"),
            ("EntityPlayer#canHarvestBlock", "Player", "hasCorrectToolForDrops"),
            ("EntityPlayer#getDisplayName", "Player", "getDisplayName"),
            ("EntityPlayer#onEnchant", "Player", "onEnchantmentPerformed"),
            ("EntityPlayer#sendStatusMessage", "ServerPlayer", "displayClientMessage"),
            ("EntityPlayerMP#sendPlayerAbilities", "ServerPlayer", "onUpdateAbilities"),
            ("EntityPlayerMP#getLastActiveTime", "ServerPlayer", "getLastActionTime"),
            ("EntityPlayerMP#getServerWorld", "ServerPlayer", "serverLevel"),
        ] {
            let matches = find_target_api_methods_by_legacy_alias(alias);
            assert!(
                matches.iter().any(|entry| entry.owner == owner && entry.method == method),
                "missing player API mapping for {alias} -> {owner}#{method}"
            );
        }
    }

    #[test]
    fn player_action_bar_and_server_world_mappings_are_not_common_side_helpers() {
        let action_bar = find_target_api_methods("ServerPlayer", "displayClientMessage");
        assert_eq!(action_bar.len(), 1);
        assert!(action_bar[0].signature.contains("boolean"));
        assert!(action_bar[0].semantic_contract.contains("actionBar boolean"));

        let server_world = find_target_api_methods("ServerPlayer", "serverLevel");
        assert_eq!(server_world.len(), 1);
        assert!(server_world[0].semantic_contract.contains("server-only"));
    }

    #[test]
    fn legacy_tile_entity_lifecycle_sync_and_render_hooks_are_indexed() {
        for (alias, owner, method) in [
            ("TileEntity#updateEntity", "BlockEntityTicker", "tick"),
            ("TileEntity#receiveClientEvent", "BlockEntity", "triggerEvent"),
            ("TileEntity#getTileData", "IBlockEntityExtension", "getPersistentData"),
            ("TileEntity#isInvalid", "BlockEntity", "isRemoved"),
            ("TileEntity#hasWorld", "BlockEntity", "hasLevel"),
            ("TileEntity#setWorld", "BlockEntity", "setLevel"),
            ("TileEntity#onChunkUnload", "IBlockEntityExtension", "onChunkUnloaded"),
            ("TileEntity#onDataPacket", "IBlockEntityExtension", "onDataPacket"),
            ("TileEntity#shouldRefresh", "BlockEntity", "isValidBlockState"),
            ("TileEntity#getRenderBoundingBox", "IBlockEntityRendererExtension", "getRenderBoundingBox"),
            ("TileEntity#getMaxRenderDistanceSquared", "BlockEntityRenderer", "getViewDistance"),
        ] {
            let matches = find_target_api_methods_by_legacy_alias(alias);
            assert!(
                matches.iter().any(|entry| entry.owner == owner && entry.method == method),
                "missing block-entity migration for {alias} -> {owner}#{method}"
            );
        }
    }

    #[test]
    fn block_entity_tick_factory_and_tick_callback_are_distinct() {
        let tick = find_target_api_methods("BlockEntityTicker", "tick");
        assert_eq!(tick.len(), 1);
        assert!(tick[0].semantic_contract.contains("per-tick override"));

        let factory = find_target_api_methods("EntityBlock", "getTicker");
        assert_eq!(factory.len(), 1);
        assert!(factory[0].semantic_contract.contains("select a ticker"));
        assert!(!factory[0].legacy_aliases.contains(&"TileEntity#updateEntity".to_string()));
    }

    #[test]
    fn legacy_inventory_and_sided_inventory_contracts_map_to_container_interfaces() {
        for (alias, owner, method) in [
            ("IInventory#getSizeInventory", "Container", "getContainerSize"),
            ("IInventory#getStackInSlot", "Container", "getItem"),
            ("IInventory#setInventorySlotContents", "Container", "setItem"),
            ("IInventory#decrStackSize", "Container", "removeItem"),
            ("IInventory#removeStackFromSlot", "Container", "removeItemNoUpdate"),
            ("IInventory#getInventoryStackLimit", "Container", "getMaxStackSize"),
            ("IInventory#isItemValidForSlot", "Container", "canPlaceItem"),
            ("IInventory#isEmpty", "Container", "isEmpty"),
            ("IInventory#clear", "Container", "clearContent"),
            ("IInventory#markDirty", "Container", "setChanged"),
            ("IInventory#isUsableByPlayer", "Container", "stillValid"),
            ("IInventory#openInventory", "Container", "startOpen"),
            ("IInventory#closeInventory", "Container", "stopOpen"),
            ("IInventory#getField", "ContainerData", "get"),
            ("IInventory#setField", "ContainerData", "set"),
            ("IInventory#getFieldCount", "ContainerData", "getCount"),
            ("IWorldNameable#getName", "Nameable", "getName"),
            ("IWorldNameable#getDisplayName", "Nameable", "getDisplayName"),
            ("IWorldNameable#hasCustomName", "Nameable", "hasCustomName"),
            ("ISidedInventory#getSlotsForFace", "WorldlyContainer", "getSlotsForFace"),
            ("ISidedInventory#canInsertItem", "WorldlyContainer", "canPlaceItemThroughFace"),
            ("ISidedInventory#canExtractItem", "WorldlyContainer", "canTakeItemThroughFace"),
        ] {
            let matches = find_target_api_methods_by_legacy_alias(alias);
            assert!(
                matches.iter().any(|entry| entry.owner == owner && entry.method == method),
                "missing inventory conversion for {alias} -> {owner}#{method}"
            );
        }
    }

    #[test]
    fn vanilla_inventory_methods_are_not_misclassified_as_item_handler_operations() {
        for alias in [
            "IInventory#getSizeInventory",
            "IInventory#getStackInSlot",
            "IInventory#setInventorySlotContents",
            "IInventory#decrStackSize",
            "IInventory#getInventoryStackLimit",
            "IInventory#isItemValidForSlot",
            "ISidedInventory#canExtractItem",
        ] {
            let matches = find_target_api_methods_by_legacy_alias(alias);
            assert!(
                matches.iter().all(|entry| entry.owner != "IItemHandler" && entry.owner != "Slot"),
                "legacy vanilla inventory alias {alias} incorrectly points at a capability/slot API"
            );
        }
    }

}
