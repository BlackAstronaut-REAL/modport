# Default JEI and EMI integration

ModPort's NeoForge 1.21.1 target emits optional Just Enough Items (JEI) and EMI plugin entrypoints for each converted mod. The viewer APIs are compile-only dependencies: the generated mod does not bundle either viewer, and it remains usable when neither viewer is installed. When both viewers are present, both plugins are registered.

## What is exposed

- **Vanilla-style recipes:** crafting, smelting/cooking, brewing, smithing, stonecutting, and other supported data-driven recipe types remain ordinary Minecraft datapack recipes. JEI and EMI discover these through their built-in recipe integrations; ModPort does not create duplicate custom entries for them.
- **Custom machine recipes:** each supported recovered machine gets a dedicated category and its source machine blocks are registered as catalysts/workstations. Ingredient counts, outputs, catalysts, fuel, matching mode, and processing ticks are included where recovered. Recipes whose runtime adapter is not supported stay in the analysis catalog and are not shown as craftable recipes.
- **Mob drops:** entity loot-table outputs and direct `LegacyDrops.drop` calls emitted into converted entity classes are listed against the relevant mob/spawn egg. Nested loot-table references and nested item-tag references are expanded across namespaces, with cycle protection, while retaining the originating mob/chest/block source.
- **Block drops:** block loot-table outputs, source-recovered tool-gated mining bonuses, special harvest rewards, direct block-interaction rewards, and projectile-triggered block drops are listed against the block. Required tools/items and source conditions are retained where recovered.
- **Other loot:** chest, fishing, archaeology, and gameplay loot-table outputs are grouped into an obtaining-method category. Legacy `ChestGenHooks` additions are also read from the generated `LootTableLoadEvent` handler, including their source chest table, count range, and relative custom-pool weight.

Both plugins share the same normalized acquisition data. This keeps JEI and EMI results aligned and makes the data available to future compatibility layers.

## Generated files

- `src/main/java/<package>/client/compat/jei/ModportJeiPlugin.java`
- `src/main/java/<package>/client/compat/emi/ModportEmiPlugin.java`
- `src/main/resources/data/<modid>/modport/acquisition_catalog.json`

The JSON catalog contains the recovered custom machine recipes and obtaining methods, including unsupported machine recipes for audit purposes. The conversion report and `port-status.json` include counts for both viewer integrations.

## Machine recipe presentation

- Fossil Combiner recipes retain all 15 fixed positions in a four-column layout. Empty positions are drawn as blank slot frames, not removed or treated as ingredients.
- Chemistry Table recipes show their nine ingredients as numbered, ordered selection steps, separate from the three physical input slots. Each step tells the player to select the matching one of those physical inputs; the viewer does not invent a fixed slot mapping.
- Fuel-driven machines show the recovered fuel burn duration independently from the recipe's processing duration.

## Accuracy boundaries

Loot-table entries are possible outputs, not guaranteed drops. The catalog and viewer do not invent probabilities from arbitrary loot conditions, pool rolls, or random-choice structures. Legacy chest-hook weights are displayed as weights within the generated custom pool, not as overall chest probabilities. Where the legacy source provides an explicit mining-bonus chance, that chance is shown; where a loot-table roll or legacy mob drop count is dynamic, the viewer avoids claiming an exact count. Unsupported source behavior is left pending rather than represented as a working recipe.

This is the default viewer foundation. Further source-specific acquisition adapters can add quest rewards, trading, block interactions, fishing hooks, custom event rewards, or other non-loot-table methods to the same catalog without changing the JEI/EMI presentation layer.
