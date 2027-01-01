//! Legacy item method dictionary for the NeoForge 1.21.1 target.
//!
//! This is a semantic migration catalogue, not a blind text-rewriter. Every
//! entry identifies the modern hook and the adapter work required to preserve
//! the old method's behavior. The scanner only matches method declarations;
//! calls to the same name inside method bodies are not considered overrides.

use regex::Regex;
use serde::Serialize;
use std::collections::BTreeSet;
use std::sync::OnceLock;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ItemMethodMapping {
    pub source_method: String,
    pub target_api: String,
    pub category: String,
    pub conversion_status: String,
    pub notes: String,
    pub documentation_path: String,
}

#[derive(Debug, Clone, Copy)]
struct Definition {
    source: &'static str,
    target: &'static str,
    category: &'static str,
    status: &'static str,
    notes: &'static str,
    docs: &'static str,
}

const DEFINITIONS: &[Definition] = &[
    Definition { source: "onItemRightClick", target: "Item#use(Level, Player, InteractionHand) -> InteractionResultHolder<ItemStack>", category: "interaction", status: "partial_source_adapter", notes: "A shared adapter recovers source-backed cooldowns, durability-bar gates, potion/sound actions, boolean/integer NBT toggles, stack consumption, and item damage. Arbitrary branches, projectile activation, and opaque side effects still require a dedicated behavior adapter.", docs: "items/interactionpipeline.md" },
    Definition { source: "onItemUse", target: "Item#useOn(UseOnContext) -> InteractionResult", category: "interaction", status: "partial_source_compiled_adapter", notes: "Source adapters match a direct openGui call inside the callback body. Compiled adapters also recover a direct branch-free openGui invocation in onItemUse/onItemUseFirst and preserve callback priority through Item#useOn or IItemExtension#onItemUseFirst. Conditional/indirect calls, helper chains, callback branches, classes with both callbacks opening GUIs, and source-specific return conditions remain unresolved.", docs: "items/interactionpipeline.md" },
    Definition { source: "onItemUseFirst", target: "IItemExtension#onItemUseFirst(ItemStack, UseOnContext) -> InteractionResult", category: "interaction", status: "partial_source_compiled_adapter", notes: "Source adapters match a direct openGui call inside the callback body. Compiled adapters also recover a direct branch-free openGui invocation in onItemUseFirst/onItemUse and preserve pre-block priority through IItemExtension#onItemUseFirst. Conditional/indirect calls, helper chains, callback branches, classes with both callbacks opening GUIs, and source-specific return conditions remain unresolved.", docs: "items/interactionpipeline.md" },
    Definition { source: "onUpdate", target: "Item#inventoryTick(ItemStack, Level, Entity, int, boolean)", category: "lifecycle", status: "partial_source_adapter", notes: "A conservative source/bytecode adapter preserves simple per-stack boolean/integer NBT state updates, understood server/player guards, and tick intervals. Arbitrary entity/world branches, inventory side effects, and dropped-item updates remain separate adapters.", docs: "items/index.md" },
    Definition { source: "onEntityItemUpdate", target: "IItemExtension#onEntityItemUpdate(ItemStack, ItemEntity) -> boolean", category: "lifecycle", status: "manual_adapter_required", notes: "The modern hook receives ItemEntity directly; preserve the true-means-skip-remaining-update behavior.", docs: "items/index.md" },
    Definition { source: "onItemUseFinish", target: "Item#finishUsingItem(ItemStack, Level, LivingEntity) -> ItemStack", category: "lifecycle", status: "partial_source_adapter", notes: "Source/bytecode adapters preserve recoverable mod-potion effects, explicit stack consumption, and explicit empty-stack returns. A single same-class compiled `void` helper with direct local-variable arguments is also inlined. Helper chains, arbitrary replacement-stack transformations, containers, and other finish-use side effects remain unresolved.", docs: "items/index.md" },
    Definition { source: "onPlayerStoppedUsing", target: "Item#releaseUsing(ItemStack, Level, LivingEntity, int timeLeft)", category: "lifecycle", status: "partial_source_adapter", notes: "Source recovery preserves one registered PotionInit effect and/or fixed stack consumption, including a single literal timeLeft comparison guarding the complete action. timeLeft remains the remaining-use-time value. Keep this separate from Item#finishUsingItem and IItemExtension#onStopUsing; compound predicates, else/multiple branches, compiled straight-line callbacks and one same-class `void` helper with direct local arguments are supported; helper chains, compound predicates, and complex argument layouts remain unresolved.", docs: "items/index.md" },
    Definition { source: "onUsingTick", target: "Item#onUseTick(Level, LivingEntity, ItemStack, int remainingUseDuration)", category: "lifecycle", status: "partial_source_adapter", notes: "Legacy count is elapsed continuous-use ticks. Source recovery preserves one direct registered PotionInit effect either every use tick or behind a literal count % N == 0 guard. Reconstruct the elapsed value as getUseDuration(stack, livingEntity) - remainingUseDuration. Source and compiled adapters preserve multiple registered effects and can inline one same-class `void` helper with direct local arguments. Branches, helper chains, and other conditions remain unresolved.", docs: "items/index.md" },
    Definition { source: "getItemUseAction", target: "Item#getUseAnimation(ItemStack) -> UseAnim", category: "use_animation", status: "partial_constant_adapter", notes: "Constant source/compiled EnumAction returns for NONE, EAT, DRINK, BLOCK, and BOW are emitted as UseAnim. Dynamic and stack-sensitive animation selection remains unresolved.", docs: "items/index.md" },
    Definition { source: "getMaxItemUseDuration", target: "Item#getUseDuration(ItemStack, LivingEntity) -> int", category: "use_animation", status: "partial_constant_adapter", notes: "Constant source/compiled durations are emitted as the modern stack/entity-aware override. Dynamic duration calculations and timing interactions remain unresolved.", docs: "items/index.md" },
    Definition { source: "hitEntity", target: "Item#hurtEnemy(ItemStack, LivingEntity, LivingEntity) -> boolean", category: "combat", status: "partial_source_adapter", notes: "Source and straight-line compiled adapters recover literal boolean results, direct registered target/attacker PotionInit effects, fixed stack shrink, and one fixed damageItem amount when compiled stack local 1 and attacker local 3 are proven. Damage uses the attacker's matching main/offhand slot only when stack identity matches. Supported callbacks apply effects in hurtEnemy and are excluded from the global post-damage potion fallback to prevent duplicate application. One same-class compiled `void` helper with direct variable arguments is inlined; helper chains, conditional/unknown side effects, alternate local layouts, and nonliteral results remain unresolved.", docs: "items/index.md" },
    Definition { source: "onBlockDestroyed", target: "Item#mineBlock(ItemStack, Level, BlockState, BlockPos, LivingEntity) -> boolean", category: "mining", status: "manual_adapter_required", notes: "Translate World/IBlockState/EntityLivingBase to Level/BlockState/LivingEntity and preserve tool wear and return behavior.", docs: "items/tools.md" },
    Definition { source: "getStrVsBlock", target: "Item#getDestroySpeed(ItemStack, BlockState) -> float", category: "mining", status: "manual_adapter_required", notes: "This is the older 1.7.10/1.8.9 name for the stack/state-sensitive mining-speed hook. Preserve its return-value semantics and any metadata-dependent behavior; tool components only replace static tier rules, not custom dynamic speed calculations.", docs: "items/tools.md" },
    Definition { source: "canHarvestBlock", target: "Item#isCorrectToolForDrops(ItemStack, BlockState) -> boolean; Tool data component rules", category: "mining", status: "manual_adapter_required", notes: "Reconstruct harvest level and block-state rules through Tool rules, tags, or the target query.", docs: "items/tools.md" },
    Definition { source: "addInformation", target: "Item#appendHoverText(ItemStack, Item.TooltipContext, List<Component>, TooltipFlag)", category: "tooltip", status: "partial_tooltip_extraction", notes: "Static formatted lore extraction is supported separately. Dynamic, conditional, localized, and state-dependent tooltip logic still needs an adapter.", docs: "items/index.md" },
    Definition { source: "onCreated", target: "Item#onCraftedBy(ItemStack, Level, Player)", category: "lifecycle", status: "manual_adapter_required", notes: "Translate crafting context and preserve stack initialization and player-specific behavior.", docs: "items/index.md" },
    Definition { source: "hasEffect", target: "Item#isFoil(ItemStack) -> boolean; DataComponents#ENCHANTMENT_GLINT_OVERRIDE", category: "rendering", status: "manual_adapter_required", notes: "The modern query is stack-sensitive. Constant glint can often be represented by ENCHANTMENT_GLINT_OVERRIDE.", docs: "items/datacomponents.md" },
    Definition { source: "showDurabilityBar", target: "Item#isBarVisible(ItemStack) -> boolean", category: "durability", status: "manual_adapter_required", notes: "Translate visibility conditions using the current stack's damage components.", docs: "items/index.md" },
    Definition { source: "getDurabilityForDisplay", target: "Item#getBarWidth(ItemStack) -> int", category: "durability", status: "manual_adapter_required", notes: "Convert the legacy normalized remaining-durability fraction to the target 0-13 bar width.", docs: "items/index.md" },
    Definition { source: "getRGBDurabilityForDisplay", target: "Item#getBarColor(ItemStack) -> int", category: "durability", status: "manual_adapter_required", notes: "Preserve the legacy color calculation while adapting the target integer color query.", docs: "items/index.md" },
    Definition { source: "getItemEnchantability", target: "IItemExtension#getEnchantmentValue(ItemStack) -> int", category: "enchanting", status: "stack_sensitive_adapter_required", notes: "Use the NeoForge stack-sensitive extension in 21.1; do not assume a parameterless vanilla query preserves stack behavior.", docs: "items/tools.md" },
    Definition { source: "getItemAttributeModifiers", target: "IItemExtension#getDefaultAttributeModifiers(ItemStack) -> ItemAttributeModifiers", category: "attributes", status: "stack_sensitive_adapter_required", notes: "Translate legacy attribute Multimap and equipment-slot logic to ItemAttributeModifiers or stack-sensitive extension behavior.", docs: "items/tools.md" },
    Definition { source: "getAttributeModifiers", target: "ItemAttributeModifiers / Item.Properties#attributes", category: "attributes", status: "manual_adapter_required", notes: "Translate legacy attribute keys, UUIDs, operation types, and equipment slots to modern attribute modifier entries.", docs: "items/tools.md" },
    Definition { source: "getContainerItem", target: "IItemExtension#getCraftingRemainingItem(ItemStack) -> ItemStack; Item.Properties#craftRemainder", category: "crafting", status: "stack_sensitive_adapter_required", notes: "Dynamic remainders require the stack-aware extension. Static remainders can use Item.Properties#craftRemainder.", docs: "items/index.md" },
    Definition { source: "hasContainerItem", target: "Item#hasCraftingRemainingItem() / IItemExtension#getCraftingRemainingItem(ItemStack)", category: "crafting", status: "manual_adapter_required", notes: "Reconstruct both the presence predicate and the actual remainder stack. A static remainder may use Item.Properties#craftRemainder.", docs: "items/index.md" },
    Definition { source: "getItemBurnTime", target: "IItemExtension#getBurnTime(ItemStack, RecipeType<?>) -> int", category: "fuel", status: "stack_sensitive_adapter_required", notes: "Translate recipe type and preserve any stack-dependent burn-time calculation.", docs: "items/index.md" },
    Definition { source: "getArmorTexture", target: "IItemExtension#getArmorTexture(ItemStack, Entity, EquipmentSlot, ArmorMaterial.Layer, boolean)", category: "armor", status: "manual_adapter_required", notes: "Adapt the target material layer and inner-model flag; return a ResourceLocation or null for the default texture.", docs: "items/tools.md" },
    Definition { source: "onArmorTick", target: "Armor tick event adapter / LivingEquipmentChangeEvent and player tick handling", category: "armor", status: "event_adapter_required", notes: "There is no direct one-to-one modern Item override. Determine whether the old behavior is per-tick, equip-change, or attribute based.", docs: "items/tools.md" },
    Definition { source: "doesSneakBypassUse", target: "IItemExtension#doesSneakBypassUse(ItemStack, LevelReader, BlockPos, Player) -> boolean", category: "interaction", status: "signature_adapter_required", notes: "Translate world and position arguments and retain item-stack-aware behavior.", docs: "items/interactionpipeline.md" },
    Definition { source: "onLeftClickEntity", target: "IItemExtension#onLeftClickEntity(ItemStack, Player, Entity) -> boolean", category: "combat", status: "partial_source_compiled_adapter", notes: "Source and straight-line compiled adapters preserve the literal boolean result (true cancels normal attack processing), direct registered target/player PotionInit effects, and fixed stack consumption. Fixed ItemStack damage is emitted only when the runtime stack is proven to be the player's main-hand or offhand stack. One same-class compiled `void` helper with direct variable arguments is also inlined. Conditional branches, helper chains, unknown side effects, compiled nonliteral results, and live multiplayer attack timing remain unresolved.", docs: "items/index.md" },
    Definition { source: "onEntitySwing", target: "IItemExtension#onEntitySwing(ItemStack, LivingEntity) -> boolean", category: "combat", status: "deprecated_target", notes: "The legacy-compatible overload is deprecated for removal in NeoForge 21.1. Prefer a hand-aware event/adapter when available.", docs: "items/index.md" },
    Definition { source: "getIsRepairable", target: "Item#isValidRepairItem(ItemStack, ItemStack) -> boolean", category: "repair", status: "manual_adapter_required", notes: "Translate the candidate repair stack and preserve material/tag checks. Static no-repair behavior can use Item.Properties#setNoRepair.", docs: "items/tools.md" },
    Definition { source: "getEntityLifespan", target: "IItemExtension#getEntityLifespan(ItemStack, Level) -> int", category: "item_entity", status: "stack_sensitive_adapter_required", notes: "The target lifespan calculation is stack- and level-sensitive.", docs: "items/index.md" },
    Definition { source: "hasCustomEntity", target: "IItemExtension#hasCustomEntity(ItemStack) and Item#createEntity(Level, Entity, ItemStack)", category: "item_entity", status: "manual_adapter_required", notes: "Port both the custom-entity flag and entity construction. Returning null leaves the dropped item entity unchanged.", docs: "items/index.md" },
    Definition { source: "onDroppedByPlayer", target: "ItemTossEvent / player item-drop event adapter", category: "events", status: "event_adapter_required", notes: "Move behavior to the relevant NeoForge event path and preserve cancellation semantics.", docs: "items/index.md" },
    Definition { source: "onItemPickup", target: "Player/item pickup event adapter", category: "events", status: "event_adapter_required", notes: "Move pickup behavior to the relevant event and preserve cancellation and stack-transfer semantics.", docs: "items/index.md" },
    Definition { source: "onBlockStartBreak", target: "PlayerInteractEvent.LeftClickBlock / block-break event adapter", category: "events", status: "event_adapter_required", notes: "This is not a direct Item override in the target API. Reconstruct intended timing and cancellation behavior with the appropriate event.", docs: "items/interactionpipeline.md" },
    Definition { source: "setPotionEffect", target: "Overload split: Item#setPotionEffect(String) -> RegisterBrewingRecipesEvent / PotionBrewing.Builder#addMix(...); ItemFood#setPotionEffect(...) -> FoodProperties.Builder#effect(Supplier<MobEffectInstance>, float) / Consumable#onConsume(...)", category: "potion_and_food_effects", status: "overload_adapter_required", notes: "This name has two incompatible legacy meanings. Item#setPotionEffect(String) (1.7.10) stores an ingredient-to-potion transformation string; reconstruct the input potion, reagent, and output potion and register it through RegisterBrewingRecipesEvent#getBuilder().addMix or addRecipe. ItemFood#setPotionEffect(int, int, int, float) (1.7.10) and ItemFood#setPotionEffect(PotionEffect, float) (1.12.2) apply a probabilistic status effect after eating; migrate that to FoodProperties effects or a Consumable ApplyStatusEffectsConsumeEffect. The name-only scanner cannot resolve the overload, so inspect owner and parameter types before selecting either path.", docs: "items/index.md" },
    Definition { source: "setAlwaysEdible", target: "FoodProperties.Builder#alwaysEdible()", category: "food", status: "automatic_property", notes: "A static always-edible flag can be emitted on the modern food builder.", docs: "items/index.md" },
    Definition { source: "getItemStackDisplayName", target: "ItemStack#getHoverName() -> Component / Item#getName(ItemStack)", category: "localization", status: "signature_adapter_required", notes: "Preserve the stack's final displayed name, including any custom name component; use the item's stack-sensitive name hook as the fallback when no custom hover name is set.", docs: "items/index.md" },
    Definition { source: "getMaxDamage", target: "Item#getMaxDamage(ItemStack) / DataComponents#MAX_DAMAGE", category: "durability", status: "stack_sensitive_adapter_required", notes: "The maximum damage is represented by the stack's MAX_DAMAGE component in the modern item model; preserve any dynamic per-stack calculation.", docs: "items/datacomponents.md" },
    Definition { source: "getDamageVsEntity", target: "ItemAttributeModifiers / Tier#getAttackDamageBonus()", category: "attributes", status: "manual_adapter_required", notes: "Translate legacy flat attack damage into modern attribute modifiers or the appropriate tool tier bonus; preserve entity- and stack-specific behavior if present.", docs: "items/tools.md" },
    Definition { source: "getHealAmount", target: "FoodProperties#nutrition()", category: "food", status: "property_recovery", notes: "Compiled getter stubs expose the legacy hunger value; transfer it into FoodProperties.Builder#nutrition when it is a constant.", docs: "items/index.md" },
    Definition { source: "getSaturationModifier", target: "FoodProperties#saturationMod()", category: "food", status: "property_recovery", notes: "Compiled getter stubs expose the legacy saturation modifier; transfer constant values into FoodProperties.Builder#saturationMod.", docs: "items/index.md" },
    Definition { source: "getItemStackLimit", target: "Item.Properties#stacksTo(int) / IItemExtension#getMaxStackSize(ItemStack)", category: "stacking", status: "automatic_source_adapter", notes: "Unconditional numeric getters become stacksTo; supported source/decompiled conditional getters are emitted as stack-aware overrides with ItemStack field/API rewrites. Compiled-only dynamic bytecode without a source body remains flagged.", docs: "items/index.md" },
    Definition { source: "initCapabilities", target: "RegisterCapabilitiesEvent#registerItem(...) / item capability provider", category: "capabilities", status: "capability_adapter_required", notes: "Move per-stack capability construction into NeoForge capability registration and preserve provider lifetime and invalidation semantics.", docs: "inventories/capabilities.md" },
    Definition { source: "getShareTag", target: "DataComponentType.Builder#networkSynchronized(StreamCodec) / per-component synchronization policy", category: "networking", status: "sync_policy_adapter_required", notes: "This legacy no-argument method returns only whether the stack's NBT should be shared to clients; it does not serialize the payload. Preserve the decision about which component state is network-synchronized. The actual payload transformations are getNBTShareTag/readNBTShareTag and should use a matching component codec.", docs: "items/datacomponents.md" },
    Definition { source: "readShareTag", target: "DataComponentType persistent/network codec", category: "networking", status: "component_codec_adapter_required", notes: "Reconstruct incoming custom stack state through the matching data component codec rather than legacy NBT share-tag mutation.", docs: "items/datacomponents.md" },
    Definition { source: "setNoRepair", target: "Item.Properties#setNoRepair()", category: "repair", status: "automatic_property", notes: "A static no-repair setting can be emitted as an Item.Properties builder call.", docs: "items/index.md" },
    Definition { source: "setMaxDamage", target: "Item.Properties#durability(int) / DataComponents#MAX_DAMAGE", category: "durability", status: "automatic_property", notes: "Static max-damage values can be transferred to Item.Properties#durability; per-stack dynamic behavior requires a component adapter.", docs: "items/index.md" },
    Definition { source: "setMaxStackSize", target: "Item.Properties#stacksTo(int) / DataComponents#MAX_STACK_SIZE", category: "stacking", status: "automatic_property", notes: "Static stack limits can be transferred to Item.Properties#stacksTo.", docs: "items/index.md" },
    Definition { source: "setContainerItem", target: "Item.Properties#craftRemainder(Item) / IItemExtension#getCraftingRemainingItem(ItemStack)", category: "crafting", status: "automatic_or_dynamic_adapter", notes: "Use a property for fixed vanilla remainder items; dynamic stack-dependent remainder behavior needs the extension hook.", docs: "items/index.md" },
    Definition { source: "onPlayerStoppedUsing", target: "Item#releaseUsing(ItemStack, Level, LivingEntity, int timeLeft)", category: "use_animation", status: "partial_source_adapter", notes: "The source adapter preserves straight-line early-release bodies that apply one registered PotionInit effect and/or consume a fixed amount from the callback ItemStack. It maps the legacy early-release callback to Item#releaseUsing and preserves its remaining-use-time argument. Conditional/countdown-sensitive bodies, helper-delegated transformations, and compiled-only recovery remain unresolved. Do not substitute IItemExtension#onStopUsing: it uses elapsed-use count and also fires for other stop reasons. Keep full-duration completion separate in Item#finishUsingItem.", docs: "items/index.md" },
    Definition { source: "getToolClasses", target: "Item.Properties#component(DataComponents.TOOL, Tool) / Tool.Rule", category: "mining", status: "manual_adapter_required", notes: "Translate the legacy stack-sensitive tool-class set into block tags and Tool.Rule entries. NeoForge 1.21.1 has no Item.Properties#tool method; write the Tool data component with component(DataComponents.TOOL, tool). Preserve custom tool classes through generated tags.", docs: "items/tools.md" },
    Definition { source: "getHarvestLevel", target: "Item.Properties#component(DataComponents.TOOL, Tool) / Tool.Rule#correctForDrops", category: "mining", status: "manual_adapter_required", notes: "Modern Tool.Rule has a correctForDrops boolean, not a numeric harvest-level field. Reconstruct level thresholds by generating tier/tool-class block tags and correctForDrops predicates, or retain a runtime query where exact source semantics require it. The 1.12.2 overload also receives player and block state, so player- or state-dependent decisions cannot be represented by a static Tool component alone.", docs: "items/tools.md" },
    Definition { source: "getArmorModel", target: "IClientItemExtensions#getHumanoidArmorModel(LivingEntity, ItemStack, EquipmentSlot, HumanoidModel<?>)", category: "armor_rendering", status: "client_adapter_required", notes: "Translate the wearing entity, stack, armor slot, and original model in the exact target order. Convert legacy numeric armor slots (1.8.9) or EntityEquipmentSlot values (1.12.2) to EquipmentSlot. Preserve model properties or use getGenericArmorModel when a non-humanoid model is required.", docs: "items/tools.md" },
    Definition { source: "getColorFromItemStack", target: "RegisterColorHandlersEvent.Item#register(ItemColor, ItemLike...) / ItemArmor: IClientItemExtensions#getArmorLayerTintColor(ItemStack, LivingEntity, ArmorMaterial.Layer, int, int)", category: "rendering", status: "client_adapter_required", notes: "For ordinary items, translate the legacy render-pass argument to a modern tint index and register a client-side ItemColor handler with matching model tint indices. For ItemArmor overrides, use DYED_COLOR plus IClientItemExtensions#getArmorLayerTintColor instead; do not route worn-armor tinting through inventory ItemColors.", docs: "items/index.md" },
    Definition { source: "getIcon", target: "Item model JSON and model predicate / override definitions", category: "rendering", status: "resource_adapter_required", notes: "Legacy icon selection is resource-driven in modern clients. Recover metadata and state predicates into model overrides or custom model registration.", docs: "items/index.md" },
    Definition { source: "getIconIndex", target: "Item model JSON and model predicate / override definitions", category: "rendering", status: "resource_adapter_required", notes: "Translate metadata-dependent icon selection into model overrides; do not emit a runtime icon-index call.", docs: "items/index.md" },
    Definition { source: "shouldCauseReequipAnimation", target: "IItemExtension#shouldCauseReequipAnimation(ItemStack, ItemStack, boolean)", category: "rendering", status: "client_adapter_required", notes: "Preserve the old-stack/new-stack order and slotChanged semantics when deciding whether the hand re-equip animation plays.", docs: "items/index.md" },
    Definition { source: "isBookEnchantable", target: "IItemExtension#isBookEnchantable(ItemStack, ItemStack)", category: "enchanting", status: "signature_adapter_required", notes: "Preserve restrictions on applying enchanted books, including stack-specific and enchantment-specific conditions.", docs: "items/tools.md" },
    Definition { source: "isRepairable", target: "IItemExtension#isRepairable(ItemStack)", category: "repair", status: "signature_adapter_required", notes: "The legacy no-argument predicate controls whether the item can be repaired at all; preserve that broad eligibility separately from the per-candidate anvil check exposed by isValidRepairItem.", docs: "items/tools.md" },
    Definition { source: "onHorseArmorTick", target: "IItemExtension#onAnimalArmorTick(ItemStack, Level, Mob)", category: "equipment", status: "signature_adapter_required", notes: "Translate the legacy World/horse/armor argument order to stack/level/mob. This is a direct per-tick item extension hook, not a global tick-event substitute.", docs: "items/index.md" },
    Definition { source: "createEntity", target: "IItemExtension#hasCustomEntity(ItemStack) / IItemExtension#createEntity(Level, Entity, ItemStack)", category: "item_entity", status: "manual_adapter_required", notes: "Port both the stack-sensitive custom-entity predicate and entity factory. The modern extension factory receives level, original item entity location, then stack; preserve null-as-no-replacement behavior.", docs: "items/index.md" },
    Definition { source: "canContinueUsing", target: "IItemExtension#canContinueUsing(ItemStack, ItemStack)", category: "use_animation", status: "partial_source_compiled_adapter", notes: "The held-item adapter emits literal true/false predicates from source and straight-line compiled bytecode, plus simple source item-identity comparisons. Stack damage, metadata, NBT, component, and other dynamic expressions remain unadapted unless their full semantics are separately recovered.", docs: "items/index.md" },
    Definition { source: "canDisableShield", target: "IItemExtension#canDisableShield(ItemStack, ItemStack, LivingEntity, LivingEntity)", category: "combat", status: "signature_adapter_required", notes: "Translate the shield holder and attacker from EntityLivingBase to LivingEntity without swapping them; this hook decides whether this stack disables the target shield.", docs: "items/index.md" },
    Definition { source: "canApplyAtEnchantingTable", target: "IItemExtension#isPrimaryItemFor(ItemStack, Holder<Enchantment>)", category: "enchanting", status: "signature_adapter_required", notes: "This legacy predicate specifically controls enchanting-table eligibility. Map it to isPrimaryItemFor; supportsEnchantment is the separate modern check used by other application paths such as anvils.", docs: "items/tools.md" },
    Definition { source: "canDestroyBlockInCreative", target: "PlayerInteractEvent.LeftClickBlock / creative block-destroy flow adapter", category: "mining", status: "event_adapter_required", notes: "Preserve the original world, position, stack, and player conditions. The left-click event is a useful interception point but NeoForge's creative break path can bypass ordinary harvesting logic, so verify the actual event/action path instead of blindly canceling every left click.", docs: "items/interactionpipeline.md" },
    Definition { source: "canItemEditBlocks", target: "Item#useOn(UseOnContext) / PlayerInteractEvent.RightClickBlock and LeftClickBlock adapters", category: "interaction", status: "event_adapter_required", notes: "The legacy global edit-permission flag has no single modern Item override. Apply it only to block-editing actions; preserve non-block interactions and distinguish placement/use from mining.", docs: "items/interactionpipeline.md" },
    Definition { source: "getHighlightTip", target: "IItemExtension#getHighlightTip(ItemStack, Component)", category: "localization", status: "signature_adapter_required", notes: "Convert the incoming and returned legacy display-name strings to Components while preserving stack-sensitive mode or state suffixes.", docs: "items/index.md" },
    Definition { source: "getCreatorModId", target: "IItemExtension#getCreatorModId(ItemStack)", category: "metadata", status: "direct_extension", notes: "Preserve the distinction between the mod that created a stack (for example a fluid bucket) and the mod that registered its Item.", docs: "items/index.md" },
    Definition { source: "getSubItems", target: "BuildCreativeModeTabContentsEvent#accept(ItemStack) / CreativeModeTab.DisplayItemsGenerator", category: "creative_inventory", status: "event_adapter_required", notes: "Generate each legacy metadata/NBT variant as a separate ItemStack and add it to the matching tab output. Keep count-one stacks and avoid duplicate insertion because the modern tab build event may run more than once.", docs: "items/index.md" },
    Definition { source: "getCreativeTab", target: "BuildCreativeModeTabContentsEvent#getTabKey() / CreativeModeTab registration", category: "creative_inventory", status: "event_adapter_required", notes: "Recover the single legacy tab selection as the target tab key and gate output in the tab-build callback; there is no mutable Item#setCreativeTab equivalent in the modern registration model.", docs: "items/index.md" },
    Definition { source: "getCreativeTabs", target: "BuildCreativeModeTabContentsEvent#getTabKey() / CreativeModeTab.DisplayItemsGenerator", category: "creative_inventory", status: "event_adapter_required", notes: "Preserve all tabs returned by the legacy item and add the appropriate stacks only while each target tab is being populated. Do not collapse a multi-tab item into one default tab.", docs: "items/index.md" },
    Definition { source: "getFontRenderer", target: "IClientItemExtensions#getFont(ItemStack, FontContext)", category: "tooltip_rendering", status: "client_adapter_required", notes: "Map the old stack-specific FontRenderer to the modern Font and select the correct FontContext for tooltip text, item counts, or selected-item names. Keep the code client-only.", docs: "items/index.md" },
    Definition { source: "getSmeltingExperience", target: "AbstractCookingRecipe#experience / custom furnace-result XP adapter", category: "smelting", status: "recipe_adapter_required", notes: "Move constant per-recipe XP into the cooking recipe experience field. If the old result depends on output stack NBT, count, or custom item code, a recipe JSON value alone is insufficient and the furnace result/XP award flow needs a dedicated adapter.", docs: "recipes/index.md" },
    Definition { source: "getDamage", target: "IItemExtension#getDamage(ItemStack)", category: "durability", status: "direct_extension", notes: "Preserve custom stack-specific damage sources such as NBT-backed values rather than assuming the vanilla DAMAGE component is authoritative.", docs: "items/datacomponents.md" },
    Definition { source: "setDamage", target: "IItemExtension#setDamage(ItemStack, int)", category: "durability", status: "direct_extension", notes: "Keep the modern extension's zero-checking behavior and any custom component/NBT storage semantics; do not replace with a raw component write when the source overrides this method.", docs: "items/datacomponents.md" },
    Definition { source: "isDamaged", target: "IItemExtension#isDamaged(ItemStack)", category: "durability", status: "direct_extension", notes: "Preserve the legacy custom damaged predicate, including stacks whose damage state is stored outside the standard damage component.", docs: "items/datacomponents.md" },
    Definition { source: "isDamageable", target: "IItemExtension#isDamageable(ItemStack) / Item#isDamageable()", category: "durability", status: "signature_adapter_required", notes: "The legacy Item override is stackless while NeoForge also exposes a stack-sensitive extension. Preserve the old item-wide rule and only introduce stack-sensitive behavior when the source proves it.", docs: "items/datacomponents.md" },
    Definition { source: "getXpRepairRatio", target: "IItemExtension#getXpRepairRatio(ItemStack)", category: "durability", status: "direct_extension", notes: "Preserve the per-stack Mending repair ratio; the returned value controls durability repaired per experience unit and is not the item's enchantability.", docs: "items/datacomponents.md" },
    Definition { source: "isValidArmor", target: "IItemExtension#canEquip(ItemStack, EquipmentSlot, LivingEntity)", category: "equipment", status: "signature_adapter_required", notes: "Translate the legacy EntityEquipmentSlot and Entity values to EquipmentSlot and LivingEntity. Preserve entity-specific slot eligibility rather than relying only on a static equippable component.", docs: "items/tools.md" },
    Definition { source: "getEquipmentSlot", target: "IItemExtension#getEquipmentSlot(ItemStack)", category: "equipment", status: "direct_extension", notes: "Preserve the stack-sensitive non-default equipment-slot selection; return null when the modern default slot inference should apply.", docs: "items/tools.md" },
    Definition { source: "isBeaconPayment", target: "ItemTags#BEACON_PAYMENT_ITEMS", category: "tags", status: "tag_adapter", notes: "Translate stack-sensitive beacon payment eligibility into the minecraft:beacon_payment_items tag when it is static. Dynamic source predicates require retaining the beacon payment decision in a behavior adapter.", docs: "items/index.md" },
    Definition { source: "setTileEntityItemStackRenderer", target: "Item#initializeClient(Consumer<IClientItemExtensions>) / IClientItemExtensions#getCustomRenderer()", category: "item_rendering", status: "client_adapter_required", notes: "This setter stores the supplied TileEntityItemStackRenderer. Move that renderer into a client-only IClientItemExtensions#getCustomRenderer implementation and mark/register the item model for custom rendering; a separate getTileEntityItemStackRenderer override can also provide the renderer.", docs: "items/index.md" },
    Definition { source: "getTileEntityItemStackRenderer", target: "IClientItemExtensions#getCustomRenderer() -> BlockEntityWithoutLevelRenderer", category: "item_rendering", status: "client_adapter_required", notes: "The legacy getter is a real overridable instance method in Forge 1.12.2 (not final). Move its returned renderer into a client-only IClientItemExtensions#getCustomRenderer implementation and ensure the baked item model opts into the custom-renderer path.", docs: "items/index.md" },
    Definition { source: "getHorseArmorType", target: "AnimalArmorItem(Holder<ArmorMaterial>, AnimalArmorItem.BodyType.EQUESTRIAN, boolean, Item.Properties)", category: "animal_equipment", status: "property_recovery", notes: "Translate legacy HorseArmorType into the appropriate armor material values and equestrian body type. The old enum combines protection/material identity that must not be reduced to BodyType alone.", docs: "items/tools.md" },
    Definition { source: "getHorseArmorTexture", target: "AnimalArmorItem#getTexture() / AnimalArmorItem#getOverlayTexture()", category: "animal_equipment", status: "resource_adapter_required", notes: "Recover the legacy texture path as the target animal-armor texture and optional overlay resource. If the source chooses a texture dynamically from the wearer or stack, a static AnimalArmorItem resource is insufficient and needs a custom renderer/behavior adapter.", docs: "items/tools.md" },
    Definition { source: "getMetadata", target: "DataComponents#CUSTOM_MODEL_DATA / DataComponents#DAMAGE / item model overrides", category: "item_variants", status: "semantic_adapter_required", notes: "Legacy metadata is overloaded between durability and subtype/model selection. Inspect its callers: use DAMAGE for true wear, CUSTOM_MODEL_DATA plus model definitions for visual variants, and preserve any NBT-specific mapping instead of treating every metadata value as damage.", docs: "items/datacomponents.md" },
    Definition { source: "itemInteractionForEntity", target: "Item#interactLivingEntity(ItemStack, Player, LivingEntity, InteractionHand) -> InteractionResult", category: "interaction", status: "partial_source_compiled_adapter", notes: "Source adapter preserves literal true -> SUCCESS / false -> PASS, direct registered PotionInit effects on target/player, one fixed stack decrement, and one fixed durability hit; simple local void helpers with direct variable arguments are inlined. Compiled adapter preserves straight-line literal results, registered effects routed by proven target/player local slots, fixed stack shrink, and fixed damageItem calls when the ItemStack/player slots and constant amount are verified. Compiled recovery also inlines one same-class `void` helper with direct variable arguments. Conditional branches, helper chains, unknown calls, and live offhand/multiplayer semantics remain unresolved.", docs: "items/interactionpipeline.md" },
    Definition { source: "isEnchantable", target: "Item#isEnchantable(ItemStack) -> boolean", category: "enchanting", status: "signature_adapter_required", notes: "Preserve the legacy stack-sensitive eligibility predicate. Keep this separate from isPrimaryItemFor, which decides whether an enchantment is a primary item for the stack.", docs: "items/tools.md" },
    Definition { source: "getRarity", target: "ItemStack#getRarity() / DataComponents#RARITY", category: "rarity", status: "component_adapter_required", notes: "Translate legacy EnumRarity values to the four built-in Rarity values and write the RARITY component where the result is stack-specific. Keep custom formatting or extra rarity semantics in a tooltip/style adapter.", docs: "items/datacomponents.md" },
    Definition { source: "getForgeRarity", target: "ItemStack#getRarity() / DataComponents#RARITY", category: "rarity", status: "custom_rarity_adapter_required", notes: "Convert Forge IRarity name/color/formatting into the modern Rarity component where possible. Custom IRarity implementations can carry styling beyond the four built-in values and require a tooltip/style adapter rather than a lossy enum cast.", docs: "items/datacomponents.md" },
    Definition { source: "getHasSubtypes", target: "DataComponents#CUSTOM_MODEL_DATA / item model dispatch", category: "item_variants", status: "resource_adapter_required", notes: "The old boolean announces that ItemStack damage values represent subtypes rather than durability; there is no modern hasSubtypes flag. Preserve each metadata variant as explicit custom model data or a dedicated item-model dispatch case, and keep real durability separate.", docs: "items/datacomponents.md" },
    Definition { source: "setHasSubtypes", target: "DataComponents#CUSTOM_MODEL_DATA / item model dispatch", category: "item_variants", status: "property_recovery", notes: "Treat this constructor/property call as a declaration that legacy metadata is a subtype key, not item damage. Recover the set of actual metadata values from registrations, recipes, and source branches before generating modern model cases.", docs: "items/datacomponents.md" },
    Definition { source: "isFull3D", target: "Item model JSON#display / ItemDisplayContext transforms", category: "item_rendering", status: "resource_adapter_required", notes: "This legacy rendering hint has no modern runtime Item flag. Recover the intended first-person and third-person transforms into the item model display block; use a custom renderer only when transforms cannot express the source behavior.", docs: "items/index.md" },
    Definition { source: "setFull3D", target: "Item model JSON#display / ItemDisplayContext transforms", category: "item_rendering", status: "resource_adapter_required", notes: "Convert this constructor/property call into generated first-person and third-person item model transforms. Do not emit a nonexistent Item.Properties#setFull3D method.", docs: "items/index.md" },
    Definition { source: "setCreativeTab", target: "BuildCreativeModeTabContentsEvent#getTabKey() / CreativeModeTab registration", category: "creative_inventory", status: "event_adapter_required", notes: "Translate the selected legacy CreativeTabs value into a modern tab key and populate the item's stacks during BuildCreativeModeTabContentsEvent. This is a constructor/property call, not a modern Item.Properties setter.", docs: "items/index.md" },
    Definition { source: "setUnlocalizedName", target: "Item#getDescriptionId() / assets/<modid>/lang/*.json", category: "localization", status: "resource_adapter_required", notes: "Translate the legacy unlocalized-name string to the generated item translation key and language entry. When the legacy key differs from the modern registry-derived description ID, preserve it with an explicit description-ID/name adapter rather than silently renaming the registry entry.", docs: "items/index.md" },
    Definition { source: "setHarvestLevel", target: "Item.Properties#component(DataComponents.TOOL, Tool) / Tool.Rule", category: "mining", status: "property_recovery", notes: "Translate each legacy tool-class and numeric level pair into the corresponding block-tag Tool.Rule set with correctForDrops. Numeric levels are not stored directly in Tool; discover the block tags/tiers that the old level admitted.", docs: "items/tools.md" },
    Definition { source: "addPropertyOverride", target: "ItemProperties#register(Item, ResourceLocation, ItemPropertyFunction) / item model overrides", category: "item_rendering", status: "client_resource_adapter_required", notes: "This legacy method is final and normally called during item setup, so detect invocations rather than looking for an override. Move its IItemPropertyGetter into client-side ItemProperties registration and port each model predicate override to item model resources.", docs: "items/index.md" },
    Definition { source: "shouldRotateAroundWhenRendering", target: "Item model JSON#display transforms / IClientItemExtensions#getCustomRenderer()", category: "item_rendering", status: "resource_or_client_adapter_required", notes: "Preserve the legacy rotation behavior in model display transforms when static. Entity-, hand-, or animation-dependent rotation requires a client renderer adapter.", docs: "items/index.md" },
    Definition { source: "shouldCauseBlockBreakReset", target: "IItemExtension#shouldCauseBlockBreakReset(ItemStack, ItemStack)", category: "mining", status: "signature_adapter_required", notes: "Preserve old-stack/new-stack comparison semantics so switching equivalent stacks does not unnecessarily reset block breaking. The modern hook is exposed through the item-stack extension.", docs: "items/interactionpipeline.md" },
    Definition { source: "renderHelmetOverlay", target: "IClientItemExtensions#renderHelmetOverlay(ItemStack, Player, GuiGraphics, DeltaTracker)", category: "armor_rendering", status: "client_adapter_required", notes: "Translate ScaledResolution and partialTicks to GuiGraphics and DeltaTracker. Keep all overlay rendering client-only and preserve the legacy condition that the item is currently worn in the helmet slot.", docs: "items/tools.md" },
    Definition { source: "getAnimationParameters", target: "ItemProperties#register / client item model properties / custom renderer", category: "item_rendering", status: "client_adapter_required", notes: "The Forge ITimeValue map has no direct modern counterpart. Recover each time value and its update source, then expose the required float predicates to item model dispatch or evaluate them in a client renderer; preserve world/entity nullability.", docs: "items/index.md" },
    Definition { source: "getDefaultInstance", target: "Item#getDefaultInstance() -> ItemStack", category: "item_stack", status: "direct_override", notes: "Preserve any non-empty default stack data, count, custom name, components, or NBT initialized by the legacy override. Do not assume the empty/default ItemStack is equivalent when a mod supplies a configured template.", docs: "items/index.md" },
    Definition { source: "getDisplayDamage", target: "ItemStack#getDamageValue() / DataComponents#DAMAGE", category: "durability", status: "signature_adapter_required", notes: "This deprecated 1.7.10 display-damage query returns the stack damage used for UI/model selection. Map it to the modern stack damage value only when the source uses the returned value for wear; when it represents subtypes, use CUSTOM_MODEL_DATA/model dispatch instead.", docs: "items/datacomponents.md" },
    Definition { source: "getByNameOrId", target: "BuiltInRegistries.ITEM#getOptional(ResourceLocation)", category: "registry_lookup", status: "registry_adapter_required", notes: "Parse the legacy string into a namespaced ResourceLocation, preserving the source default-namespace rule for unqualified names. Keep the optional/unknown-name behavior explicit; do not silently return AIR when the old code expected null.", docs: "registries/index.md" },
    Definition { source: "getIdFromItem", target: "BuiltInRegistries.ITEM#getId(Item)", category: "registry_lookup", status: "runtime_id_adapter_required", notes: "Modern registries still expose runtime integer IDs, but they are not durable identifiers and may change with registry composition. Use getKey(item) for saves, configs, networking, and cross-world references; keep getId only for code that truly needs the current session's numeric ID.", docs: "registries/index.md" },
    Definition { source: "getItemById", target: "Item#byId(int) / BuiltInRegistries.ITEM.byId(int)", category: "registry_lookup", status: "runtime_id_adapter_required", notes: "This legacy numeric lookup only preserves the current runtime registry mapping. Never persist the integer across worlds or versions; when the call originates from stored data, replace it with a ResourceLocation registry lookup and retain out-of-range behavior.", docs: "registries/index.md" },
    Definition { source: "getItemFromBlock", target: "Block#asItem()", category: "registry_lookup", status: "direct_adapter", notes: "Translate the static legacy Block-to-Item lookup to the modern block's asItem accessor. Preserve AIR as the fallback for blocks without a corresponding placeable item.", docs: "registries/index.md" },
    Definition { source: "getDestroySpeed", target: "Item#getDestroySpeed(ItemStack, BlockState) -> float", category: "mining", status: "direct_override", notes: "This is the 1.12.2 name of the stack- and block-state-sensitive mining-speed method. Keep it distinct from getStrVsBlock/getDigSpeed in older releases and preserve all custom per-stack/state calculations.", docs: "items/tools.md" },
    Definition { source: "getDigSpeed", target: "Item#getDestroySpeed(ItemStack, BlockState) -> float", category: "mining", status: "signature_adapter_required", notes: "The 1.7.10 method receives Block plus metadata rather than a BlockState. Resolve the matching target state without losing metadata-sensitive variants, and preserve any source behavior that differs by block metadata.", docs: "items/tools.md" },
    Definition { source: "getPropertyGetter", target: "ItemProperties#getProperty(ItemStack, ResourceLocation) -> ItemPropertyFunction", category: "item_rendering", status: "client_registry_adapter_required", notes: "Legacy IItemPropertyGetter instances are registered under ResourceLocation keys. Resolve the equivalent modern client ItemPropertyFunction from ItemProperties for the specific stack and key; do not attempt to transfer the server-side getter object across the network.", docs: "items/index.md" },
    Definition { source: "hasCustomProperties", target: "ItemProperties property registration catalog / item model property dispatch", category: "item_rendering", status: "model_registry_adapter_required", notes: "There is no modern Item boolean that reports whether custom model properties exist. Determine this from the generated client property-registration catalog and associated model dispatch definitions; do not infer it only from the presence of a custom model JSON.", docs: "items/index.md" },
    Definition { source: "rayTrace", target: "Item#getPlayerPOVHitResult(Level, Player, ClipContext.Fluid) -> BlockHitResult", category: "interaction", status: "signature_adapter_required", notes: "Translate useLiquids to ClipContext.Fluid.ANY or NONE and preserve the five-block player eye trace, block-only hit result, and legacy collision behavior. This is the 1.12.2 protected helper; the 1.7.10 name is getMovingObjectPositionFromPlayer.", docs: "items/interactionpipeline.md" },
    Definition { source: "doesContainerItemLeaveCraftingGrid", target: "IItemExtension#getCraftingRemainingItem(ItemStack) / crafting-menu remainder insertion adapter", category: "crafting", status: "menu_behavior_adapter_required", notes: "The 1.7.10 method controls whether a crafting container item is moved into the player's inventory or left in the crafting grid. The modern remainder hook only supplies the leftover stack, so preserve this placement policy in the relevant crafting-menu adapter rather than dropping the remainder entirely.", docs: "items/index.md" },
    Definition { source: "getArmorMaterial", target: "ArmorItem#getMaterial() -> Holder<ArmorMaterial> / ArmorMaterial record construction", category: "armor", status: "property_recovery", notes: "Recover the legacy material's durability, defense per equipment slot, enchantability, equip sound, repair ingredient, toughness, knockback resistance, and layer textures. Construct a modern ArmorMaterial and pass its holder to ArmorItem; do not treat the old enum as a one-to-one modern enum.", docs: "items/tools.md" },
    Definition { source: "hasColor", target: "ItemStack#has(DataComponents.DYED_COLOR)", category: "armor_rendering", status: "component_adapter_required", notes: "The legacy armor query checks for a stored leather-armor dye value. Preserve the source material guard: non-dyeable armor should not be treated as dyed merely because a DYED_COLOR component was injected.", docs: "items/datacomponents.md" },
    Definition { source: "getColor", target: "DyedItemColor#getOrDefault(ItemStack, int) / IClientItemExtensions#getDefaultDyeColor(ItemStack)", category: "armor_rendering", status: "component_and_client_adapter_required", notes: "Recover the old default leather color and any stack-specific RGB value. Use DYED_COLOR for stored color and preserve the 1.12.2 default-color fallback; custom layer-specific coloring belongs in getArmorLayerTintColor.", docs: "items/datacomponents.md" },
    Definition { source: "setColor", target: "ItemStack#set(DataComponents.DYED_COLOR, new DyedItemColor(int, boolean))", category: "armor_rendering", status: "component_adapter_required", notes: "Write the legacy RGB integer to DYED_COLOR, choosing showInTooltip according to the source tooltip behavior. Preserve the legacy restriction that only dyeable/leather armor accepts this color.", docs: "items/datacomponents.md" },
    Definition { source: "removeColor", target: "ItemStack#remove(DataComponents.DYED_COLOR)", category: "armor_rendering", status: "component_adapter_required", notes: "Remove only the stored dye component and preserve any default dye color implied by the armor material. Do not reset the whole stack component patch or remove unrelated custom data.", docs: "items/datacomponents.md" },
    Definition { source: "hasOverlay", target: "ArmorMaterial.Layer#dyeable() / IClientItemExtensions#getArmorLayerTintColor(...)", category: "armor_rendering", status: "client_resource_adapter_required", notes: "Translate the old secondary texture pass and tint into a dyeable modern ArmorMaterial.Layer plus the appropriate layer texture. A per-stack conditional overlay that differs from material-level dyeability needs client-layer selection logic.", docs: "items/tools.md" },
    Definition { source: "isWolfsFavoriteMeat", target: "ItemTags#WOLF_FOOD", category: "animal_interaction", status: "tag_adapter", notes: "Translate the old ItemFood wolf-food flag to the modern minecraft:wolf_food tag. The target tag drives whether wolves may be fed; compare the source's exact eligible items because the modern tag may contain additional vanilla foods.", docs: "items/index.md" },
    Definition { source: "isShield", target: "IItemExtension#canPerformAction(ItemStack, ItemAbility.SHIELD_BLOCK)", category: "combat", status: "item_ability_adapter_required", notes: "The legacy query classifies a stack as a shield and may depend on the holder entity. Register the modern SHIELD_BLOCK item ability for static shield behavior; retain an entity-aware adapter when the old implementation varies by wielder.", docs: "items/index.md" },
    Definition { source: "getMovingObjectPositionFromPlayer", target: "Item#getPlayerPOVHitResult(Level, Player, ClipContext.Fluid) -> BlockHitResult", category: "interaction", status: "signature_adapter_required", notes: "Translate the legacy useLiquids boolean to ClipContext.Fluid.ANY or NONE. The modern helper performs the player POV block trace; preserve the old five-block reach and source fluid/shape behavior rather than substituting Entity#pick, which has different semantics.", docs: "items/interactionpipeline.md" },
    Definition { source: "getChestGenBase", target: "LootTable JSON / LootTableLoadEvent / IGlobalLootModifier", category: "loot", status: "loot_adapter_required", notes: "The 1.7.10 hook replaces or adjusts a weighted chest-loot entry using the chest category, RNG, and original result. Recover the target chest loot-table key and express static replacements as loot-table entries; use a Global Loot Modifier or custom loot object for dynamic conditions. There is no equivalent item-specific callback in modern loot tables.", docs: "worldgen/index.md" },
    Definition { source: "getPotionEffect", target: "RegisterBrewingRecipesEvent / PotionBrewing.Builder#addMix(...) or #addRecipe(IBrewingRecipe)", category: "brewing", status: "recipe_recovery_adapter_required", notes: "The 1.7.10 Item method returns a legacy potion-effect transformation string for a brewing reagent. Parse the legacy PotionHelper expression into potion input, ingredient, and output definitions and register an equivalent modern brewing recipe; do not confuse this with MobEffectInstance applied by eating food.", docs: "items/index.md" },
    Definition { source: "isPotionIngredient", target: "RegisterBrewingRecipesEvent / PotionBrewing.Builder recipe registration", category: "brewing", status: "semantic_adapter_required", notes: "Legacy true means the item has potion-ingredient transformation data, not merely that it appears as a reagent in any recipe. Preserve this distinction in the migration report or a generated ingredient registry; the modern brewing API has no per-Item isPotionIngredient flag.", docs: "items/index.md" },
    Definition { source: "isItemTool", target: "ItemStack#has(DataComponents.TOOL) / ItemStack#isDamageableItem() / ItemStack#getMaxStackSize()", category: "mining", status: "semantic_adapter_required", notes: "The 1.7.10 predicate is a convenience test based on damageability and stack-size constraints, not the modern correct-drops query. Recreate the original boolean expression from the source/API release instead of substituting isCorrectToolForDrops.", docs: "items/tools.md" },
    Definition { source: "setTextureName", target: "assets/<modid>/models/item/<item>.json#textures / item model resource", category: "item_rendering", status: "resource_adapter_required", notes: "Translate the legacy namespace:path texture name into a modern item model JSON texture reference and ensure the matching texture resource is copied. This is a resource property, not a modern Item.Properties setter.", docs: "items/index.md" },
    Definition { source: "getIconFromDamage", target: "Item model dispatch / DataComponents#CUSTOM_MODEL_DATA and item model definitions", category: "item_rendering", status: "resource_adapter_required", notes: "Convert metadata-to-icon selection into explicit model dispatch cases. If the metadata is true durability rather than a subtype, use the damage property instead of CUSTOM_MODEL_DATA.", docs: "items/index.md" },
    Definition { source: "getIconFromDamageForRenderPass", target: "Item model dispatch / item model tint and layer definitions", category: "item_rendering", status: "resource_adapter_required", notes: "Preserve both metadata and render-pass inputs. Generate separate model/layer or tint entries for each pass; do not flatten multi-pass items to one texture when passes carry separate geometry or colors.", docs: "items/index.md" },
    Definition { source: "getRenderPasses", target: "Item model dispatch / multi-layer item model definitions", category: "item_rendering", status: "resource_adapter_required", notes: "Translate the metadata-dependent pass count into explicit model variants or a custom ItemModel. Each legacy render pass may contribute a distinct layer, tint, or transform.", docs: "items/index.md" },
    Definition { source: "requiresMultipleRenderPasses", target: "Item model dispatch / multi-layer item model definitions", category: "item_rendering", status: "resource_adapter_required", notes: "Preserve the legacy gate that decides whether multiple render passes are used. Modern item rendering has no matching Item boolean; encode the actual layers in the selected client item/model or custom renderer.", docs: "items/index.md" },
    Definition { source: "registerIcons", target: "Item model JSON and ResourceLocation texture registration", category: "item_rendering", status: "resource_adapter_required", notes: "Recover every atlas sprite registered by the legacy method and emit model texture references plus copied texture resources. This method is a resource-registration callback and cannot be translated into a runtime Item override.", docs: "items/index.md" },
    Definition { source: "getIconString", target: "Item model JSON texture ResourceLocation", category: "item_rendering", status: "resource_adapter_required", notes: "Translate the legacy icon string (including its namespace and path) to the texture resource used by the generated model JSON. Do not mistake it for a translation key or registry ID.", docs: "items/index.md" },
    Definition { source: "getSpriteNumber", target: "Item model atlas resource / ResourceLocation", category: "item_rendering", status: "resource_adapter_required", notes: "The old terrain-versus-items atlas integer has no equivalent item API in modern rendering. Route the recovered sprite to the correct modern atlas/model resource and avoid carrying the numeric atlas index forward.", docs: "items/index.md" },
    Definition { source: "onEaten", target: "Item#finishUsingItem(ItemStack, Level, LivingEntity) -> ItemStack", category: "food", status: "signature_adapter_required", notes: "The 1.7.10 ItemFood callback returns the resulting stack after consumption; preserve stack decrement, food-stat updates, sounds, effect application, and logical-side checks. In 1.12.2, inspect onFoodEaten separately because it is a protected post-consumption hook rather than this return-valued override.", docs: "items/index.md" },
    Definition { source: "onFoodEaten", target: "Consumable#onConsume(ConsumeEffect) / Item#finishUsingItem(ItemStack, Level, LivingEntity)", category: "food_effects", status: "consume_effect_adapter_required", notes: "The 1.12.2 ItemFood hook runs after the food is consumed and is commonly overridden for custom status effects. Convert standard effects to ApplyStatusEffectsConsumeEffect with the original chance; arbitrary world/player mutations need a registered custom ConsumeEffect or finishUsingItem adapter.", docs: "items/index.md" },
    Definition { source: "getNBTShareTag", target: "DataComponents#CUSTOM_DATA / DataComponentType network codec", category: "networking", status: "component_codec_adapter_required", notes: "The 1.12.2 method supplies the stack's outgoing share payload. Move the state into an explicit persistent and network-synchronized DataComponentType; preserve which fields are synchronized to clients rather than copying all private NBT blindly.", docs: "items/datacomponents.md" },
    Definition { source: "readNBTShareTag", target: "DataComponents#CUSTOM_DATA / DataComponentType network codec", category: "networking", status: "component_codec_adapter_required", notes: "Translate the inbound NBTTagCompound into the same registered component schema used by getNBTShareTag. Preserve null handling and server/client ownership; do not implement a second independent codec.", docs: "items/datacomponents.md" },
    Definition { source: "updateItemStackNBT", target: "ItemStack#applyComponents(DataComponentPatch) / DataComponents#CUSTOM_DATA", category: "item_variants", status: "nbt_migration_adapter_required", notes: "This legacy loader hook mutates stack NBT before normal use. Recover only the fields it initializes and migrate them into typed data components or CUSTOM_DATA; retain registry lookups and defaulting behavior.", docs: "items/datacomponents.md" },
    Definition { source: "getUnlocalizedName", target: "Item#getDescriptionId() / Item#getDescriptionId(ItemStack)", category: "localization", status: "signature_adapter_required", notes: "The stackless and stack-sensitive legacy overloads map to the corresponding modern description-ID queries. Emit matching translation entries and preserve subtype-dependent key selection.", docs: "items/index.md" },
    Definition { source: "getUnlocalizedNameInefficiently", target: "Item#getName(ItemStack) -> Component", category: "localization", status: "signature_adapter_required", notes: "The legacy implementation translates the stack-specific unlocalized key into display text despite its misleading name. Map to the modern translatable Component and preserve any subtype-dependent getDescriptionId(ItemStack) override; do not map this to the raw translation-key getter.", docs: "items/index.md" },
    Definition { source: "isInCreativeTab", target: "BuildCreativeModeTabContentsEvent#getTabKey() / CreativeModeTab.DisplayItemsGenerator", category: "creative_inventory", status: "event_adapter_required", notes: "Translate the legacy protected per-tab membership predicate into modern tab-key gating. Preserve conditional exclusions for individual tabs while getSubItems supplies the actual stacks.", docs: "items/index.md" },
    Definition { source: "isMap", target: "ItemStack#has(DataComponents.MAP_ID) / MapItem behavior", category: "item_variants", status: "semantic_adapter_required", notes: "This legacy identity query distinguishes map items from ordinary items. Recover map-specific behavior with the MapItem type or MAP_ID component; avoid treating arbitrary custom map-like items as vanilla filled maps without checking their source logic.", docs: "items/datacomponents.md" },
    Definition { source: "ItemStack#getItem", target: "ItemStack#getItem()", category: "item_stack", status: "direct_api", notes: "The backing item remains directly accessible from the modern stack.", docs: "items/index.md" },
    Definition { source: "ItemStack#getCount", target: "ItemStack#getCount()", category: "item_stack", status: "direct_api", notes: "Read the stack count as mutable stack state, not as an item registration property.", docs: "items/index.md" },
    Definition { source: "ItemStack#stackSize", target: "ItemStack#getCount() / ItemStack#setCount(int) / grow(int) / shrink(int)", category: "item_stack", status: "automatic_expression_rewrite", notes: "The source-aware ItemStack translator rewrites typed field reads, assignment expressions, compound updates, and prefix/postfix increments where source method bodies are adapted; generated stack-limit overrides use the same translator. Other custom method bodies still need their own behavior adapter.", docs: "items/index.md" },
    Definition { source: "ItemStack#setCount", target: "ItemStack#setCount(int)", category: "item_stack", status: "direct_api", notes: "Mutates the count in place. Preserve zero-count EMPTY semantics and the caller's inventory insertion behavior.", docs: "items/index.md" },
    Definition { source: "ItemStack#grow", target: "ItemStack#grow(int)", category: "item_stack", status: "direct_api", notes: "Mutates the count in place. Preserve max-stack-size validation and any subsequent inventory insertion logic.", docs: "items/index.md" },
    Definition { source: "ItemStack#shrink", target: "ItemStack#shrink(int)", category: "item_stack", status: "direct_api", notes: "Mutates the count in place and can turn the stack into ItemStack.EMPTY. Preserve the caller's guards for negative amounts.", docs: "items/index.md" },
    Definition { source: "ItemStack#splitStack", target: "ItemStack#split(int)", category: "item_stack", status: "automatic_expression_rewrite", notes: "Typed source ItemStack receivers are rewritten for both splitStack and SRG func_77979_a, preserving the returned extracted copy and the mutation to the original stack. Unknown receiver types and unadapted method bodies are left unchanged. The shared rewriter currently runs in source-backed getItemStackLimit(ItemStack) recovery; arbitrary legacy method bodies are not yet routed through it.", docs: "items/index.md" },
    Definition { source: "ItemStack#func_77979_a", target: "ItemStack#split(int)", category: "item_stack", status: "automatic_expression_rewrite", notes: "SRG calls on typed source ItemStack receivers are rewritten to split(int), preserving both the extracted copy and the mutation to the source stack. Unknown receiver types and unadapted method bodies are left unchanged. The shared rewriter currently runs in source-backed getItemStackLimit(ItemStack) recovery; arbitrary legacy method bodies are not yet routed through it.", docs: "items/index.md" },
    Definition { source: "ItemStack#copy", target: "ItemStack#copy()", category: "item_stack", status: "direct_api", notes: "Preserve the difference between a copied mutable stack and reusing the original stack reference.", docs: "items/index.md" },
    Definition { source: "ItemStack#isEmpty", target: "ItemStack#isEmpty()", category: "item_stack", status: "direct_api", notes: "Treat ItemStack.EMPTY and zero-count stacks consistently; checking only whether the backing item is AIR is insufficient.", docs: "items/index.md" },
    Definition { source: "ItemStack#isStackable", target: "ItemStack#isStackable()", category: "item_stack", status: "direct_api", notes: "Preserves both item max-count and damageability rules; do not reduce it to getMaxStackSize() greater than one.", docs: "items/index.md" },
    Definition { source: "ItemStack#getMaxStackSize", target: "ItemStack#getMaxStackSize()", category: "item_stack", status: "direct_api", notes: "Use the effective stack-sensitive limit, including the modern MAX_STACK_SIZE component.", docs: "items/index.md" },
    Definition { source: "ItemStack#getItemDamage", target: "ItemStack#getDamageValue() / DataComponents#DAMAGE", category: "item_stack_durability", status: "component_adapter_required", notes: "Map to DAMAGE only when legacy metadata represents durability. Subtype metadata needs a separate CUSTOM_MODEL_DATA/model-dispatch migration.", docs: "items/datacomponents.md" },
    Definition { source: "ItemStack#setItemDamage", target: "Item#getItem().setDamage(ItemStack, int) / IItemExtension#setDamage(ItemStack, int)", category: "item_stack_durability", status: "automatic_expression_rewrite", notes: "Typed source ItemStack calls are rewritten through the backing item's NeoForge setDamage hook, preserving item-specific damage semantics and zero checking rather than writing DAMAGE directly. SRG func_77964_b is recognized. The shared rewriter currently runs in source-backed getItemStackLimit(ItemStack) recovery; arbitrary legacy method bodies are not yet routed through it.", docs: "items/datacomponents.md" },
    Definition { source: "ItemStack#func_77964_b", target: "Item#getItem().setDamage(ItemStack, int) / IItemExtension#setDamage(ItemStack, int)", category: "item_stack_durability", status: "automatic_expression_rewrite", notes: "SRG calls on typed ItemStack receivers are rewritten through the backing item's NeoForge setDamage hook. The shared rewriter currently runs in source-backed getItemStackLimit(ItemStack) recovery.", docs: "items/datacomponents.md" },
    Definition { source: "ItemStack#func_77964_b", target: "Item#getItem().setDamage(ItemStack, int) / IItemExtension#setDamage(ItemStack, int)", category: "item_stack_durability", status: "automatic_expression_rewrite", notes: "SRG calls on typed ItemStack receivers are rewritten through the backing item's NeoForge setDamage hook.", docs: "items/datacomponents.md" },
    Definition { source: "ItemStack#isItemDamaged", target: "ItemStack#isDamaged()", category: "item_stack_durability", status: "automatic_expression_rewrite", notes: "Typed calls are rewritten to isDamaged(), keeping current damage state distinct from damageability. SRG func_77951_h is recognized. The shared rewriter currently runs in source-backed getItemStackLimit(ItemStack) recovery; arbitrary legacy method bodies are not yet routed through it.", docs: "items/datacomponents.md" },
    Definition { source: "ItemStack#func_77951_h", target: "ItemStack#isDamaged()", category: "item_stack_durability", status: "automatic_expression_rewrite", notes: "SRG calls on typed ItemStack receivers are rewritten to isDamaged(). The shared rewriter currently runs in source-backed getItemStackLimit(ItemStack) recovery.", docs: "items/datacomponents.md" },
    Definition { source: "ItemStack#isItemStackDamageable", target: "ItemStack#isDamageableItem()", category: "item_stack_durability", status: "automatic_expression_rewrite", notes: "Typed calls are rewritten to isDamageableItem(), preserving the distinction between damageability and current damage. SRG func_77984_f is recognized. The shared rewriter currently runs in source-backed getItemStackLimit(ItemStack) recovery; arbitrary legacy method bodies are not yet routed through it.", docs: "items/datacomponents.md" },
    Definition { source: "ItemStack#func_77984_f", target: "ItemStack#isDamageableItem()", category: "item_stack_durability", status: "automatic_expression_rewrite", notes: "SRG calls on typed ItemStack receivers are rewritten to isDamageableItem(). The shared rewriter currently runs in source-backed getItemStackLimit(ItemStack) recovery.", docs: "items/datacomponents.md" },
    Definition { source: "ItemStack#getMaxDamage", target: "ItemStack#getMaxDamage()", category: "item_stack_durability", status: "direct_api", notes: "Use the stack-sensitive maximum durability query, which can reflect item extension behavior and per-stack MAX_DAMAGE components.", docs: "items/datacomponents.md" },
    Definition { source: "ItemStack#getTagCompound", target: "legacyGetTagCompound(ItemStack) -> nullable CompoundTag", category: "item_stack_data", status: "automatic_expression_rewrite", notes: "Typed source calls are rewritten through a helper that returns null when CUSTOM_DATA is absent and copies the stored tag when present. Read-only access is preserved; mutations through the returned legacy tag are rejected by this source adapter until translated to CUSTOM_DATA updates. SRG func_77978_p is recognized. The shared rewriter currently runs in source-backed getItemStackLimit(ItemStack) recovery; arbitrary legacy method bodies are not yet routed through it.", docs: "items/datacomponents.md" },
    Definition { source: "ItemStack#func_77978_p", target: "legacyGetTagCompound(ItemStack) -> nullable CompoundTag", category: "item_stack_data", status: "automatic_expression_rewrite", notes: "SRG calls on typed ItemStack receivers are rewritten through the null-preserving custom-tag helper; copied-tag mutation is not inferred.", docs: "items/datacomponents.md" },
    Definition { source: "ItemStack#setTagCompound", target: "ItemStack#set(DataComponents.CUSTOM_DATA, CustomData.of(CompoundTag))", category: "item_stack_data", status: "component_adapter_required", notes: "Replace only the free-form custom payload and preserve the other typed stack components when writing the modern component value.", docs: "items/datacomponents.md" },
    Definition { source: "ItemStack#setTagInfo", target: "ItemStack#update(DataComponents.CUSTOM_DATA, CustomData.EMPTY, UnaryOperator<CustomData>)", category: "item_stack_data", status: "component_adapter_required", notes: "Update the custom data component immutably and preserve the named key and tag type. Write the updated CustomData value back to the stack.", docs: "items/datacomponents.md" },
    Definition { source: "ItemStack#getOrCreateSubCompound", target: "DataComponents.CUSTOM_DATA#update / CustomData#update", category: "item_stack_data", status: "component_adapter_required", notes: "Create or retrieve a nested compound within CUSTOM_DATA while preserving root and sibling entries. Component updates must be written back rather than mutating an untracked copy.", docs: "items/datacomponents.md" },
    Definition { source: "ItemStack#getSubCompound", target: "ItemStack#get(DataComponents.CUSTOM_DATA) / CustomData#copyTag()", category: "item_stack_data", status: "component_adapter_required", notes: "Preserve null when the nested compound is absent and avoid exposing a mutable tag that bypasses component writeback.", docs: "items/datacomponents.md" },
    Definition { source: "ItemStack#hasTagCompound", target: "ItemStack#has(DataComponents.CUSTOM_DATA)", category: "item_stack_data", status: "direct_component_query", notes: "Checks specifically for free-form custom payload. Dedicated typed components do not imply CUSTOM_DATA exists.", docs: "items/datacomponents.md" },
    Definition { source: "ItemStack#writeToNBT", target: "ItemStack#save(HolderLookup.Provider, Tag)", category: "item_stack_data", status: "codec_adapter_required", notes: "Use registry-aware serialization and preserve the supplied output tag. Legacy unversioned stack NBT cannot be replaced by serializing only CUSTOM_DATA.", docs: "items/datacomponents.md" },
    Definition { source: "ItemStack#serializeNBT", target: "ItemStack#save(HolderLookup.Provider)", category: "item_stack_data", status: "codec_adapter_required", notes: "Serialize the full stack through registry-aware codecs so the item ID and every component are encoded correctly.", docs: "items/datacomponents.md" },
    Definition { source: "ItemStack#deserializeNBT", target: "ItemStack#parseOptional(HolderLookup.Provider, CompoundTag)", category: "item_stack_data", status: "codec_adapter_required", notes: "Parse through the registry-aware optional stack codec and preserve malformed/unknown item handling and all component values.", docs: "items/datacomponents.md" },
    Definition { source: "ItemStack#getDisplayName", target: "ItemStack#getHoverName() -> Component", category: "item_stack_text", status: "signature_adapter_required", notes: "Preserve the final displayed name, including a custom name component; use the backing Item's stack-sensitive name as the default.", docs: "items/index.md" },
    Definition { source: "ItemStack#setStackDisplayName", target: "ItemStack#setHoverName(Component.literal(String))", category: "item_stack_text", status: "automatic_expression_rewrite", notes: "Calls on typed ItemStack receivers are rewritten to a literal custom-name component. The original string expression is evaluated once; unknown receiver types are left unchanged. The shared rewriter currently runs in source-backed getItemStackLimit(ItemStack) recovery; arbitrary legacy method bodies are not yet routed through it.", docs: "items/index.md" },
    Definition { source: "ItemStack#func_151001_c", target: "ItemStack#setHoverName(Component.literal(String))", category: "item_stack_text", status: "automatic_expression_rewrite", notes: "SRG calls on typed ItemStack receivers are rewritten to a literal custom-name component. The shared rewriter currently runs in source-backed getItemStackLimit(ItemStack) recovery; arbitrary legacy method bodies are not yet routed through it.", docs: "items/index.md" },
    Definition { source: "ItemStack#clearCustomName", target: "ItemStack#resetHoverName()", category: "item_stack_text", status: "automatic_expression_rewrite", notes: "Calls on typed ItemStack receivers are rewritten to resetHoverName(), which removes only the custom name and retains unrelated stack data. Unknown receiver types remain unchanged. The shared rewriter currently runs in source-backed getItemStackLimit(ItemStack) recovery; arbitrary legacy method bodies are not yet routed through it.", docs: "items/index.md" },
    Definition { source: "ItemStack#func_135074_t", target: "ItemStack#resetHoverName()", category: "item_stack_text", status: "automatic_expression_rewrite", notes: "SRG calls on typed ItemStack receivers are rewritten to resetHoverName(). The shared rewriter currently runs in source-backed getItemStackLimit(ItemStack) recovery.", docs: "items/index.md" },
    Definition { source: "ItemStack#hasDisplayName", target: "ItemStack#hasCustomHoverName()", category: "item_stack_text", status: "automatic_expression_rewrite", notes: "Calls on typed ItemStack receivers are rewritten to hasCustomHoverName(), preserving the distinction between a custom name and the item's default name. SRG func_82837_s is recognized as well. The shared rewriter currently runs in source-backed getItemStackLimit(ItemStack) recovery; arbitrary legacy method bodies are not yet routed through it.", docs: "items/index.md" },
    Definition { source: "ItemStack#func_82837_s", target: "ItemStack#hasCustomHoverName()", category: "item_stack_text", status: "automatic_expression_rewrite", notes: "SRG calls on typed ItemStack receivers are rewritten to hasCustomHoverName(), preserving the custom-name-only query. The shared rewriter currently runs in source-backed getItemStackLimit(ItemStack) recovery; arbitrary legacy method bodies are not yet routed through it.", docs: "items/index.md" },
    Definition { source: "ItemStack#getTooltip", target: "ItemStack#getTooltipLines(Item.TooltipContext, Player, TooltipFlag)", category: "item_stack_text", status: "signature_adapter_required", notes: "Supply the modern tooltip context, optional player, and tooltip flags. Preserve advanced-tooltip and client/server context behavior.", docs: "items/index.md" },
    Definition { source: "ItemStack#hasEffect", target: "ItemStack#hasFoil()", category: "item_stack_rendering", status: "direct_api", notes: "Preserve the stack-specific glint predicate and custom foil behavior; the modern query accounts for enchantment and glint components.", docs: "items/index.md" },
    Definition { source: "ItemStack#getEnchantmentTagList", target: "ItemStack#getTagEnchantments()", category: "item_stack_enchanting", status: "component_adapter_required", notes: "This legacy getter reads stored enchantments from stack NBT. Use getTagEnchantments for the stored-tag view; gameplay enchantments may require IItemStackExtension#getAllEnchantments with a registry lookup.", docs: "items/datacomponents.md" },
    Definition { source: "ItemStack#addEnchantment", target: "ItemStack#enchant(Holder<Enchantment>, int)", category: "item_stack_enchanting", status: "signature_adapter_required", notes: "Resolve the legacy Enchantment to a registry Holder and preserve the stored level. Do not confuse stored tag enchantments with the effective gameplay enchantment set.", docs: "items/datacomponents.md" },
    Definition { source: "ItemStack#isItemEnchanted", target: "ItemStack#isEnchanted()", category: "item_stack_enchanting", status: "automatic_expression_rewrite", notes: "Typed calls are rewritten to isEnchanted(), preserving the check for stored enchantment data separately from enchantability. SRG func_77948_v is recognized. The shared rewriter currently runs in source-backed getItemStackLimit(ItemStack) recovery; arbitrary legacy method bodies are not yet routed through it.", docs: "items/datacomponents.md" },
    Definition { source: "ItemStack#func_77948_v", target: "ItemStack#isEnchanted()", category: "item_stack_enchanting", status: "automatic_expression_rewrite", notes: "SRG calls on typed ItemStack receivers are rewritten to isEnchanted().", docs: "items/datacomponents.md" },
    Definition { source: "ItemStack#isItemEnchantable", target: "ItemStack#isEnchantable()", category: "item_stack_enchanting", status: "automatic_expression_rewrite", notes: "Typed calls are rewritten to isEnchantable(), retaining the item-stack eligibility check rather than using an enchantment-specific primary-item predicate. SRG func_77956_u is recognized. The shared rewriter currently runs in source-backed getItemStackLimit(ItemStack) recovery; arbitrary legacy method bodies are not yet routed through it.", docs: "items/datacomponents.md" },
    Definition { source: "ItemStack#func_77956_u", target: "ItemStack#isEnchantable()", category: "item_stack_enchanting", status: "automatic_expression_rewrite", notes: "SRG calls on typed ItemStack receivers are rewritten to isEnchantable().", docs: "items/datacomponents.md" },
    Definition { source: "ItemStack#getRepairCost", target: "ItemStack#getOrDefault(DataComponents.REPAIR_COST, 0)", category: "item_stack_enchanting", status: "automatic_expression_rewrite", notes: "Typed source ItemStack calls are rewritten to the REPAIR_COST component getter with legacy zero-default semantics. SRG func_82838_A is recognized. The shared rewriter currently runs in source-backed getItemStackLimit(ItemStack) recovery; arbitrary legacy method bodies are not yet routed through it.", docs: "items/datacomponents.md" },
    Definition { source: "ItemStack#func_82838_A", target: "ItemStack#getOrDefault(DataComponents.REPAIR_COST, 0)", category: "item_stack_enchanting", status: "automatic_expression_rewrite", notes: "SRG calls on typed ItemStack receivers are rewritten to the REPAIR_COST getter with a zero default.", docs: "items/datacomponents.md" },
    Definition { source: "ItemStack#setRepairCost", target: "ItemStack#set(DataComponents.REPAIR_COST, int)", category: "item_stack_enchanting", status: "automatic_expression_rewrite", notes: "Typed source ItemStack calls are rewritten to set REPAIR_COST directly, without changing CUSTOM_DATA. SRG func_82841_c is recognized. The shared rewriter currently runs in source-backed getItemStackLimit(ItemStack) recovery; arbitrary legacy method bodies are not yet routed through it.", docs: "items/datacomponents.md" },
    Definition { source: "ItemStack#func_82841_c", target: "ItemStack#set(DataComponents.REPAIR_COST, int)", category: "item_stack_enchanting", status: "automatic_expression_rewrite", notes: "SRG calls on typed ItemStack receivers are rewritten to update the REPAIR_COST component.", docs: "items/datacomponents.md" },
    Definition { source: "ItemStack#canDestroy", target: "ItemStack#canBreakBlockInAdventureMode(BlockInWorld)", category: "item_stack_permissions", status: "signature_adapter_required", notes: "Build BlockInWorld from the original level, position, and state; preserve adventure-mode CAN_BREAK tag and predicate restrictions.", docs: "items/datacomponents.md" },
    Definition { source: "ItemStack#canPlaceOn", target: "ItemStack#canPlaceOnBlockInAdventureMode(BlockInWorld)", category: "item_stack_permissions", status: "signature_adapter_required", notes: "Build BlockInWorld from the original context and preserve adventure-mode CAN_PLACE_ON restrictions.", docs: "items/datacomponents.md" },
    Definition { source: "ItemStack#getDestroySpeed", target: "ItemStack#getDestroySpeed(BlockState)", category: "item_stack_tools", status: "direct_api", notes: "Keep the state-sensitive stack mining-speed path, including any data-component and backing Item extension behavior.", docs: "items/tools.md" },
    Definition { source: "ItemStack#canHarvestBlock", target: "ItemStack#isCorrectToolForDrops(BlockState)", category: "item_stack_tools", status: "direct_api", notes: "Translate the legacy harvest query to the modern correct-tool-for-drops predicate and keep it separate from mining speed.", docs: "items/tools.md" },
    Definition { source: "ItemStack#damageItem", target: "ItemStack#hurtAndBreak(int, LivingEntity, EquipmentSlot)", category: "item_stack_durability", status: "signature_adapter_required", notes: "Recover the actual equipment slot from the call context before adapting. Preserve item-break callbacks and the source's server-side authority.", docs: "items/datacomponents.md" },
    Definition { source: "ItemStack#hitEntity", target: "ItemStack#hurtEnemy(LivingEntity, Player)", category: "item_stack_combat", status: "signature_adapter_required", notes: "Translate target and attacker roles without swapping them and preserve the durability loss and success result.", docs: "items/index.md" },
    Definition { source: "ItemStack#interactWithEntity", target: "ItemStack#interactLivingEntity(Player, LivingEntity, InteractionHand)", category: "item_stack_interaction", status: "signature_adapter_required", notes: "Translate player, target living entity, and hand. Preserve PASS/SUCCESS/FAIL behavior and cancellation semantics.", docs: "items/interactionpipeline.md" },
    Definition { source: "ItemStack#onBlockDestroyed", target: "ItemStack#mineBlock(Level, BlockState, BlockPos, Player)", category: "item_stack_tools", status: "signature_adapter_required", notes: "Preserve the legacy world, state, position, and player context order as well as tool durability behavior.", docs: "items/tools.md" },
    Definition { source: "ItemStack#onCrafting", target: "ItemStack#onCraftedBy(Level, Player, int)", category: "item_stack_crafting", status: "signature_adapter_required", notes: "Translate the crafting level, player, and amount context. Keep this distinct from Item#onCraftedBy and creation callbacks.", docs: "items/index.md" },
    Definition { source: "ItemStack#onItemUse", target: "ItemStack#useOn(UseOnContext)", category: "item_stack_interaction", status: "signature_adapter_required", notes: "Build UseOnContext from level, player, hand, position, face, and hit offsets. Preserve InteractionResult semantics.", docs: "items/interactionpipeline.md" },
    Definition { source: "ItemStack#onItemUseFirst", target: "ItemStack#onItemUseFirst(UseOnContext)", category: "item_stack_interaction", status: "signature_adapter_required", notes: "This hook runs before normal block activation. PASS allows ordinary handling to continue; other results prevent it.", docs: "items/interactionpipeline.md" },
    Definition { source: "ItemStack#useItemRightClick", target: "ItemStack#use(Level, Player, InteractionHand)", category: "item_stack_interaction", status: "signature_adapter_required", notes: "Translate level, player, and hand and preserve both the returned stack and InteractionResultHolder semantics.", docs: "items/interactionpipeline.md" },
    Definition { source: "ItemStack#onItemUseFinish", target: "ItemStack#finishUsingItem(Level, LivingEntity)", category: "item_stack_use", status: "signature_adapter_required", notes: "Preserve the consumed stack result and all finish-use effects. This is distinct from early releaseUsing/onPlayerStoppedUsing.", docs: "items/index.md" },
    Definition { source: "ItemStack#onPlayerStoppedUsing", target: "ItemStack#releaseUsing(Level, LivingEntity, int)", category: "item_stack_use", status: "signature_adapter_required", notes: "Preserve the remaining-use countdown and distinguish early release from finishUsingItem. Do not substitute elapsed charge ticks for timeLeft.", docs: "items/index.md" },
    Definition { source: "ItemStack#getItemUseAction", target: "ItemStack#getUseAnimation()", category: "item_stack_use", status: "enum_adapter_required", notes: "Translate legacy EnumAction to UseAnim and preserve stack-sensitive animation selection by the backing Item.", docs: "items/index.md" },
    Definition { source: "ItemStack#getMaxItemUseDuration", target: "ItemStack#getUseDuration(LivingEntity)", category: "item_stack_use", status: "signature_adapter_required", notes: "Supply the living-entity context and preserve the legacy use-duration countdown convention.", docs: "items/index.md" },
    Definition { source: "ItemStack#getAnimationsToGo", target: "ItemStack#getPopTime()", category: "item_stack_animation", status: "direct_api", notes: "Preserve remaining inventory pop-animation ticks; this is not an item use-duration or entity-age counter.", docs: "items/index.md" },
    Definition { source: "ItemStack#setAnimationsToGo", target: "ItemStack#setPopTime(int)", category: "item_stack_animation", status: "direct_api", notes: "Set the remaining inventory pop-animation ticks on the modern stack.", docs: "items/index.md" },
    Definition { source: "ItemStack#getItemFrame", target: "ItemStack#getFrame()", category: "item_stack_entity", status: "direct_api", notes: "Retrieve the frame entity representation attached to the stack and handle null when it is not displayed in an item frame.", docs: "items/index.md" },
    Definition { source: "ItemStack#isOnItemFrame", target: "ItemStack#isFramed()", category: "item_stack_entity", status: "direct_api", notes: "Preserve the distinction between a stack associated with an item frame and a stack merely located near one.", docs: "items/index.md" },
    Definition { source: "ItemStack#getCapability", target: "IItemStackExtension#getCapability(ItemCapability<T, C>, C)", category: "item_stack_capabilities", status: "capability_adapter_required", notes: "Translate Forge Capability and EnumFacing context to a registered NeoForge ItemCapability and its context. Preserve null when no provider exists.", docs: "inventories/capabilities.md" },
    Definition { source: "ItemStack#hasCapability", target: "IItemStackExtension#getCapability(ItemCapability<T, C>, C) != null", category: "item_stack_capabilities", status: "capability_adapter_required", notes: "Query the modern capability without creating or mutating provider state; preserve the old boolean null-check semantics.", docs: "inventories/capabilities.md" },
    Definition { source: "ItemStack#removeSubCompound", target: "ItemStack#update(DataComponents.CUSTOM_DATA, CustomData.EMPTY, value -> value.remove(key))", category: "item_stack_data", status: "component_adapter_required", notes: "Remove only the named nested compound from CUSTOM_DATA, preserve siblings, and write the updated immutable CustomData value back to the stack.", docs: "items/datacomponents.md" },
    Definition { source: "ItemStack#getUnlocalizedName", target: "ItemStack#getItem().getDescriptionId(ItemStack)", category: "item_stack_text", status: "signature_adapter_required", notes: "The legacy getter returns a stack-specific translation key rather than rendered display text. Preserve subtype-dependent keys through Item#getDescriptionId(ItemStack) and keep it distinct from getHoverName().", docs: "items/index.md" },
    Definition { source: "ItemStack#getTextComponent", target: "ItemStack#getHoverName() -> Component", category: "item_stack_text", status: "signature_adapter_required", notes: "Preserve the stack's final translatable or custom display name as a Component, including CUSTOM_NAME behavior.", docs: "items/index.md" },
    Definition { source: "ItemStack#setTranslatableName", target: "ItemStack#setHoverName(Component.translatable(String))", category: "item_stack_text", status: "automatic_expression_rewrite", notes: "Calls on typed ItemStack receivers are rewritten to a translatable custom-name component. The original string expression is evaluated once; unknown receiver types are left unchanged. The shared rewriter currently runs in source-backed getItemStackLimit(ItemStack) recovery; arbitrary legacy method bodies are not yet routed through it.", docs: "items/index.md" },
    Definition { source: "ItemStack#func_190924_f", target: "ItemStack#setHoverName(Component.translatable(String))", category: "item_stack_text", status: "automatic_expression_rewrite", notes: "SRG calls on typed ItemStack receivers are rewritten to a translatable custom-name component. The shared rewriter currently runs in source-backed getItemStackLimit(ItemStack) recovery; arbitrary legacy method bodies are not yet routed through it.", docs: "items/index.md" },
    Definition { source: "ItemStack#updateAnimation", target: "ItemStack#inventoryTick(Level, Entity, int, boolean)", category: "item_stack_animation", status: "signature_adapter_required", notes: "Translate world/entity/inventory-slot/selected context to the modern inventory tick method. Preserve whether this stack is currently selected and do not call this client-only animation helper as an unconditional server tick.", docs: "items/index.md" },
    Definition { source: "ItemStack#areItemsEqual", target: "ItemStack.isSameItem(ItemStack, ItemStack) + explicit DAMAGE/CUSTOM_MODEL_DATA comparison", category: "item_stack_comparison", status: "semantic_adapter_required", notes: "Forge 1.12 compares the backing item and metadata/damage but ignores stack count and tag data. Modern isSameItem compares item identity only; preserve legacy metadata by comparing DAMAGE for durable items or CUSTOM_MODEL_DATA/subtype state for metadata-based items.", docs: "items/datacomponents.md" },
    Definition { source: "ItemStack#areItemsEqualIgnoreDurability", target: "ItemStack.isSameItem(ItemStack, ItemStack) + conditional subtype/DAMAGE comparison", category: "item_stack_comparison", status: "semantic_adapter_required", notes: "For damageable stacks the legacy method ignores durability; for non-damageable subtype stacks it still compares metadata. Retain this conditional behavior rather than using isSameItemSameComponents unconditionally.", docs: "items/datacomponents.md" },
    Definition { source: "ItemStack#areItemStacksEqual", target: "ItemStack.matches(ItemStack, ItemStack)", category: "item_stack_comparison", status: "automatic_expression_rewrite", notes: "Calls with exactly two typed ItemStack variables are rewritten to ItemStack.matches, preserving full count/item/damage/component equality and both-empty behavior. Computed expressions and unknown argument types remain unchanged. The shared rewriter currently runs in source-backed getItemStackLimit(ItemStack) recovery; arbitrary legacy method bodies are not yet routed through it.", docs: "items/datacomponents.md" },
    Definition { source: "ItemStack#areItemStackTagsEqual", target: "DataComponentPatch / DataComponentMap equality adapter", category: "item_stack_comparison", status: "component_adapter_required", notes: "The legacy helper compares only the root stack NBTTagCompound, not item identity or count. Rebuild the comparable legacy-tag view from all migrated data components and CUSTOM_DATA; comparing CUSTOM_DATA alone would omit tags moved into typed components.", docs: "items/datacomponents.md" },
    Definition { source: "ItemStack#areItemStackShareTagsEqual", target: "Network-synchronized DataComponentType codec projection equality", category: "item_stack_comparison", status: "network_adapter_required", notes: "This Forge helper compares the Item#getNBTShareTag payload, not the full private root NBT. Preserve that visibility boundary by comparing only the data components selected for client synchronization; do not serialize or compare private server-only custom data.", docs: "items/datacomponents.md" },
    Definition { source: "ItemStack#areItemStacksEqualUsingNBTShareTag", target: "ItemStack.matches(ItemStack, ItemStack) + network-synchronized component projection", category: "item_stack_comparison", status: "network_adapter_required", notes: "Preserve full-stack equality semantics but replace the root NBT/capability portion with the share-visible component projection. This is specifically for stacks transferred server-to-client and must not compare server-only state.", docs: "items/datacomponents.md" },
    Definition { source: "ItemStack#isItemEqual", target: "ItemStack.isSameItem(ItemStack, ItemStack) + explicit DAMAGE/CUSTOM_MODEL_DATA comparison", category: "item_stack_comparison", status: "semantic_adapter_required", notes: "Legacy instance comparison checks item identity and metadata/damage without count or tag equality. Preserve subtype metadata separately from real durability.", docs: "items/datacomponents.md" },
    Definition { source: "ItemStack#isItemEqualIgnoreDurability", target: "ItemStack.isSameItem(ItemStack, ItemStack) + conditional subtype comparison", category: "item_stack_comparison", status: "semantic_adapter_required", notes: "Ignore damage only when the legacy stack is damageable; for non-damageable stacks continue comparing metadata. Use the actual source stack's damageability rule.", docs: "items/datacomponents.md" },
    Definition { source: "ItemStack#doesSneakBypassUse", target: "IItemExtension#doesSneakBypassUse(ItemStack, LevelReader, BlockPos, Player) -> boolean", category: "item_stack_interaction", status: "signature_adapter_required", notes: "This stack wrapper delegates to the backing Item hook. Translate IBlockAccess to LevelReader and preserve the world, position, player, and stack context; retain the legacy behavior when no player is present.", docs: "items/interactionpipeline.md" },
    Definition { source: "ItemStack#getHasSubtypes", target: "DataComponents#CUSTOM_MODEL_DATA / item model dispatch", category: "item_variants", status: "resource_adapter_required", notes: "The legacy boolean identifies metadata-driven variants, not durability. Modern ItemStack has no has-subtypes flag; recover the actual subtype values and generate explicit custom-model-data/model-dispatch cases.", docs: "items/datacomponents.md" },
    Definition { source: "ItemStack#getMetadata", target: "ItemStack#getDamageValue() / DataComponents#CUSTOM_MODEL_DATA / item model dispatch", category: "item_variants", status: "semantic_adapter_required", notes: "The old accessor delegates to Item#getMetadata and may translate or normalize the raw stack damage. Preserve the backing Item's transformation; distinguish real wear from subtype metadata before selecting DAMAGE or CUSTOM_MODEL_DATA.", docs: "items/datacomponents.md" },
    Definition { source: "ItemStack#getRarity", target: "ItemStack#getRarity()", category: "item_stack_text", status: "direct_api", notes: "Preserve stack-sensitive rarity and custom Forge rarity formatting; built-in Rarity alone cannot represent arbitrary legacy IRarity formatting.", docs: "items/index.md" },
    Definition { source: "ItemStack#getAttributeModifiers", target: "ItemStack#forEachModifier(EquipmentSlot, BiConsumer<Holder<Attribute>, AttributeModifier>)", category: "item_stack_attributes", status: "collection_adapter_required", notes: "The legacy method returns a slot-filtered Multimap. Collect the modern slot-aware modifier callbacks into an equivalent view, preserving attribute holders, UUIDs, amounts, operations, and component-provided modifiers.", docs: "items/tools.md" },
    Definition { source: "ItemStack#addAttributeModifier", target: "DataComponents#ATTRIBUTE_MODIFIERS / ItemAttributeModifiers.Builder", category: "item_stack_attributes", status: "component_adapter_required", notes: "Translate attribute name, UUID, amount, operation, and equipment slot into typed ItemAttributeModifiers. Preserve whether the old call replaces, merges, or appends modifiers and avoid double-applying base item modifiers.", docs: "items/tools.md" },
    Definition { source: "ItemStack#attemptDamageItem", target: "ItemStack#hurtAndBreak(int, ServerLevel, ServerPlayer, Consumer<Item>)", category: "item_stack_durability", status: "randomness_adapter_required", notes: "The legacy method accepts an explicit Random and returns whether the stack broke. Modern hurtAndBreak performs the unbreaking roll internally and uses a break callback; if the caller relies on a seeded Random or the boolean result, retain a dedicated adapter rather than replacing it with a blind call.", docs: "items/datacomponents.md" },
    Definition { source: "ItemStack#setItemFrame", target: "ItemStack#setEntityRepresentation(Entity)", category: "item_stack_entity", status: "signature_adapter_required", notes: "Translate the legacy ItemFrame reference to the modern entity-representation association. Preserve null clearing and avoid retaining stale frame entities after an item is removed.", docs: "items/index.md" },
    Definition { source: "ItemStack#areCapsCompatible", target: "Registered ItemCapability state compatibility adapter / component patch compatibility", category: "item_stack_capabilities", status: "capability_adapter_required", notes: "Forge compares serialized capability state between two stacks to decide merge compatibility. NeoForge capabilities are registered providers, not a universal equality map; explicitly compare each relevant provider's serialized data or migrate merge-relevant state into typed components. Do not assume ItemStack.matches covers opaque capability state.", docs: "inventories/capabilities.md" },
    Definition { source: "ItemStack#canEditBlocks", target: "ItemStack#getItem().canItemEditBlocks() / player block-edit permission adapter", category: "item_stack_permissions", status: "event_adapter_required", notes: "The legacy stack delegates to the backing Item's canItemEditBlocks flag, which bypasses normal player block-edit restrictions. Preserve this as a narrow block-edit permission adapter; do not globally grant player build permission or confuse it with adventure-mode CAN_DESTROY/CAN_PLACE_ON tags.", docs: "items/interactionpipeline.md" },
    Definition { source: "ItemStack#getIsItemStackEqual", target: "ItemStack.matches(ItemStack, ItemStack)", category: "item_stack_comparison", status: "client_only_semantic_adapter", notes: "This Forge 1.8.9 instance method is annotated client-only and calling it from common/dedicated-server code can crash. Preserve the count, backing Item, metadata/damage, and NBT equality semantics through the modern full-stack matches helper, but only where the source use is client-side; server/common callers must use a side-safe comparison path instead.", docs: "items/datacomponents.md" },
    Definition { source: "ItemStack#getItemDamageForDisplay", target: "IItemExtension#getDamage(ItemStack) / Item#getBarWidth(ItemStack)", category: "item_stack_durability", status: "semantic_adapter_required", notes: "The legacy value is the displayed damage quantity, which may be customized by the backing Item and is not always raw DAMAGE. Preserve Item#getDisplayDamage behavior in the adapter; the bar's width is a separate modern query.", docs: "items/datacomponents.md" },
    Definition { source: "ItemStack#getItemSpriteNumber", target: "Item model atlas / ResourceLocation model resource", category: "item_stack_rendering", status: "resource_adapter_required", notes: "The legacy 0/1 sprite-atlas integer has no modern runtime equivalent. Resolve the old items-versus-blocks atlas selection into the correct model and texture resource; do not carry the numeric atlas ID forward.", docs: "items/index.md" },
    Definition { source: "ItemStack#getIconIndex", target: "Item model dispatch / ItemStack#getItem() model lookup", category: "item_stack_rendering", status: "resource_adapter_required", notes: "Legacy icon lookup delegates to the backing Item and may depend on metadata or render pass. Convert it to explicit modern model dispatch or a custom ItemModel; preserve item-specific texture overrides and tint indices.", docs: "items/index.md" },
    Definition { source: "ItemStack#getStrVsBlock", target: "ItemStack#getDestroySpeed(BlockState)", category: "item_stack_tools", status: "signature_adapter_required", notes: "The old stack query accepts only Block; resolve the appropriate target BlockState without losing block metadata/state variants and preserve custom stack mining-speed logic.", docs: "items/tools.md" },
    Definition { source: "ItemStack#getChatComponent", target: "ItemStack#getHoverName() / ItemStack#getDisplayName()", category: "item_stack_text", status: "signature_adapter_required", notes: "The legacy IChatComponent includes the stack's display name and hover item-tooltip payload. Construct a translatable/custom Component and preserve the show-item hover event with the correct serialized stack contents.", docs: "items/index.md" },
    Definition { source: "ItemStack#setItem", target: "Construct replacement ItemStack(Item, count) and migrate compatible DataComponents", category: "item_stack", status: "replacement_adapter_required", notes: "Modern ItemStack does not expose an in-place backing-item setter. Replace the stack reference while preserving count and only those components/NBT values that remain valid for the new item; update the owning inventory slot or hand.", docs: "items/index.md" },
    Definition { source: "ItemStack#copyItemStack", target: "ItemStack#copy() with null-preserving wrapper", category: "item_stack", status: "automatic_expression_rewrite", notes: "Calls with a single typed ItemStack variable are rewritten to a null-preserving stack.copy() expression. Complex expressions are left unchanged to avoid evaluating side effects twice. The shared rewriter currently runs in source-backed getItemStackLimit(ItemStack) recovery; arbitrary legacy method bodies are not yet routed through it.", docs: "items/index.md" },
    Definition { source: "ItemStack#loadItemStackFromNBT", target: "ItemStack#parseOptional(HolderLookup.Provider, CompoundTag)", category: "item_stack_data", status: "codec_adapter_required", notes: "This static 1.8.9 loader returns a stack from serialized NBT. Use the registry-aware optional parser and preserve null/empty behavior for malformed or unknown item IDs.", docs: "items/datacomponents.md" },
    Definition { source: "ItemStack#readFromNBT", target: "ItemStack#parseOptional(HolderLookup.Provider, CompoundTag)", category: "item_stack_data", status: "replacement_adapter_required", notes: "The old instance method mutates an existing stack from NBT; modern parsing creates a new stack. Replace the owning inventory/hand reference with the parsed stack and preserve identity-sensitive call-site behavior.", docs: "items/datacomponents.md" },
    Definition { source: "ItemStack#tryPlaceItemIntoWorld", target: "ItemStack#useOn(UseOnContext)", category: "item_stack_interaction", status: "signature_adapter_required", notes: "This is the older 1.7.10 name for the block-use path that later appears as onItemUse. Preserve level, player, position, face, hit offsets, and the legacy boolean-to-InteractionResult mapping.", docs: "items/interactionpipeline.md" }
];

