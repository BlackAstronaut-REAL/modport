# Items

Along with blocks, items are a key component of Minecraft. While blocks make up the world around you, items exist within inventories.

## What Even Is an Item?

Before we get further into creating items, it is important to understand what an item actually is, and what distinguishes it from, say, a [block][block]. Let's illustrate this using an example:

- In the world, you encounter a dirt block and want to mine it. This is a **block**, because it is placed in the world. (Actually, it is not a block, but a blockstate. See the [Blockstates article][blockstates] for more detailed information.)
    - Not all blocks drop themselves when breaking (e.g. leaves), see the article on [loot tables][loottables] for more information.
- Once you have [mined the block][breaking], it is removed (= replaced with an air block) and the dirt drops. The dropped dirt is an item **entity**. This means that like other entities (pigs, zombies, arrows, etc.), it can inherently be moved by things like water pushing on it, or burned by fire and lava.
- Once you pick up the dirt item entity, it becomes an **item stack** in your inventory. An item stack is, simply put, an instance of an item with some extra information, such as the stack size.
- Item stacks are backed by their corresponding **item** (which is what we're creating). Items hold [data components][datacomponents] that contains the default information all items stacks are initialized to (for example, every iron sword has a max durability of 250), while item stacks can modify those data components, allowing two different stacks for the same item to have different information (for example, one iron sword has 100 uses left, while another iron sword has 200 uses left). For more information on what is done through items and what is done through item stacks, read on.
    - The relationship between items and item stacks is roughly the same as between [blocks][block] and [blockstates][blockstates], in that a blockstate is always backed by a block. It's not a really accurate comparison (item stacks aren't singletons, for example), but it gives a good basic idea about what the concept is here.

## Creating an Item

Now that we understand what an item is, let's create one!

Like with basic blocks, for basic items that need no special functionality (think sticks, sugar, etc.), the `Item` class can be used directly. To do so, during registration, instantiate `Item` with a `Item.Properties` parameter. This `Item.Properties` parameter can be created using `Item.Properties#of`, and it can be customized by calling its methods:

- `stacksTo` - Sets the max stack size (via `DataComponents#MAX_STACK_SIZE`) of this item. Defaults to 64. Used e.g. by ender pearls or other items that only stack to 16.
- `durability` - Sets the durability (via `DataComponents#MAX_DAMAGE`) of this item and the initial damge to 0 (via `DataComponents#DAMAGE`). Defaults to 0, which means "no durability". For example, iron tools use 250 here. Note that setting the durability automatically locks the max stack size to 1.
- `craftRemainder` - Sets the crafting remainder of this item. Vanilla uses this for filled buckets that leave behind empty buckets after crafting.
- `fireResistant` - Makes item entities that use this item immune to fire and lava (via `DataComponents#FIRE_RESISTANT`). Used by various netherite items.
- `setNoRepair` - Disables anvil and crafting grid repairing for this item. Unused in vanilla.
- `rarity` - Sets the rarity of this item (via `DataComponents#RARITY`). Currently, this simply changes the item's color. `Rarity` is an enum consisting of the four values `COMMON` (white, default), `UNCOMMON` (yellow), `RARE` (aqua) and `EPIC` (light purple). Be aware that mods may add more rarity types.
- `requiredFeatures` - Sets the required feature flags for this item. This is mainly used for vanilla's feature locking system in minor versions. It is discouraged to use this, unless you're integrating with a system locked behind feature flags by vanilla.
- `food` - Sets the [`FoodProperties`][food] of this item (via `DataComponents#FOOD`).

### Legacy stack-size behavior

Legacy Item#setMaxStackSize(int) and an unconditional numeric getItemStackLimit(ItemStack) override can be recovered as the registered item's default maximum using Item.Properties#stacksTo(int). This is not restricted to 16 or 64; the recovered positive value is retained up to the target API's integer limit.