fn property_call_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| crate::parsing::regex_cache::cached_regex(
        r"\b(?P<name>setMaxDamage|setMaxStackSize|setNoRepair|setContainerItem|setPotionEffect|setAlwaysEdible|setTileEntityItemStackRenderer|setHasSubtypes|setFull3D|setCreativeTab|setUnlocalizedName|setHarvestLevel|addPropertyOverride|setTextureName)\s*\("
    ).expect("static legacy item property-call regex"))
}

fn registry_lookup_call_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| crate::parsing::regex_cache::cached_regex(
        r"\b(?:net\.minecraft\.item\.)?Item\s*\.\s*(?P<name>getByNameOrId|getIdFromItem|getItemById|getItemFromBlock)\s*\("
    ).expect("static legacy Item registry lookup call regex"))
}


fn item_stack_variable_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| crate::parsing::regex_cache::cached_regex(
        r"\b(?:final\s+)?(?:net\.minecraft\.item\.)?ItemStack\s+(?P<name>[A-Za-z_$][A-Za-z0-9_$]*)\b"
    ).expect("static ItemStack variable declaration regex"))
}

fn item_stack_method_call_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| crate::parsing::regex_cache::cached_regex(
        r"\b(?P<receiver>(?:this\s*\.\s*)?[A-Za-z_$][A-Za-z0-9_$]*)\s*\.\s*(?P<name>addEnchantment|canDestroy|canPlaceOn|clearCustomName|copy|damageItem|getAnimationsToGo|getCapability|getCount|getDestroySpeed|getDisplayName|getEnchantmentTagList|getIsItemStackEqual|getItem|getItemDamage|getItemFrame|getItemUseAction|getMaxDamage|getMaxItemUseDuration|getMaxStackSize|getOrCreateSubCompound|getRarity|getRepairCost|getSubCompound|getTagCompound|func_77978_p|getTooltip|getTextComponent|getUnlocalizedName|removeSubCompound|updateAnimation|setTranslatableName|getItemDamageForDisplay|getItemSpriteNumber|getIconIndex|getStrVsBlock|getChatComponent|setItem|readFromNBT|tryPlaceItemIntoWorld|addAttributeModifier|attemptDamageItem|areCapsCompatible|canEditBlocks|doesSneakBypassUse|getAttributeModifiers|getHasSubtypes|getMetadata|getRarity|isItemEqual|isItemEqualIgnoreDurability|grow|hasCapability|hasDisplayName|hasEffect|hasTagCompound|func_82837_s|clearCustomName|func_135074_t|hitEntity|interactWithEntity|isEmpty|isItemDamaged|func_77951_h|isItemEnchantable|func_77956_u|isItemEnchanted|func_77948_v|isItemStackDamageable|func_77984_f|isOnItemFrame|isStackable|onBlockDestroyed|onCrafting|onItemUse|onItemUseFinish|onItemUseFirst|onPlayerStoppedUsing|serializeNBT|setAnimationsToGo|setCount|setItemDamage|func_77964_b|func_82838_A|setRepairCost|func_82841_c|setStackDisplayName|func_151001_c|setTranslatableName|func_190924_f|setTagCompound|setTagInfo|setItemFrame|shrink|func_77979_a|splitStack|useItemRightClick|writeToNBT|deserializeNBT)\s*\("
    ).expect("static ItemStack method-call regex"))
}


fn item_stack_static_call_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| crate::parsing::regex_cache::cached_regex(
        r"\b(?:net\.minecraft\.item\.)?ItemStack\s*\.\s*(?P<name>areItemsEqual|areItemsEqualIgnoreDurability|areItemStacksEqual|areItemStackTagsEqual|areItemStackShareTagsEqual|areItemStacksEqualUsingNBTShareTag|copyItemStack|loadItemStackFromNBT)\s*\("
    ).expect("static ItemStack comparison helper regex"))
}

fn item_stack_size_field_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| crate::parsing::regex_cache::cached_regex(
        r"\b(?P<receiver>(?:this\s*\.\s*)?[A-Za-z_$][A-Za-z0-9_$]*)\s*\.\s*(?:stackSize|field_77994_a)\b"
    ).expect("static ItemStack stack-size field regex"))
}

fn declaration_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| crate::parsing::regex_cache::cached_regex(
        r"(?m)^[ \t]*(?:(?:@[A-Za-z_$][A-Za-z0-9_$.]*(?:\([^)]*\))?)[ \t]*\r?\n[ \t]*)*(?:(?:public|protected|private)\s+)(?:(?:static|final|synchronized|native|abstract)\s+)*(?:<[^>\r\n]+>\s*)?[A-Za-z_$][A-Za-z0-9_$.<>\[\], ?]*[ \t]+(?P<name>[A-Za-z_$][A-Za-z0-9_$]*)[ \t]*\("
    ).expect("static legacy item method declaration regex"))
}