Legacy code also accessed the public ItemStack.stackSize field directly. The modern field is private; reads must become ItemStack#getCount(), writes must become ItemStack#setCount(int), and arithmetic updates should use grow(int) or shrink(int). These are stack-instance operations, distinct from the registered item's default maximum.

A conditional getItemStackLimit(ItemStack) override is stack-sensitive and cannot safely be reduced to one stacksTo value. ModPort now emits a generated item subclass that overrides IItemExtension#getMaxStackSize(ItemStack), preserving supported source/decompiled method bodies. Within adapted bodies, typed stackSize and field_77994_a reads become getCount(); assignments preserve their expression value through generated helpers, compound updates use matching arithmetic helpers, and prefix/postfix increments retain their old/new result semantics. Common legacy damage and NBT-presence/tag accessors are also rewritten to modern ItemStack/DataComponents equivalents. Compiled-only conditional getters without a source body remain explicitly warned. Damageable native tools remain subject to the target durability/stacking rules.


For examples, or to look at the various values used by Minecraft, have a look at the `Items` class.

### Food

The `Item` class provides default functionality for food items, meaning you don't need a separate class for that. To make your item edible, all you need to do is set the `FoodProperties` on it through the `food` method in `Item.Properties`.

`FoodProperties` are created using a `FoodProperties.Builder`. You can then set various properties on it:

- `nutrition` - Sets how many hunger points are restored. Counts in half hunger points, so for example, Minecraft's steak restores 8 hunger points.
- `saturationMod` - The saturation modifier used in calculating the [saturation value][hunger] restored when eating this food. The calculation is `min(2 * nutrition * saturationMod, playerNutrition)`, meaning that using `0.5` will make the effective saturation value the same as the nutrition value.
- `alwaysEdible` - Whether this item can always be eaten, even if the hunger bar is full. `false` by default, `true` for golden apples and other items that provide bonuses beyond just filling the hunger bar.
- `fast` - Whether fast eating should be enabled for this food. `false` by default, `true` for dried kelp in vanilla.
- `effect` - Adds a [`MobEffectInstance`][mobeffectinstance] to apply when eating this item. The second parameter denotes the probability of the effect being applied; for example, Rotten Flesh has an 80% chance (= 0.8) of applying the Hunger effect when eaten. This method comes in two variants; you should use the one that takes in a supplier (the other one directly takes a mob effect instance and is deprecated by NeoForge due to classloading issues).
- `usingConvertsTo` - Sets the item this will turn into after being used.
- `build` - Once you've set everything you want to set, call `build` to get a `FoodProperties` object for further use.

For examples, or to look at the various values used by Minecraft, have a look at the `Foods` class.

To get the `FoodProperties` for an item, call `Item#getFoodProperties(ItemStack, LivingEntity)`. This may return null, since not every item is edible. To determine whether an item is edible, null-check the result of the `getFoodProperties` call.

### More Functionality

Directly using `Item` only allows for very basic items. If you want to add functionality, for example right-click interactions, a custom class that extends `Item` is required. The `Item` class has many methods that can be overridden to do different things; see the classes `Item` and `IItemExtension` for more information.

The two most common use cases for items are left-clicking and right-clicking. For left-clicking, see [Breaking a Block][breaking] and Attacking an Entity (WIP). For right-clicking, see [The Interaction Pipeline][interactionpipeline].

### Post-hit entity callbacks

Legacy `hitEntity(ItemStack, EntityLivingBase target, EntityLivingBase attacker)` maps to `Item#hurtEnemy(ItemStack, LivingEntity target, LivingEntity attacker)`. The legacy boolean is preserved as the modern hook result; the legacy `ItemStack#hitEntity` caller uses that result to award the item-use statistic, while stack durability is changed only when the callback explicitly calls `damageItem`. <Cite refs={["turn767225search0","turn767225search2","turn922919search1"]}/>

ModPort's source and compiled adapters currently handle callbacks with one literal boolean result, direct registered target/attacker potion effects, one fixed stack decrement, and one fixed durability amount. Compiled recovery accepts the proven legacy argument layout (stack local 1, target local 2, attacker local 3) and can inline one same-class `void` helper when its arguments are direct local loads, preserving those receiver identities. When the callback stack is confirmed as the attacker's main- or offhand stack, generated code uses that equipment slot for break handling. Supported callbacks own their effects in `hurtEnemy` and are excluded from the separate post-damage potion fallback, preventing double application. Conditional branches, compiled helper-delegated/unknown side effects, alternate compiled local layouts, and live attack timing remain unresolved. Specialized `IMaxAttack` and true-damage behaviors remain with the dedicated combat recovery paths.

### Left-click entity callbacks

Legacy `onLeftClickEntity(ItemStack, EntityPlayer, Entity)` maps to `IItemExtension#onLeftClickEntity(ItemStack, Player, Entity)`. This hook runs before normal entity attack damage; returning `true` cancels the rest of the attack, while `false` allows normal attack processing to continue. See the [NeoForge 1.21.1 `IItemExtension` API](https://lexxie.dev/neoforge/1.21.1/net/neoforged/neoforge/common/extensions/IItemExtension.html).

ModPort currently recovers a conservative subset: one literal boolean result, direct registered `PotionInit` effects applied to the target/player, one fixed stack decrement, and one fixed durability call. Source-local `void` helpers with direct variable arguments are inlined. For durability, generated code checks whether the exact callback stack is the player's main- or offhand stack before choosing the corresponding equipment slot; it does not guess a hand. For supported source callbacks, those direct effects are emitted by the item override and are excluded from the separate `LivingDamageEvent.Post` potion fallback, preventing the same left-click effect from being applied twice when the callback returns `false`. The post-damage fallback remains available for unsupported source callback shapes and its separate active-effect true-damage path.

Straight-line compiled callbacks preserve literal results, direct target/player effects when local receiver slots are known, fixed shrink, and fixed durability when stack/player argument slots and the constant amount are proven. Conditional branches, compiled helper delegation, unknown calls, alternate bytecode argument layouts, and live multiplayer timing remain unresolved. In particular, a compiled callback that does more than the recognized straight-line actions is left unported rather than flattened.

### Continuous item-use callbacks

Continuous use has separate start, tick, early-release, continuation, and completion phases. Keep these callbacks distinct when porting charged weapons:

- Start an active-use session only when the legacy use method explicitly starts it (for example, through `setActiveHand`). Preserve the source use duration through `Item#getUseDuration(ItemStack, LivingEntity)` and start the session with the actual `InteractionHand`.
- Legacy `onUsingTick(ItemStack, EntityLivingBase, int count)` receives **elapsed continuous-use ticks**. NeoForge `Item#onUseTick(Level, LivingEntity, ItemStack, int remainingUseDuration)` receives the **remaining** duration. When adapting a legacy `count` expression, derive it as `getUseDuration(stack, livingEntity) - remainingUseDuration`; keep comparisons and side effects at their original tick. ModPort currently recovers one or more direct registered `PotionInit` effects from source callbacks in source order, either every use tick or under a literal `count % N == 0` guard, and emits the corresponding server-side `onUseTick` body. Other conditions, helper chains, and complex helper arguments remain unresolved. A single direct compiled modulo guard on the elapsed-count local is supported when its skip branch targets the callback's final return. Simple source-declared `void` helpers and one same-class compiled `void` helper are inlined when all arguments are direct local-variable loads; compiled helper bytecode is remapped to the original callback's local slots. Straight-line branches remain unsupported. Helper-local early exits and complex arguments are left unresolved.
- Legacy `onPlayerStoppedUsing(ItemStack, World, EntityLivingBase, int timeLeft)` is the **early-release** callback. Map it to `Item#releaseUsing(ItemStack, Level, LivingEntity, int timeLeft)`, preserving the remaining-time argument. ModPort adapts source bodies that apply one or more registered `PotionInit` effects in source order and/or consume a fixed amount from the callback stack, including a single literal comparison such as `timeLeft <= 8` guarding the complete action. Compiled recovery also supports one direct forward `if_icmp*` comparison between the `timeLeft` local and a literal threshold when its branch skips directly to the callback's final return; the recovered comparison is inverted to guard the emitted actions. Compound predicates, else/multiple branches, mixed gated and ungated actions, helper chains inside guarded compiled callbacks, complex helper arguments, and helper-local early exits remain unresolved. Simple source-declared `void` helpers and one same-class compiled `void` helper with direct local arguments are inlined for supported straight-line callbacks. Do not replace it with `IItemExtension#onStopUsing`: that supplementary callback reports elapsed use time and can also run for other stop causes, such as changing the selected item.
- Legacy `canContinueUsing(ItemStack oldStack, ItemStack newStack)` maps to `IItemExtension#canContinueUsing(ItemStack oldStack, ItemStack newStack)`. Preserve the old-stack/new-stack order and the decision when damage or custom data changes during use. ModPort currently emits whole-method literal `true`/`false` results and direct source or compiled predicates comparing `oldStack.getItem()` and `newStack.getItem()` with `==` or `!=`; the compiled adapter requires the exact two-`ItemStack` callback signature, proven receiver locals, and a two-return identity comparison. The generated code preserves the direct item-reference comparison, including empty-stack behavior. Other stack-sensitive expressions are deliberately left unresolved.
- Full-duration completion is separate: use `Item#finishUsingItem(ItemStack, Level, LivingEntity)` only for the completion path. It must not stand in for early release. For source callbacks, ModPort preserves multiple direct registered `PotionInit` effects in source order, fixed stack consumption, and simple local `void` helper calls. Compiled callbacks also preserve direct effects/consumption and inline one same-class `void` helper with direct local arguments. Conditional branches, helper chains, and complex arguments remain unresolved.

The callback signatures above describe the target API contract; a signature mapping alone does not mean that a converter has recovered or generated the callback body. Source/compiled body recovery, hand/stack identity, logical-side behavior, and generated-world timing still require separate implementation and verification.

### `DeferredRegister.Items`

All registries use `DeferredRegister` to register their contents, and items are no exceptions. However, due to the fact that adding new items is such an essential feature of an overwhelming amount of mods, NeoForge provides the `DeferredRegister.Items` helper class that extends `DeferredRegister<Item>` and provides some item-specific helpers:

```java
public static final DeferredRegister.Items ITEMS = DeferredRegister.createItems(ExampleMod.MOD_ID);

public static final Supplier<Item> EXAMPLE_ITEM = ITEMS.registerItem(
    "example_item",
    Item::new, // The factory that the properties will be passed into.
    new Item.Properties() // The properties to use.
);
```

Internally, this will simply call `ITEMS.register("example_item", () -> new Item(new Item.Properties()))` by applying the properties parameter to the provided item factory (which is commonly the constructor).

If you want to use `Item::new`, you can leave out the factory entirely and use the `simple` method variant:

```java
public static final Supplier<Item> EXAMPLE_ITEM = ITEMS.registerSimpleItem(
    "example_item",
    new Item.Properties() // The properties to use.
);
```

This does the exact same as the previous example, but is slightly shorter. Of course, if you want to use a subclass of `Item` and not `Item` itself, you will have to use the previous method instead.

Both of these methods also have overloads that omit the `new Item.Properties()` parameter:

```java
public static final Supplier<Item> EXAMPLE_ITEM = ITEMS.registerItem("example_item", Item::new);
// Variant that also omits the Item::new parameter
public static final Supplier<Item> EXAMPLE_ITEM = ITEMS.registerSimpleItem("example_item");
```

Finally, there's also shortcuts for block items:

```java
public static final Supplier<BlockItem> EXAMPLE_BLOCK_ITEM = ITEMS.registerSimpleBlockItem(
    "example_block",
    ExampleBlocksClass.EXAMPLE_BLOCK, new Item.Properties()
);
// Variant that omits the properties parameter:
public static final Supplier<BlockItem> EXAMPLE_BLOCK_ITEM = ITEMS.registerSimpleBlockItem(
    "example_block",
    ExampleBlocksClass.EXAMPLE_BLOCK
);
// Variant that omits the name parameter, instead using the block's registry name:
public static final Supplier<BlockItem> EXAMPLE_BLOCK_ITEM = ITEMS.registerSimpleBlockItem(
    ExampleBlocksClass.EXAMPLE_BLOCK,
    new Item.Properties()
);
// Variant that omits both the name and the properties:
public static final Supplier<BlockItem> EXAMPLE_BLOCK_ITEM = ITEMS.registerSimpleBlockItem(
    ExampleBlocksClass.EXAMPLE_BLOCK
);
```

:::note
If you keep your registered blocks in a separate class, you should classload your blocks class before your items class.
:::

### Resources

If you register your item and get your item (via `/give` or through a [creative tab][creativetabs]), you will find it to be missing a proper model and texture. This is because textures and models  are handled by Minecraft's resource system.

For every item, you will want to add - or [generate][datagen] - JSON files for the following:

- An [item model][model] with an associated [texture]
- A [translation][i18n]
- A [recipe][recipes] (optional)
- Some item [tags] (optional)

For all of the above, also reference the files and data generators of similar vanilla blocks.

## `ItemStack`s

Like with blocks and blockstates, most places where you'd expect an `Item` actually use an `ItemStack` instead. `ItemStack`s represent a stack of one or multiple items in a container, e.g. an inventory. Again like with blocks and blockstates, methods should be overridden by the `Item` and called on the `ItemStack`, and many methods in `Item` get an `ItemStack` instance passed in.

An `ItemStack` consists of three major parts:

- The `Item` it represents, obtainable through `ItemStack#getItem`.
- The stack size, typically between 1 and 64, obtainable through `getCount` and changeable through `setCount` or `shrink`.
- The [data components][datacomponents] map, where stack-specific data is stored. Obtainable through `getComponents`. The components values are typically accessed and mutated via `has`, `get`, `set`, `update`, and `remove`.

To create a new `ItemStack`, call `new ItemStack(Item)`, passing in the backing item. By default, this uses a count of 1 and no NBT data; there are constructor overloads that accept a count and NBT data as well if needed.

`ItemStack`s are mutable objects (see below), however it is sometimes required to treat them as immutables. If you need to modify an `ItemStack` that is to be treated immutable, you can clone the stack using `#copy` or `#copyWithCount` if a specific stack size should be used.

If you want to represent that a stack has no item, use `ItemStack.EMPTY`. If you want to check whether an `ItemStack` is empty, call `#isEmpty`.

### Mutability of `ItemStack`s

`ItemStack`s are mutable objects. This means that if you call for example `#setCount` or any data component map methods, the `ItemStack` itself will be modified. Vanilla uses the mutability of `ItemStack`s extensively, and several methods rely on it. For example, `#split` splits the given amount off the stack it is called on, both modifying the caller and returning a new `ItemStack` in the process.

However, this can sometimes lead to issues when dealing with multiple `ItemStack`s at once. The most common instance where this arises is when handling inventory slots, since you have to consider both the `ItemStack` currently selected by the cursor, as well as the `ItemStack` you are trying to insert to/extract from.

:::tip
When in doubt, better be safe than sorry and `#copy` the stack.
:::

### JSON Representation

In many situations, for example [recipes], item stacks need to be represented as JSON objects. An item stack's JSON representation looks the following way:

```json5
{
    // The item ID. Required.
    "id": "minecraft:dirt",
    // The item stack count. Optional, defaults to 1.
    "count": 4,
    // A map of data components. Optional, defaults to an empty map.
    "components": {
        "minecraft:enchantment_glint_override": true
    }
}
```

## Creative Tabs

By default, your item will only be available through `/give` and not appear in the creative inventory. Let's change that!

The way you get your item into the creative menu depends on what tab you want to add it to.

### Existing Creative Tabs

:::note
This method is for adding your items to Minecraft's tabs, or to other mods' tabs. To add items to your own tabs, see below.
:::

An item can be added to an existing `CreativeModeTab` via the `BuildCreativeModeTabContentsEvent`, which is fired on the [mod event bus][modbus], only on the [logical client][sides]. Add items by calling `event#accept`.

```java
//MyItemsClass.MY_ITEM is a Supplier<? extends Item>, MyBlocksClass.MY_BLOCK is a Supplier<? extends Block>
@SubscribeEvent // on the mod event bus
public static void buildContents(BuildCreativeModeTabContentsEvent event) {
    // Is this the tab we want to add to?
    if (event.getTabKey() == CreativeModeTabs.INGREDIENTS) {
        event.accept(MyItemsClass.MY_ITEM.get());
        // Accepts an ItemLike. This assumes that MY_BLOCK has a corresponding item.
        event.accept(MyBlocksClass.MY_BLOCK.get());
    }
}
```

The event also provides some extra information, such as `getFlags` to get the list of enabled feature flags, or `hasPermissions` to check if the player has permissions to view the operator items tab.

### Custom Creative Tabs

`CreativeModeTab`s are a registry, meaning custom `CreativeModeTab`s must be [registered][registering]. Creating a creative tab uses a builder system, the builder is obtainable through `CreativeModeTab#builder`. The builder provides options to set the title, icon, default items, and a number of other properties. In addition, NeoForge provides additional methods to customize the tab's image, label and slot colors, where the tab should be ordered, etc.

```java
//CREATIVE_MODE_TABS is a DeferredRegister<CreativeModeTab>
public static final Supplier<CreativeModeTab> EXAMPLE_TAB = CREATIVE_MODE_TABS.register("example", () -> CreativeModeTab.builder()
    //Set the title of the tab. Don't forget to add a translation!
    .title(Component.translatable("itemGroup." + MOD_ID + ".example"))
    //Set the icon of the tab.
    .icon(() -> new ItemStack(MyItemsClass.EXAMPLE_ITEM.get()))
    //Add your items to the tab.
    .displayItems((params, output) -> {
        output.accept(MyItemsClass.MY_ITEM.get());
        // Accepts an ItemLike. This assumes that MY_BLOCK has a corresponding item.
        output.accept(MyBlocksClass.MY_BLOCK.get());
    })
    .build()
);
```

## `ItemLike`

`ItemLike` is an interface implemented by `Item`s and [`Block`s][block] in vanilla. It defines the method `#asItem`, which returns an item representation of whatever the object actually is: `Item`s just return themselves, while `Block`s return their associated `BlockItem` if available, and `Blocks.AIR` otherwise. `ItemLike`s are used in various contexts where the "origin" of the item isn't important, for example in many [data generators][datagen].

It is also possible to implement `ItemLike` on your custom objects. Simply override `#asItem` and you're good to go.

[block]: ../blocks/index.md
[blockstates]: ../blocks/states.md
[breaking]: ../blocks/index.md#breaking-a-block
[creativetabs]: #creative-tabs
[datacomponents]: ./datacomponents.md
[datagen]: ../resources/index.md#data-generation
[food]: #food
[hunger]: https://minecraft.wiki/w/Hunger#Mechanics
[i18n]: ../resources/client/i18n.md
[interactionpipeline]: interactionpipeline.md
[loottables]: ../resources/server/loottables/index.md
[mobeffectinstance]: mobeffects.md#mobeffectinstances
[modbus]: ../concepts/events.md#event-buses
[model]: ../resources/client/models/index.md
[recipes]: ../resources/server/recipes/index.md
[registering]: ../concepts/registries.md#methods-for-registering
[resources]: ../resources/index.md#assets
[sides]: ../concepts/sides.md
[tags]: ../resources/server/tags.md
[texture]: ../resources/client/textures.md
[wikicomponents]: https://minecraft.wiki/w/Data_component_format