pub fn item_method_dictionary() -> Vec<ItemMethodMapping> {
    DEFINITIONS.iter().map(to_mapping).collect()
}

/// Map declared method overrides only; ordinary invocations are ignored.
pub fn map_legacy_item_methods(source: &str) -> Vec<ItemMethodMapping> {
    let declared: BTreeSet<String> = declaration_regex()
        .captures_iter(source)
        .filter_map(|capture| capture.name("name").map(|value| value.as_str().to_owned()))
        .collect();
    // These legacy Item methods are often invoked from constructors rather than
    // overridden. Track the calls as well so their property migrations are visible.
    let property_calls: BTreeSet<String> = property_call_regex()
        .captures_iter(source)
        .filter_map(|capture| capture.name("name").map(|value| value.as_str().to_owned()))
        .collect();
    // Static Item registry helpers are commonly called rather than overridden.
    // Only accept explicitly Item-qualified calls to avoid matching unrelated helpers.
    let registry_calls: BTreeSet<String> = registry_lookup_call_regex()
        .captures_iter(source)
        .filter_map(|capture| capture.name("name").map(|value| value.as_str().to_owned()))
        .collect();

    // Track calls made on variables whose declared type is ItemStack. This
    // keeps similarly named methods on unrelated receivers out of the report.
    let item_stack_variables: BTreeSet<String> = item_stack_variable_regex()
        .captures_iter(source)
        .filter_map(|capture| capture.name("name").map(|value| value.as_str().to_owned()))
        .collect();
    let item_stack_calls: BTreeSet<String> = item_stack_method_call_regex()
        .captures_iter(source)
        .filter(|capture| capture.name("receiver")
            .map(|value| {
                let receiver: String = value.as_str().chars().filter(|ch| !ch.is_whitespace()).collect();
                let variable = receiver.strip_prefix("this.").unwrap_or(&receiver);
                item_stack_variables.contains(variable)
            })
            .unwrap_or(false))
        .filter_map(|capture| capture.name("name")
            .map(|value| format!("ItemStack#{}", value.as_str())))
        .collect();

    let item_stack_static_calls: BTreeSet<String> = item_stack_static_call_regex()
        .captures_iter(source)
        .filter_map(|capture| capture.name("name")
            .map(|value| format!("ItemStack#{}", value.as_str())))
        .collect();

    let item_stack_size_field_accesses = item_stack_size_field_regex()
        .captures_iter(source)
        .filter(|capture| capture.name("receiver")
            .map(|value| {
                let receiver: String = value.as_str().chars().filter(|ch| !ch.is_whitespace()).collect();
                let variable = receiver.strip_prefix("this.").unwrap_or(&receiver);
                item_stack_variables.contains(variable)
            })
            .unwrap_or(false))
        .map(|_| "ItemStack#stackSize".to_owned())
        .collect::<BTreeSet<_>>();

    DEFINITIONS.iter()
        .filter(|definition| declared.contains(definition.source)
            || property_calls.contains(definition.source)
            || registry_calls.contains(definition.source)
            || item_stack_calls.contains(definition.source)
            || item_stack_static_calls.contains(definition.source)
            || item_stack_size_field_accesses.contains(definition.source))
        .map(to_mapping)
        .collect()
}

fn to_mapping(definition: &Definition) -> ItemMethodMapping {
    ItemMethodMapping {
        source_method: definition.source.to_owned(),
        target_api: definition.target.to_owned(),
        category: definition.category.to_owned(),
        conversion_status: definition.status.to_owned(),
        notes: definition.notes.to_owned(),
        documentation_path: definition.docs.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_legacy_item_stack_size_field_reads_and_writes() {
        let mappings = map_legacy_item_methods(r#"
            class StackUser {
                void update(ItemStack stack, int amount) {
                    int before = stack.stackSize;
                    stack.stackSize = amount;
                    stack.stackSize += 2;
                    stack.stackSize--;
                }
            }
        "#);
        let mapping = mappings.iter().find(|entry| entry.source_method == "ItemStack#stackSize")
            .expect("direct stackSize field use should be tracked");
        assert_eq!(mapping.target_api, "ItemStack#getCount() / ItemStack#setCount(int) / grow(int) / shrink(int)");
        assert_eq!(mapping.conversion_status, "automatic_expression_rewrite");
    }

    #[test]
    fn maps_srg_itemstack_split_alias_as_an_automatic_rewrite() {
        let mappings = map_legacy_item_methods(r#"
            class Splitter {
                void split(ItemStack stack, int amount) {
                    ItemStack extracted = stack.func_77979_a(amount);
                }
            }
        "#);
        let mapping = mappings.iter()
            .find(|entry| entry.source_method == "ItemStack#func_77979_a")
            .expect("typed SRG ItemStack split call should be tracked");
        assert_eq!(mapping.target_api, "ItemStack#split(int)");
        assert_eq!(mapping.conversion_status, "automatic_expression_rewrite");
    }

    #[test]
    fn dictionary_covers_item_method_families() {
        let names: BTreeSet<String> = item_method_dictionary().into_iter()
            .map(|entry| entry.source_method).collect();
        for expected in [
            "onItemRightClick", "onItemUse", "onUpdate", "onItemUseFinish",
            "getItemUseAction", "getMaxItemUseDuration", "hitEntity",
            "onBlockDestroyed", "addInformation", "getArmorTexture",
            "onEntityItemUpdate", "getIsRepairable", "getItemBurnTime",
            "getItemAttributeModifiers", "onArmorTick", "hasCustomEntity",
            "getMaxDamage", "getItemStackLimit", "getDamageVsEntity",
            "getHealAmount", "getSaturationModifier",
            "onPlayerStoppedUsing", "getToolClasses", "getHarvestLevel",
            "getArmorModel", "getColorFromItemStack", "getIcon", "getIconIndex",
            "shouldCauseReequipAnimation", "isBookEnchantable", "isRepairable",
            "onHorseArmorTick", "createEntity",
            "canContinueUsing", "canDisableShield", "canApplyAtEnchantingTable",
            "canDestroyBlockInCreative", "canItemEditBlocks", "getHighlightTip",
            "getCreatorModId", "getSubItems", "getCreativeTab", "getCreativeTabs",
            "getFontRenderer", "getSmeltingExperience", "getDamage", "setDamage",
            "isDamaged", "isDamageable", "getXpRepairRatio", "isValidArmor",
            "getEquipmentSlot", "isBeaconPayment", "setTileEntityItemStackRenderer",
            "getTileEntityItemStackRenderer", "setTileEntityItemStackRenderer",
            "getHorseArmorType", "getHorseArmorTexture", "getMetadata",
            "itemInteractionForEntity", "isEnchantable", "getRarity", "getForgeRarity",
            "getHasSubtypes", "setHasSubtypes", "isFull3D", "setFull3D",
            "shouldRotateAroundWhenRendering", "shouldCauseBlockBreakReset",
            "renderHelmetOverlay", "getAnimationParameters",
            "getNBTShareTag", "readNBTShareTag", "updateItemStackNBT",
            "getUnlocalizedName", "getUnlocalizedNameInefficiently", "isInCreativeTab", "isMap",
            "getPotionEffect", "isPotionIngredient", "isItemTool", "setTextureName",
            "getIconFromDamage", "getIconFromDamageForRenderPass", "getRenderPasses",
            "requiresMultipleRenderPasses", "registerIcons", "getIconString", "getSpriteNumber",
            "onEaten", "onFoodEaten",
            "getArmorMaterial", "hasColor", "getColor", "setColor", "removeColor", "hasOverlay",
            "isWolfsFavoriteMeat", "isShield",
            "getMovingObjectPositionFromPlayer", "getChestGenBase",
            "getDefaultInstance", "getDestroySpeed", "getDigSpeed",
            "getDisplayDamage",
            "getByNameOrId", "getIdFromItem", "getItemById", "getItemFromBlock",
            "ItemStack#getItem", "ItemStack#getCount", "ItemStack#setCount", "ItemStack#stackSize",
            "ItemStack#grow", "ItemStack#shrink", "ItemStack#splitStack", "ItemStack#copy",
            "ItemStack#isEmpty", "ItemStack#isStackable", "ItemStack#getMaxStackSize",
            "ItemStack#getItemDamage", "ItemStack#setItemDamage", "ItemStack#isItemDamaged",
            "ItemStack#isItemStackDamageable", "ItemStack#getMaxDamage",
            "ItemStack#getTagCompound", "ItemStack#setTagCompound", "ItemStack#setTagInfo",
            "ItemStack#getOrCreateSubCompound", "ItemStack#getSubCompound", "ItemStack#hasTagCompound",
            "ItemStack#writeToNBT", "ItemStack#serializeNBT", "ItemStack#deserializeNBT",
            "ItemStack#getDisplayName", "ItemStack#setStackDisplayName", "ItemStack#clearCustomName",
            "ItemStack#hasDisplayName", "ItemStack#getTooltip", "ItemStack#hasEffect",
            "ItemStack#getEnchantmentTagList", "ItemStack#addEnchantment",
            "ItemStack#isItemEnchanted", "ItemStack#isItemEnchantable", "ItemStack#getRepairCost",
            "ItemStack#setRepairCost", "ItemStack#canDestroy", "ItemStack#canPlaceOn",
            "ItemStack#getDestroySpeed", "ItemStack#canHarvestBlock", "ItemStack#damageItem",
            "ItemStack#hitEntity", "ItemStack#interactWithEntity", "ItemStack#onBlockDestroyed",
            "ItemStack#onCrafting", "ItemStack#onItemUse", "ItemStack#onItemUseFirst",
            "ItemStack#useItemRightClick", "ItemStack#onItemUseFinish", "ItemStack#onPlayerStoppedUsing",
            "ItemStack#getItemUseAction", "ItemStack#getMaxItemUseDuration",
            "ItemStack#getAnimationsToGo", "ItemStack#setAnimationsToGo",
            "ItemStack#getItemFrame", "ItemStack#isOnItemFrame",
            "ItemStack#getCapability", "ItemStack#hasCapability",
            "ItemStack#removeSubCompound", "ItemStack#getUnlocalizedName",
            "ItemStack#getTextComponent", "ItemStack#setTranslatableName", "ItemStack#updateAnimation",
            "ItemStack#areItemsEqual", "ItemStack#areItemsEqualIgnoreDurability",
            "ItemStack#areItemStacksEqual", "ItemStack#areItemStackTagsEqual",
            "ItemStack#areItemStackShareTagsEqual", "ItemStack#areItemStacksEqualUsingNBTShareTag",
            "ItemStack#isItemEqual", "ItemStack#isItemEqualIgnoreDurability",
            "ItemStack#doesSneakBypassUse", "ItemStack#areCapsCompatible", "ItemStack#setItemFrame",
            "ItemStack#canEditBlocks",
            "ItemStack#setItemFrame", "ItemStack#areCapsCompatible",
            "ItemStack#getIsItemStackEqual", "ItemStack#getItemDamageForDisplay",
            "ItemStack#getItemSpriteNumber", "ItemStack#getIconIndex", "ItemStack#getStrVsBlock",
            "ItemStack#getChatComponent", "ItemStack#setItem", "ItemStack#copyItemStack",
            "ItemStack#loadItemStackFromNBT", "ItemStack#readFromNBT",
            "ItemStack#tryPlaceItemIntoWorld",
            "ItemStack#canEditBlocks",
            "ItemStack#getHasSubtypes", "ItemStack#getMetadata", "ItemStack#getRarity",
            "ItemStack#getAttributeModifiers", "ItemStack#addAttributeModifier", "ItemStack#attemptDamageItem",
            "getPropertyGetter", "hasCustomProperties", "rayTrace",
            "doesContainerItemLeaveCraftingGrid",
        ] {
            assert!(names.contains(expected), "missing dictionary entry: {expected}");
        }
    }

    #[test]
    fn newer_item_method_entries_use_verified_21_1_api_hooks() {
        let entries = item_method_dictionary();
        let target = |source: &str| entries.iter()
            .find(|entry| entry.source_method == source)
            .map(|entry| entry.target_api.as_str())
            .unwrap_or_else(|| panic!("missing dictionary entry: {source}"));

        assert_eq!(target("getArmorModel"),
            "IClientItemExtensions#getHumanoidArmorModel(LivingEntity, ItemStack, EquipmentSlot, HumanoidModel<?>)");
        assert_eq!(target("getColorFromItemStack"),
            "RegisterColorHandlersEvent.Item#register(ItemColor, ItemLike...) / ItemArmor: IClientItemExtensions#getArmorLayerTintColor(ItemStack, LivingEntity, ArmorMaterial.Layer, int, int)");
        assert_eq!(target("shouldCauseReequipAnimation"),
            "IItemExtension#shouldCauseReequipAnimation(ItemStack, ItemStack, boolean)");
        assert_eq!(target("isRepairable"), "IItemExtension#isRepairable(ItemStack)");
        assert_eq!(target("onHorseArmorTick"),
            "IItemExtension#onAnimalArmorTick(ItemStack, Level, Mob)");
        assert_eq!(target("getToolClasses"),
            "Item.Properties#component(DataComponents.TOOL, Tool) / Tool.Rule");
        assert_eq!(target("getHarvestLevel"),
            "Item.Properties#component(DataComponents.TOOL, Tool) / Tool.Rule#correctForDrops");
        assert_eq!(target("createEntity"),
            "IItemExtension#hasCustomEntity(ItemStack) / IItemExtension#createEntity(Level, Entity, ItemStack)");
        assert_eq!(target("canContinueUsing"), "IItemExtension#canContinueUsing(ItemStack, ItemStack)");
        let can_continue = entries.iter().find(|entry| entry.source_method == "canContinueUsing").unwrap();
        assert_eq!(can_continue.conversion_status, "partial_source_compiled_adapter");
        assert!(can_continue.notes.contains("straight-line compiled bytecode"));
        assert_eq!(target("canDisableShield"), "IItemExtension#canDisableShield(ItemStack, ItemStack, LivingEntity, LivingEntity)");
        assert_eq!(target("canApplyAtEnchantingTable"), "IItemExtension#isPrimaryItemFor(ItemStack, Holder<Enchantment>)");
        assert_eq!(target("getHighlightTip"), "IItemExtension#getHighlightTip(ItemStack, Component)");
        assert_eq!(target("getCreatorModId"), "IItemExtension#getCreatorModId(ItemStack)");
        assert_eq!(target("getFontRenderer"), "IClientItemExtensions#getFont(ItemStack, FontContext)");
        assert_eq!(target("getDamage"), "IItemExtension#getDamage(ItemStack)");
        assert_eq!(target("setDamage"), "IItemExtension#setDamage(ItemStack, int)");
        assert_eq!(target("isDamaged"), "IItemExtension#isDamaged(ItemStack)");
        assert_eq!(target("getXpRepairRatio"), "IItemExtension#getXpRepairRatio(ItemStack)");
        assert_eq!(target("isValidArmor"), "IItemExtension#canEquip(ItemStack, EquipmentSlot, LivingEntity)");
        assert_eq!(target("getEquipmentSlot"), "IItemExtension#getEquipmentSlot(ItemStack)");
        assert_eq!(target("isBeaconPayment"), "ItemTags#BEACON_PAYMENT_ITEMS");
        assert_eq!(target("setTileEntityItemStackRenderer"), "Item#initializeClient(Consumer<IClientItemExtensions>) / IClientItemExtensions#getCustomRenderer()");
        assert_eq!(target("getTileEntityItemStackRenderer"), "IClientItemExtensions#getCustomRenderer() -> BlockEntityWithoutLevelRenderer");
        assert_eq!(target("itemInteractionForEntity"), "Item#interactLivingEntity(ItemStack, Player, LivingEntity, InteractionHand) -> InteractionResult");
        assert_eq!(target("isEnchantable"), "Item#isEnchantable(ItemStack) -> boolean");
        assert_eq!(target("getRarity"), "ItemStack#getRarity() / DataComponents#RARITY");
        assert_eq!(target("getForgeRarity"), "ItemStack#getRarity() / DataComponents#RARITY");
        assert_eq!(target("getHasSubtypes"), "DataComponents#CUSTOM_MODEL_DATA / item model dispatch");
        assert_eq!(target("setHasSubtypes"), "DataComponents#CUSTOM_MODEL_DATA / item model dispatch");
        assert_eq!(target("setCreativeTab"), "BuildCreativeModeTabContentsEvent#getTabKey() / CreativeModeTab registration");
        assert_eq!(target("setUnlocalizedName"), "Item#getDescriptionId() / assets/<modid>/lang/*.json");
        assert_eq!(target("setHarvestLevel"), "Item.Properties#component(DataComponents.TOOL, Tool) / Tool.Rule");
        assert_eq!(target("addPropertyOverride"), "ItemProperties#register(Item, ResourceLocation, ItemPropertyFunction) / item model overrides");
        assert_eq!(target("shouldCauseBlockBreakReset"), "IItemExtension#shouldCauseBlockBreakReset(ItemStack, ItemStack)");
        assert_eq!(target("renderHelmetOverlay"), "IClientItemExtensions#renderHelmetOverlay(ItemStack, Player, GuiGraphics, DeltaTracker)");
        assert_eq!(target("getNBTShareTag"), "DataComponents#CUSTOM_DATA / DataComponentType network codec");
        assert_eq!(target("readNBTShareTag"), "DataComponents#CUSTOM_DATA / DataComponentType network codec");
        assert_eq!(target("getUnlocalizedName"), "Item#getDescriptionId() / Item#getDescriptionId(ItemStack)");
        assert_eq!(target("getUnlocalizedNameInefficiently"), "Item#getName(ItemStack) -> Component");
        assert_eq!(target("getItemStackDisplayName"), "ItemStack#getHoverName() -> Component / Item#getName(ItemStack)");
        assert_eq!(target("isInCreativeTab"), "BuildCreativeModeTabContentsEvent#getTabKey() / CreativeModeTab.DisplayItemsGenerator");
        assert_eq!(target("isMap"), "ItemStack#has(DataComponents.MAP_ID) / MapItem behavior");
        assert_eq!(target("getPotionEffect"), "RegisterBrewingRecipesEvent / PotionBrewing.Builder#addMix(...) or #addRecipe(IBrewingRecipe)");
        assert_eq!(target("isPotionIngredient"), "RegisterBrewingRecipesEvent / PotionBrewing.Builder recipe registration");
        assert_eq!(target("isItemTool"), "ItemStack#has(DataComponents.TOOL) / ItemStack#isDamageableItem() / ItemStack#getMaxStackSize()");
        assert_eq!(target("setTextureName"), "assets/<modid>/models/item/<item>.json#textures / item model resource");
        assert_eq!(target("onEaten"), "Item#finishUsingItem(ItemStack, Level, LivingEntity) -> ItemStack");
        assert_eq!(target("getArmorMaterial"), "ArmorItem#getMaterial() -> Holder<ArmorMaterial> / ArmorMaterial record construction");
        assert_eq!(target("hasColor"), "ItemStack#has(DataComponents.DYED_COLOR)");
        assert_eq!(target("setColor"), "ItemStack#set(DataComponents.DYED_COLOR, new DyedItemColor(int, boolean))");
        assert_eq!(target("removeColor"), "ItemStack#remove(DataComponents.DYED_COLOR)");
        assert_eq!(target("hasOverlay"), "ArmorMaterial.Layer#dyeable() / IClientItemExtensions#getArmorLayerTintColor(...)");
        assert_eq!(target("isWolfsFavoriteMeat"), "ItemTags#WOLF_FOOD");
        assert_eq!(target("isShield"), "IItemExtension#canPerformAction(ItemStack, ItemAbility.SHIELD_BLOCK)");
        assert_eq!(target("getMovingObjectPositionFromPlayer"), "Item#getPlayerPOVHitResult(Level, Player, ClipContext.Fluid) -> BlockHitResult");
        assert_eq!(target("getChestGenBase"), "LootTable JSON / LootTableLoadEvent / IGlobalLootModifier");
        assert_eq!(target("getDefaultInstance"), "Item#getDefaultInstance() -> ItemStack");
        assert_eq!(target("getDisplayDamage"), "ItemStack#getDamageValue() / DataComponents#DAMAGE");
        assert_eq!(target("onUsingTick"), "Item#onUseTick(Level, LivingEntity, ItemStack, int remainingUseDuration)");
        assert_eq!(target("onPlayerStoppedUsing"), "Item#releaseUsing(ItemStack, Level, LivingEntity, int timeLeft)");
        let using_tick = entries.iter().find(|entry| entry.source_method == "onUsingTick").unwrap();
        assert!(using_tick.notes.contains("elapsed continuous-use ticks"));
        assert!(using_tick.notes.contains("getUseDuration(stack, livingEntity) - remainingUseDuration"));
        let stopped_using = entries.iter().find(|entry| entry.source_method == "onPlayerStoppedUsing").unwrap();
        assert!(stopped_using.notes.contains("remaining-use-time"));
        assert!(stopped_using.notes.contains("IItemExtension#onStopUsing"));
        assert_eq!(target("getByNameOrId"), "BuiltInRegistries.ITEM#getOptional(ResourceLocation)");
        assert_eq!(target("getIdFromItem"), "BuiltInRegistries.ITEM#getId(Item)");
        assert_eq!(target("getItemById"), "Item#byId(int) / BuiltInRegistries.ITEM.byId(int)");
        assert_eq!(target("getItemFromBlock"), "Block#asItem()");
        assert_eq!(target("ItemStack#getItemDamage"), "ItemStack#getDamageValue() / DataComponents#DAMAGE");
        assert_eq!(entries.iter().find(|entry| entry.source_method == "ItemStack#hasDisplayName").unwrap().conversion_status, "automatic_expression_rewrite");
        assert_eq!(entries.iter().find(|entry| entry.source_method == "ItemStack#clearCustomName").unwrap().conversion_status, "automatic_expression_rewrite");
        assert_eq!(target("ItemStack#func_82837_s"), "ItemStack#hasCustomHoverName()");
        assert_eq!(target("ItemStack#func_135074_t"), "ItemStack#resetHoverName()");
        assert_eq!(target("ItemStack#func_151001_c"), "ItemStack#setHoverName(Component.literal(String))");
        assert_eq!(target("ItemStack#func_190924_f"), "ItemStack#setHoverName(Component.translatable(String))");
        assert_eq!(entries.iter().find(|entry| entry.source_method == "ItemStack#setStackDisplayName").unwrap().conversion_status, "automatic_expression_rewrite");
        assert_eq!(entries.iter().find(|entry| entry.source_method == "ItemStack#setTranslatableName").unwrap().conversion_status, "automatic_expression_rewrite");
        assert_eq!(target("ItemStack#func_77951_h"), "ItemStack#isDamaged()");
        assert_eq!(target("ItemStack#func_77984_f"), "ItemStack#isDamageableItem()");
        assert_eq!(target("ItemStack#func_77956_u"), "ItemStack#isEnchantable()");
        assert_eq!(target("ItemStack#func_77948_v"), "ItemStack#isEnchanted()");
        assert_eq!(entries.iter().find(|entry| entry.source_method == "ItemStack#isItemEnchantable").unwrap().conversion_status, "automatic_expression_rewrite");
        assert_eq!(entries.iter().find(|entry| entry.source_method == "ItemStack#isItemEnchanted").unwrap().conversion_status, "automatic_expression_rewrite");
        assert_eq!(target("ItemStack#func_77964_b"), "Item#getItem().setDamage(ItemStack, int) / IItemExtension#setDamage(ItemStack, int)");
        assert_eq!(target("ItemStack#func_77978_p"), "legacyGetTagCompound(ItemStack) -> nullable CompoundTag");
        assert_eq!(entries.iter().find(|entry| entry.source_method == "ItemStack#getTagCompound").unwrap().conversion_status, "automatic_expression_rewrite");
        assert_eq!(target("ItemStack#func_82838_A"), "ItemStack#getOrDefault(DataComponents.REPAIR_COST, 0)");
        assert_eq!(target("ItemStack#func_82841_c"), "ItemStack#set(DataComponents.REPAIR_COST, int)");
        assert_eq!(entries.iter().find(|entry| entry.source_method == "ItemStack#getRepairCost").unwrap().conversion_status, "automatic_expression_rewrite");
        assert_eq!(entries.iter().find(|entry| entry.source_method == "ItemStack#setRepairCost").unwrap().conversion_status, "automatic_expression_rewrite");
        assert_eq!(entries.iter().find(|entry| entry.source_method == "ItemStack#setItemDamage").unwrap().conversion_status, "automatic_expression_rewrite");
        assert_eq!(target("ItemStack#func_77964_b"), "Item#getItem().setDamage(ItemStack, int) / IItemExtension#setDamage(ItemStack, int)");
        assert_eq!(entries.iter().find(|entry| entry.source_method == "ItemStack#isItemDamaged").unwrap().conversion_status, "automatic_expression_rewrite");
        assert_eq!(entries.iter().find(|entry| entry.source_method == "ItemStack#isItemStackDamageable").unwrap().conversion_status, "automatic_expression_rewrite");
        assert_eq!(target("ItemStack#splitStack"), "ItemStack#split(int)");
        assert_eq!(entries.iter().find(|entry| entry.source_method == "ItemStack#splitStack").unwrap().conversion_status, "automatic_expression_rewrite");
        assert_eq!(target("ItemStack#getTagCompound"), "legacyGetTagCompound(ItemStack) -> nullable CompoundTag");
        assert_eq!(target("ItemStack#writeToNBT"), "ItemStack#save(HolderLookup.Provider, Tag)");
        assert_eq!(target("ItemStack#getCapability"), "IItemStackExtension#getCapability(ItemCapability<T, C>, C)");
        assert_eq!(target("ItemStack#removeSubCompound"), "ItemStack#update(DataComponents.CUSTOM_DATA, CustomData.EMPTY, value -> value.remove(key))");
        assert_eq!(target("ItemStack#getUnlocalizedName"), "ItemStack#getItem().getDescriptionId(ItemStack)");
        assert_eq!(target("ItemStack#setTranslatableName"), "ItemStack#setHoverName(Component.translatable(String))");
        assert_eq!(target("ItemStack#updateAnimation"), "ItemStack#inventoryTick(Level, Entity, int, boolean)");
        assert_eq!(target("ItemStack#areItemsEqual"), "ItemStack.isSameItem(ItemStack, ItemStack) + explicit DAMAGE/CUSTOM_MODEL_DATA comparison");
        assert_eq!(target("ItemStack#areItemStacksEqual"), "ItemStack.matches(ItemStack, ItemStack)");
        assert_eq!(entries.iter().find(|entry| entry.source_method == "ItemStack#areItemStacksEqual").unwrap().conversion_status, "automatic_expression_rewrite");
        assert_eq!(target("ItemStack#doesSneakBypassUse"), "IItemExtension#doesSneakBypassUse(ItemStack, LevelReader, BlockPos, Player) -> boolean");
        assert_eq!(target("ItemStack#getAttributeModifiers"), "ItemStack#forEachModifier(EquipmentSlot, BiConsumer<Holder<Attribute>, AttributeModifier>)");
        assert_eq!(target("ItemStack#addAttributeModifier"), "DataComponents#ATTRIBUTE_MODIFIERS / ItemAttributeModifiers.Builder");
        assert_eq!(target("ItemStack#setItemFrame"), "ItemStack#setEntityRepresentation(Entity)");
        assert_eq!(target("ItemStack#areCapsCompatible"), "Registered ItemCapability state compatibility adapter / component patch compatibility");
        assert_eq!(target("ItemStack#getIsItemStackEqual"), "ItemStack.matches(ItemStack, ItemStack)");
        assert!(entries.iter().find(|entry| entry.source_method == "ItemStack#getIsItemStackEqual")
            .unwrap().notes.contains("client-only"));
        assert_eq!(target("ItemStack#getItemDamageForDisplay"), "IItemExtension#getDamage(ItemStack) / Item#getBarWidth(ItemStack)");
        assert_eq!(target("ItemStack#getItemSpriteNumber"), "Item model atlas / ResourceLocation model resource");
        assert_eq!(target("ItemStack#getStrVsBlock"), "ItemStack#getDestroySpeed(BlockState)");
        assert_eq!(target("ItemStack#getChatComponent"), "ItemStack#getHoverName() / ItemStack#getDisplayName()");
        assert_eq!(target("ItemStack#copyItemStack"), "ItemStack#copy() with null-preserving wrapper");
        assert_eq!(entries.iter().find(|entry| entry.source_method == "ItemStack#copyItemStack").unwrap().conversion_status, "automatic_expression_rewrite");
        assert_eq!(target("ItemStack#loadItemStackFromNBT"), "ItemStack#parseOptional(HolderLookup.Provider, CompoundTag)");
        assert_eq!(target("ItemStack#tryPlaceItemIntoWorld"), "ItemStack#useOn(UseOnContext)");
        assert_eq!(target("ItemStack#canEditBlocks"), "ItemStack#getItem().canItemEditBlocks() / player block-edit permission adapter");
        assert_eq!(target("ItemStack#attemptDamageItem"), "ItemStack#hurtAndBreak(int, ServerLevel, ServerPlayer, Consumer<Item>)");
        assert_eq!(target("getDestroySpeed"), "Item#getDestroySpeed(ItemStack, BlockState) -> float");
        assert_eq!(target("getPropertyGetter"), "ItemProperties#getProperty(ItemStack, ResourceLocation) -> ItemPropertyFunction");
        assert_eq!(target("hasCustomProperties"), "ItemProperties property registration catalog / item model property dispatch");
        assert_eq!(target("rayTrace"), "Item#getPlayerPOVHitResult(Level, Player, ClipContext.Fluid) -> BlockHitResult");
        assert_eq!(target("getMovingObjectPositionFromPlayer"), "Item#getPlayerPOVHitResult(Level, Player, ClipContext.Fluid) -> BlockHitResult");
        assert!(target("setPotionEffect").contains("Overload split:"));
        assert!(target("setPotionEffect").contains("Item#setPotionEffect(String)"));
        assert!(target("setPotionEffect").contains("ItemFood#setPotionEffect"));

        for unsupported_legacy_override in [
            "getArmorColor", "canElytraFly", "elytraFlightTick", "onItemExpire",
            "getItemUseSound", "canFitInsideContainerItems", "getFoodProperties",
            "getEnchantmentValue",
        ] {
            assert!(!entries.iter().any(|entry| entry.source_method == unsupported_legacy_override),
                "invented/non-legacy override should not be present: {unsupported_legacy_override}");
        }
    }

    #[test]
    fn detects_declarations_but_not_method_invocations() {
        let source = r#"
            class ExampleItem extends Item {
                @Override
                public ActionResult<ItemStack> onItemRightClick(World world, EntityPlayer player, EnumHand hand) {
                    return super.onItemRightClick(world, player, hand);
                }
                public void tick() {
                    onUpdate(stack, world, entity, slot, selected);
                }
                @Override
                public void onUpdate(ItemStack stack, World world, Entity entity, int slot, boolean selected) { }
                @Override
                public boolean getIsRepairable(ItemStack stack, ItemStack repair) { return false; }
            }
        "#;
        let detected = map_legacy_item_methods(source);
        let names: BTreeSet<String> = detected.into_iter().map(|entry| entry.source_method).collect();
        assert!(names.contains("onItemRightClick"));
        assert!(names.contains("onUpdate"));
        assert!(names.contains("getIsRepairable"));
        assert_eq!(names.len(), 3);
    }

    #[test]
    fn detects_all_added_legacy_item_method_declarations() {
        let source = r#"
            class LegacyItem extends Item {
                public void onPlayerStoppedUsing(ItemStack stack, World world, EntityLivingBase entity, int timeLeft) { }
                public Set<String> getToolClasses(ItemStack stack) { return Collections.emptySet(); }
                public int getHarvestLevel(ItemStack stack, String toolClass, EntityPlayer player, IBlockState state) { return 0; }
                public ModelBiped getArmorModel(EntityLivingBase entity, ItemStack stack, EntityEquipmentSlot slot, ModelBiped original) { return original; }
                public int getColorFromItemStack(ItemStack stack, int tintIndex) { return -1; }
                public IIcon getIcon(ItemStack stack, int pass) { return null; }
                public IIcon getIconIndex(ItemStack stack) { return null; }
                public boolean shouldCauseReequipAnimation(ItemStack oldStack, ItemStack newStack, boolean slotChanged) { return true; }
                public boolean isBookEnchantable(ItemStack stack, ItemStack book) { return true; }
                public boolean isRepairable() { return true; }
                public void onHorseArmorTick(World world, EntityLiving horse, ItemStack armor) { }
                public Entity createEntity(World world, Entity location, ItemStack stack) { return null; }
            }
        "#;
        let detected: BTreeSet<String> = map_legacy_item_methods(source).into_iter()
            .map(|entry| entry.source_method).collect();
        for expected in [
            "onPlayerStoppedUsing", "getToolClasses", "getHarvestLevel", "getArmorModel",
            "getColorFromItemStack", "getIcon", "getIconIndex", "shouldCauseReequipAnimation",
            "isBookEnchantable", "isRepairable", "onHorseArmorTick", "createEntity",
        ] {
            assert!(detected.contains(expected), "declaration scanner missed: {expected}");
        }
        assert_eq!(detected.len(), 12);
    }

    #[test]
    fn detects_extended_112_item_api_declarations() {
        let source = r#"
            class ExtendedLegacyItem extends Item {
                public boolean canContinueUsing(ItemStack oldStack, ItemStack newStack) { return true; }
                public boolean canDisableShield(ItemStack stack, ItemStack shield, EntityLivingBase entity, EntityLivingBase attacker) { return true; }
                public boolean canApplyAtEnchantingTable(ItemStack stack, Enchantment enchantment) { return true; }
                public boolean canDestroyBlockInCreative(World world, BlockPos pos, ItemStack stack, EntityPlayer player) { return true; }
                public boolean canItemEditBlocks() { return false; }
                public String getHighlightTip(ItemStack stack, String displayName) { return displayName; }
                public String getCreatorModId(ItemStack stack) { return null; }
                public void getSubItems(CreativeTabs tab, NonNullList<ItemStack> items) { }
                public CreativeTabs getCreativeTab() { return null; }
                public CreativeTabs[] getCreativeTabs() { return new CreativeTabs[0]; }
                public FontRenderer getFontRenderer(ItemStack stack) { return null; }
                public float getSmeltingExperience(ItemStack stack) { return 0.0F; }
                public int getDamage(ItemStack stack) { return 0; }
                public void setDamage(ItemStack stack, int damage) { }
                public boolean isDamaged(ItemStack stack) { return false; }
                public boolean isDamageable() { return false; }
                public float getXpRepairRatio(ItemStack stack) { return 1.0F; }
                public boolean isValidArmor(ItemStack stack, EntityEquipmentSlot slot, Entity entity) { return false; }
                public EntityEquipmentSlot getEquipmentSlot(ItemStack stack) { return null; }
                public boolean isBeaconPayment(ItemStack stack) { return false; }
                public TileEntityItemStackRenderer getTileEntityItemStackRenderer() { return null; }
                ExtendedLegacyItem() { setTileEntityItemStackRenderer(new TileEntityItemStackRenderer()); }
                public HorseArmorType getHorseArmorType(ItemStack stack) { return HorseArmorType.NONE; }
                public String getHorseArmorTexture(EntityLiving horse, ItemStack stack) { return ""; }
                public int getMetadata(ItemStack stack) { return 0; }
            }
        "#;
        let detected: BTreeSet<String> = map_legacy_item_methods(source).into_iter()
            .map(|entry| entry.source_method).collect();
        for expected in [
            "canContinueUsing", "canDisableShield", "canApplyAtEnchantingTable",
            "canDestroyBlockInCreative", "canItemEditBlocks", "getHighlightTip",
            "getCreatorModId", "getSubItems", "getCreativeTab", "getCreativeTabs",
            "getFontRenderer", "getSmeltingExperience", "getDamage", "setDamage",
            "isDamaged", "isDamageable", "getXpRepairRatio", "isValidArmor",
            "getEquipmentSlot", "isBeaconPayment", "getTileEntityItemStackRenderer",
            "getHorseArmorType", "getHorseArmorTexture", "getMetadata",
        ] {
            assert!(detected.contains(expected), "declaration scanner missed: {expected}");
        }
        assert_eq!(detected.len(), 25);
    }

    #[test]
    fn detects_extended_interaction_rarity_metadata_and_render_hooks() {
        let source = r#"
            class MoreLegacyItem extends Item {
                public boolean itemInteractionForEntity(ItemStack stack, EntityPlayer player, EntityLivingBase target, EnumHand hand) { return false; }
                public boolean isEnchantable(ItemStack stack) { return true; }
                public EnumRarity getRarity(ItemStack stack) { return EnumRarity.RARE; }
                public IRarity getForgeRarity(ItemStack stack) { return EnumRarity.EPIC; }
                public boolean getHasSubtypes() { return true; }
                public boolean isFull3D() { return true; }
                public boolean shouldRotateAroundWhenRendering() { return false; }
                public boolean shouldCauseBlockBreakReset(ItemStack oldStack, ItemStack newStack) { return true; }
                public void renderHelmetOverlay(ItemStack stack, EntityPlayer player, ScaledResolution resolution, float partialTicks) { }
                public ImmutableMap<String, ITimeValue> getAnimationParameters(ItemStack stack, World world, EntityLivingBase entity) { return ImmutableMap.of(); }
                MoreLegacyItem() {
                    setHasSubtypes(true);
                    setFull3D();
                    setCreativeTab(CreativeTabs.COMBAT);
                    setUnlocalizedName("legacy_item");
                    setHarvestLevel("pickaxe", 3);
                    addPropertyOverride(new ResourceLocation("pull"), getter);
                }
            }
        "#;
        let detected: BTreeSet<String> = map_legacy_item_methods(source).into_iter()
            .map(|entry| entry.source_method).collect();
        for expected in [
            "itemInteractionForEntity", "isEnchantable", "getRarity", "getForgeRarity",
            "getHasSubtypes", "setHasSubtypes", "isFull3D", "setFull3D",
            "setCreativeTab", "setUnlocalizedName", "setHarvestLevel",
            "addPropertyOverride", "shouldRotateAroundWhenRendering",
            "shouldCauseBlockBreakReset", "renderHelmetOverlay", "getAnimationParameters",
        ] {
            assert!(detected.contains(expected), "declaration/call scanner missed: {expected}");
        }
        assert_eq!(detected.len(), 16);
    }

    #[test]
    fn detects_stack_nbt_localization_and_map_item_methods() {
        let source = r#"
            class DataLegacyItem extends Item {
                public NBTTagCompound getNBTShareTag(ItemStack stack) { return null; }
                public void readNBTShareTag(ItemStack stack, NBTTagCompound nbt) { }
                public boolean updateItemStackNBT(NBTTagCompound nbt) { return false; }
                public String getUnlocalizedName() { return "item.example"; }
                public String getUnlocalizedName(ItemStack stack) { return "item.example.variant"; }
                public String getUnlocalizedNameInefficiently(ItemStack stack) { return "item.example.variant"; }
                protected boolean isInCreativeTab(CreativeTabs targetTab) { return true; }
                public boolean isMap() { return false; }
            }
        "#;
        let detected: BTreeSet<String> = map_legacy_item_methods(source).into_iter()
            .map(|entry| entry.source_method).collect();
        for expected in [
            "getNBTShareTag", "readNBTShareTag", "updateItemStackNBT",
            "getUnlocalizedName", "getUnlocalizedNameInefficiently", "isInCreativeTab", "isMap",
        ] {
            assert!(detected.contains(expected), "declaration scanner missed: {expected}");
        }
        assert_eq!(detected.len(), 7);
    }

    #[test]
    fn detects_legacy_brewing_food_and_render_resource_hooks() {
        let source = r#"
            class LegacyItemExtras extends Item {
                public String getPotionEffect(ItemStack stack) { return null; }
                public boolean isPotionIngredient(ItemStack stack) { return false; }
                public boolean isItemTool(ItemStack stack) { return false; }
                public IIcon getIconFromDamage(int metadata) { return null; }
                public IIcon getIconFromDamageForRenderPass(int metadata, int pass) { return null; }
                public int getRenderPasses(int metadata) { return 1; }
                public boolean requiresMultipleRenderPasses() { return false; }
                public void registerIcons(IIconRegister register) { }
                protected String getIconString() { return "example:item"; }
                public int getSpriteNumber() { return 1; }
                public ItemStack onEaten(ItemStack stack, World world, EntityPlayer player) { return stack; }
                protected void onFoodEaten(ItemStack stack, World world, EntityPlayer player) { }
                LegacyItemExtras() { setTextureName("example:item"); }
            }
        "#;
        let detected: BTreeSet<String> = map_legacy_item_methods(source).into_iter()
            .map(|entry| entry.source_method).collect();
        for expected in [
            "getPotionEffect", "isPotionIngredient", "isItemTool", "getIconFromDamage",
            "getIconFromDamageForRenderPass", "getRenderPasses", "requiresMultipleRenderPasses",
            "registerIcons", "getIconString", "getSpriteNumber", "onEaten", "onFoodEaten",
            "setTextureName",
        ] {
            assert!(detected.contains(expected), "declaration/call scanner missed: {expected}");
        }
        assert_eq!(detected.len(), 13);
    }

    #[test]
    fn detects_qualified_static_item_registry_helpers() {
        let source = r#"
            class LegacyRegistryCalls {
                void resolve(String id, int numericId, Item item, Block block) {
                    Item byName = Item.getByNameOrId(id);
                    int runtimeId = Item.getIdFromItem(item);
                    Item byId = Item.getItemById(numericId);
                    Item fromBlock = Item.getItemFromBlock(block);
                }
            }
        "#;
        let detected: BTreeSet<String> = map_legacy_item_methods(source).into_iter()
            .map(|entry| entry.source_method).collect();
        for expected in ["getByNameOrId", "getIdFromItem", "getItemById", "getItemFromBlock"] {
            assert!(detected.contains(expected), "registry-call scanner missed: {expected}");
        }
        assert_eq!(detected.len(), 4);
    }

    #[test]
    fn detects_legacy_itemstack_18_9_and_17_10_helpers() {
        let source = r#"
            class LegacyStackApi {
                ItemStack replace(ItemStack stack, ItemStack other, Item item, World world, EntityPlayer player, Block block) {
                    boolean equal = stack.getIsItemStackEqual(other);
                    int displayedDamage = stack.getItemDamageForDisplay();
                    int atlas = stack.getItemSpriteNumber();
                    IIcon icon = stack.getIconIndex();
                    float speed = stack.getStrVsBlock(block);
                    IChatComponent hover = stack.getChatComponent();
                    stack.setItem(item);
                    stack.readFromNBT(tag);
                    stack.tryPlaceItemIntoWorld(player, world, 0, 0, 0, 1, 0.5F, 0.5F, 0.5F);
                    return ItemStack.copyItemStack(stack);
                }
                ItemStack load(NBTTagCompound nbt) { return ItemStack.loadItemStackFromNBT(nbt); }
            }
        "#;
        let detected: BTreeSet<String> = map_legacy_item_methods(source).into_iter()
            .map(|entry| entry.source_method).collect();
        for expected in [
            "ItemStack#getIsItemStackEqual", "ItemStack#getItemDamageForDisplay",
            "ItemStack#getItemSpriteNumber", "ItemStack#getIconIndex", "ItemStack#getStrVsBlock",
            "ItemStack#getChatComponent", "ItemStack#setItem", "ItemStack#readFromNBT",
            "ItemStack#tryPlaceItemIntoWorld", "ItemStack#copyItemStack", "ItemStack#loadItemStackFromNBT",
        ] {
            assert!(detected.contains(expected), "legacy helper scanner missed: {expected}");
        }
        assert_eq!(detected.len(), 11);
    }

    #[test]
    fn detects_static_itemstack_comparison_helpers() {
        let source = r#"
            class LegacyStackComparisons {
                boolean compare(ItemStack first, ItemStack second) {
                    first.areCapsCompatible(second);
                    let can_edit = first.canEditBlocks();
                    first.setItemFrame(frame);
                    return ItemStack.areItemsEqual(first, second)
                        || ItemStack.areItemsEqualIgnoreDurability(first, second)
                        || ItemStack.areItemStacksEqual(first, second)
                        || ItemStack.areItemStackTagsEqual(first, second)
                        || ItemStack.areItemStackShareTagsEqual(first, second)
                        || ItemStack.areItemStacksEqualUsingNBTShareTag(first, second)
                        || first.isItemEqual(second)
                        || first.isItemEqualIgnoreDurability(second)
                        || first.doesSneakBypassUse(world, pos, player);
                }
            }
        "#;
        let detected: BTreeSet<String> = map_legacy_item_methods(source).into_iter()
            .map(|entry| entry.source_method).collect();
        for expected in [
            "ItemStack#areItemsEqual", "ItemStack#areItemsEqualIgnoreDurability",
            "ItemStack#areItemStacksEqual", "ItemStack#areItemStackTagsEqual",
            "ItemStack#areItemStackShareTagsEqual", "ItemStack#areItemStacksEqualUsingNBTShareTag",
            "ItemStack#isItemEqual", "ItemStack#isItemEqualIgnoreDurability",
            "ItemStack#doesSneakBypassUse",
        ] {
            assert!(detected.contains(expected), "comparison scanner missed: {expected}");
        }
        assert_eq!(detected.len(), 12);
    }

    #[test]
    fn detects_additional_itemstack_text_animation_and_nested_data_methods() {
        let source = r#"
            class LegacyStackHelpers {
                void update(ItemStack stack, World world, Entity entity) {
                    stack.removeSubCompound("nested");
                    String key = stack.getUnlocalizedName();
                    ITextComponent text = stack.getTextComponent();
                    stack.setTranslatableName("item.example");
                    stack.updateAnimation(world, entity, 0, true);
                }
            }
        "#;
        let detected: BTreeSet<String> = map_legacy_item_methods(source).into_iter()
            .map(|entry| entry.source_method).collect();
        for expected in [
            "ItemStack#removeSubCompound", "ItemStack#getUnlocalizedName",
            "ItemStack#getTextComponent", "ItemStack#setTranslatableName", "ItemStack#updateAnimation",
        ] {
            assert!(detected.contains(expected), "ItemStack call scanner missed: {expected}");
        }
        assert_eq!(detected.len(), 5);
    }

    #[test]
    fn detects_methods_called_on_declared_itemstack_variables() {
        let source = r#"
            class LegacyStackUser extends Item {
                private ItemStack held;
                public ItemStack mutateStack(ItemStack stack, EntityPlayer player, World world, IBlockState state) {
                    this.held.getCount();
                    Item item = stack.getItem();
                    int count = stack.getCount();
                    stack.grow(2);
                    stack.shrink(1);
                    ItemStack split = stack.splitStack(1);
                    ItemStack duplicate = stack.copy();
                    boolean empty = stack.isEmpty();
                    int damage = stack.getItemDamage();
                    stack.setItemDamage(4);
                    stack.func_77964_b(4);
                    NBTTagCompound tag = stack.getTagCompound();
                    stack.func_77978_p();
                    stack.setTagInfo("mode", new NBTTagString("x"));
                    stack.getOrCreateSubCompound("example");
                    stack.setStackDisplayName("Test");
                    stack.setTranslatableName("item.example");
                    stack.hasDisplayName();
                    stack.clearCustomName();
                    stack.func_82837_s();
                    stack.func_135074_t();
                    stack.isItemDamaged();
                    stack.func_77951_h();
                    stack.isItemStackDamageable();
                    stack.func_77984_f();
                    stack.isItemEnchantable();
                    stack.func_77956_u();
                    stack.isItemEnchanted();
                    stack.func_77948_v();
                    stack.addEnchantment(Enchantment.SHARPNESS, 2);
                    stack.getRepairCost();
                    stack.func_82838_A();
                    stack.setRepairCost(5);
                    stack.func_82841_c(5);
                    stack.damageItem(1, player);
                    stack.onBlockDestroyed(world, state, new BlockPos(0, 0, 0), player);
                    stack.useItemRightClick(world, player, EnumHand.MAIN_HAND);
                    stack.getCapability(CapabilityItemHandler.ITEM_HANDLER_CAPABILITY, null);
                    return duplicate;
                }
            }
        "#;
        let detected: BTreeSet<String> = map_legacy_item_methods(source).into_iter()
            .map(|entry| entry.source_method).collect();
        for expected in [
            "ItemStack#getItem", "ItemStack#getCount", "ItemStack#grow", "ItemStack#shrink",
            "ItemStack#splitStack", "ItemStack#copy", "ItemStack#isEmpty", "ItemStack#getItemDamage",
            "ItemStack#setItemDamage", "ItemStack#func_77964_b", "ItemStack#getTagCompound",
            "ItemStack#func_77978_p", "ItemStack#setTagInfo",
            "ItemStack#getOrCreateSubCompound", "ItemStack#setStackDisplayName",
            "ItemStack#setTranslatableName", "ItemStack#hasDisplayName", "ItemStack#clearCustomName",
            "ItemStack#func_82837_s", "ItemStack#func_135074_t",
            "ItemStack#isItemDamaged", "ItemStack#func_77951_h",
            "ItemStack#isItemStackDamageable", "ItemStack#func_77984_f",
            "ItemStack#isItemEnchantable", "ItemStack#func_77956_u",
            "ItemStack#isItemEnchanted", "ItemStack#func_77948_v",
            "ItemStack#addEnchantment", "ItemStack#getRepairCost", "ItemStack#func_82838_A",
            "ItemStack#setRepairCost", "ItemStack#func_82841_c", "ItemStack#damageItem",
            "ItemStack#onBlockDestroyed", "ItemStack#useItemRightClick", "ItemStack#getCapability",
        ] {
            assert!(detected.contains(expected), "ItemStack call scanner missed: {expected}");
        }
        assert_eq!(detected.len(), 37);
    }

    #[test]
    fn ignores_same_named_calls_on_non_itemstack_receivers() {
        let source = r#"
            class Example {
                void test(FakeStack stack) { stack.getCount(); stack.copy(); }
            }
        "#;
        let detected = map_legacy_item_methods(source);
        assert!(detected.is_empty(), "untyped or unrelated receivers must not be classified as ItemStack");
    }

    #[test]
    fn detects_legacy_display_damage_hook() {
        let source = r#"
            class OldDisplayDamageItem extends Item {
                public int getDisplayDamage(ItemStack stack) { return stack.getItemDamageForDisplay(); }
            }
        "#;
        let detected: BTreeSet<String> = map_legacy_item_methods(source).into_iter()
            .map(|entry| entry.source_method).collect();
        assert!(detected.contains("getDisplayDamage"));
        assert!(detected.contains("ItemStack#getItemDamageForDisplay"));
        assert_eq!(detected.len(), 2);
    }

    #[test]
    fn detects_legacy_default_stack_speed_property_and_crafting_hooks() {
        let source = r#"
            class ExtendedLegacyApiItem extends Item {
                public ItemStack getDefaultInstance() { return new ItemStack(this); }
                public float getDestroySpeed(ItemStack stack, IBlockState state) { return 2.0F; }
                public float getDigSpeed(ItemStack stack, Block block, int metadata) { return 3.0F; }
                public IItemPropertyGetter getPropertyGetter(ResourceLocation key) { return null; }
                public boolean hasCustomProperties() { return true; }
                protected RayTraceResult rayTrace(World world, EntityPlayer player, boolean useLiquids) { return null; }
                public boolean doesContainerItemLeaveCraftingGrid(ItemStack stack) { return true; }
            }
        "#;
        let detected: BTreeSet<String> = map_legacy_item_methods(source).into_iter()
            .map(|entry| entry.source_method).collect();
        for expected in [
            "getDefaultInstance", "getDestroySpeed", "getDigSpeed", "getPropertyGetter",
            "hasCustomProperties", "rayTrace", "doesContainerItemLeaveCraftingGrid",
        ] {
            assert!(detected.contains(expected), "declaration scanner missed: {expected}");
        }
        assert_eq!(detected.len(), 7);
    }

    #[test]
    fn detects_legacy_raytrace_and_chest_loot_hooks() {
        let source = r#"
            class LegacyUtilityItem extends Item {
                protected MovingObjectPosition getMovingObjectPositionFromPlayer(World world, EntityPlayer player, boolean useLiquids) { return null; }
                public WeightedRandomChestContent getChestGenBase(ChestGenHooks chest, Random random, WeightedRandomChestContent original) { return original; }
            }
        "#;
        let detected: BTreeSet<String> = map_legacy_item_methods(source).into_iter()
            .map(|entry| entry.source_method).collect();
        for expected in ["getMovingObjectPositionFromPlayer", "getChestGenBase"] {
            assert!(detected.contains(expected), "declaration scanner missed: {expected}");
        }
        assert_eq!(detected.len(), 2);
    }

    #[test]
    fn detects_legacy_armor_material_and_dye_hooks() {
        let source = r#"
            class LegacyLeatherArmor extends ItemArmor {
                public ArmorMaterial getArmorMaterial() { return ArmorMaterial.LEATHER; }
                public boolean hasColor(ItemStack stack) { return true; }
                public int getColor(ItemStack stack) { return 0xAABBCC; }
                public void setColor(ItemStack stack, int color) { }
                public void removeColor(ItemStack stack) { }
                public boolean hasOverlay(ItemStack stack) { return true; }
                public boolean isWolfsFavoriteMeat() { return true; }
                public boolean isShield(ItemStack stack, EntityLivingBase entity) { return true; }
            }
        "#;
        let detected: BTreeSet<String> = map_legacy_item_methods(source).into_iter()
            .map(|entry| entry.source_method).collect();
        for expected in ["getArmorMaterial", "hasColor", "getColor", "setColor", "removeColor", "hasOverlay", "isWolfsFavoriteMeat", "isShield"] {
            assert!(detected.contains(expected), "declaration scanner missed: {expected}");
        }
        assert_eq!(detected.len(), 8);
    }

    #[test]
    fn maps_automatic_properties_and_component_backed_features() {
        let mappings = map_legacy_item_methods(r#"
            class ExampleItem extends Item {
                ExampleItem() {
                    setMaxDamage(32);
                    setMaxStackSize(16);
                    setNoRepair();
                    setContainerItem(Items.BUCKET);
                    setTileEntityItemStackRenderer(new TileEntityItemStackRenderer());
                    setHasSubtypes(true);
                    setFull3D();
                    setCreativeTab(CreativeTabs.MISC);
                    setUnlocalizedName("example");
                    setHarvestLevel("pickaxe", 2);
                    addPropertyOverride(new ResourceLocation("pull"), getter);
                }
            }
        "#);
        let called: BTreeSet<String> = mappings.into_iter().map(|entry| entry.source_method).collect();
        assert!(called.contains("setMaxDamage"));
        assert!(called.contains("setMaxStackSize"));
        assert!(called.contains("setNoRepair"));
        assert!(called.contains("setContainerItem"));
        assert!(called.contains("setTileEntityItemStackRenderer"));
        assert!(called.contains("setHasSubtypes"));
        assert!(called.contains("setFull3D"));
        assert!(called.contains("setCreativeTab"));
        assert!(called.contains("setUnlocalizedName"));
        assert!(called.contains("setHarvestLevel"));
        assert!(called.contains("addPropertyOverride"));
        let food_calls = map_legacy_item_methods(r#"
            class FoodItem extends ItemFood {
                FoodItem() {
                    setPotionEffect(new PotionEffect(Potion.getPotionById(10), 120, 1), 0.25F);
                    setAlwaysEdible();
                }
            }
        "#);
        let food_names: BTreeSet<String> = food_calls.into_iter().map(|entry| entry.source_method).collect();
        assert!(food_names.contains("setPotionEffect"));
        assert!(food_names.contains("setAlwaysEdible"));

        let entries = item_method_dictionary();
        assert!(entries.iter().any(|entry| entry.source_method == "setMaxDamage"
            && entry.target_api.contains("DataComponents#MAX_DAMAGE")));
        assert!(entries.iter().any(|entry| entry.source_method == "hasEffect"
            && entry.target_api.contains("ENCHANTMENT_GLINT_OVERRIDE")));
    }
}
