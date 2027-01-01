//! NeoForge 1.21.1 JSON resources and runtime writer for recovered machine recipes.
use anyhow::Result;
use serde_json::json;
use std::fs;
use std::path::Path;

use crate::conversion::recipes::machine_recipes::NativeMachineRecipePlan;

pub fn write_machine_recipe_resources(
    resources_root: &Path,
    target_modid: &str,
    recipes: &[NativeMachineRecipePlan],
) -> Result<Vec<String>> {
    let mut generated = Vec::new();
    for recipe in recipes {
        let directory = resources_root.join("data").join(target_modid).join("modport_machine_recipes").join(&recipe.machine_id);
        fs::create_dir_all(&directory)?;
        let path = directory.join(format!("{}.json", recipe.recipe_id));
        let payload = json!({
            "machine": recipe.machine_id,
            "ingredients": recipe.ingredients,
            "result": recipe.result_item,
            "count": recipe.result_count,
            "matching": recipe.matching_mode,
            "catalyst": recipe.catalyst_item,
            "fuel": recipe.fuel_item,
            "fuel_burn_ticks": recipe.fuel_burn_ticks,
            "cook_ticks": recipe.cook_ticks,
            "runtime_supported": recipe.runtime_supported
        });
        fs::write(&path, format!("{}\n", serde_json::to_string_pretty(&payload)?))?;
        generated.push(path.strip_prefix(resources_root).unwrap_or(&path).to_string_lossy().replace('\\', "/"));
    }
    Ok(generated)
}

/// Emit the shared inventory matcher used by generated machine block entities.
pub fn generate_machine_recipe_runtime_java(package: &str, recipes: &[NativeMachineRecipePlan]) -> String {
    let mut body = format!(r#"package {package}.registry;

import java.util.ArrayList;
import java.util.List;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.Container;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.Items;

public final class ModMachineRecipes {{
    private record Entry(String machine, String[] ingredients, int[] counts, String result, int resultCount, String matching, String catalyst, String fuel, int fuelTicks, int cookTicks) {{}}
    private static final List<Entry> RECIPES = new ArrayList<>();
    static {{
"#);
    for recipe in recipes.iter().filter(|recipe| recipe.runtime_supported) {
        let ingredients = recipe.ingredients.iter().map(|ingredient| format!("\"{}\"", ingredient.item.as_deref().unwrap_or(""))).collect::<Vec<_>>().join(", ");
        let counts = recipe.ingredients.iter().map(|ingredient| ingredient.count.to_string()).collect::<Vec<_>>().join(", ");
        body.push_str(&format!(
            "        RECIPES.add(new Entry(\"{machine}\", new String[]{{{ingredients}}}, new int[]{{{counts}}}, \"{result}\", {count}, \"{matching}\", \"{catalyst}\", \"{fuel}\", {fuel_ticks}, {cook_ticks}));\n",
            machine = recipe.machine_id, ingredients = ingredients, counts = counts,
            result = recipe.result_item, count = recipe.result_count, matching = recipe.matching_mode,
            catalyst = recipe.catalyst_item.as_deref().unwrap_or(""),
            fuel = recipe.fuel_item.as_deref().unwrap_or(""),
            fuel_ticks = recipe.fuel_burn_ticks, cook_ticks = recipe.cook_ticks
        ));
    }
    body.push_str(r#"    }

    private ModMachineRecipes() {}

    private static String key(ItemStack stack) {
        return BuiltInRegistries.ITEM.getKey(stack.getItem()).toString();
    }

    public static boolean isFuelItem(String machine, ItemStack stack) {
        if (stack.isEmpty()) return false;
        String itemId = key(stack);
        for (Entry recipe : RECIPES) {
            if (recipe.machine().equals(machine) && !recipe.fuel().isBlank()
                    && recipe.fuel().equals(itemId)) return true;
        }
        return false;
    }

    public static boolean tick(String machine, Container inventory, int[] machineState) {
        if (inventory.getContainerSize() < 2) return false;
        int outputIndex = inventory.getContainerSize() - 1;

        // Choose the recipe matching the current input before advancing shared
        // machine fuel/progress state. A machine may have many recipes and must
        // only burn/tick once per game tick.
        Entry fallbackFuelRecipe = null;
        Entry activeFuelRecipe = null;
        int fallbackFuelRecipeIndex = -1;
        int activeFuelRecipeIndex = -1;
        if (inventory.getContainerSize() == 3) {
            for (int recipeIndex = 0; recipeIndex < RECIPES.size(); recipeIndex++) {
                Entry candidate = RECIPES.get(recipeIndex);
                if (!candidate.machine().equals(machine) || !candidate.matching().equals("fuel_smelting")) continue;
                if (fallbackFuelRecipe == null) {
                    fallbackFuelRecipe = candidate;
                    fallbackFuelRecipeIndex = recipeIndex;
                }
                String expected = candidate.ingredients().length == 0 ? "" : candidate.ingredients()[0];
                ItemStack input = inventory.getItem(0);
                if (!expected.isEmpty() && !input.isEmpty() && key(input).equals(expected)) {
                    activeFuelRecipe = candidate;
                    activeFuelRecipeIndex = recipeIndex;
                    break;
                }
            }
        }
        if (fallbackFuelRecipe != null) {
            Entry selected = activeFuelRecipe == null ? fallbackFuelRecipe : activeFuelRecipe;
            int selectedIndex = activeFuelRecipe == null ? fallbackFuelRecipeIndex : activeFuelRecipeIndex;
            return tickFuel(selected, inventory, machineState, selectedIndex + 1);
        }

        // Non-fuel recipes are menu recipes: refreshMenu previews them and
        // consumeMenuOutput consumes them only when the output slot is taken.
        // The Chemistry Table uses its separate sequence button handler.
        return false;
    }

    private static boolean tickFuel(Entry recipe, Container inventory, int[] state, int recipeIdentity) {
        if (inventory.getContainerSize() != 3 || state == null || state.length < 4) return false;
        boolean changed = false;
        if (state[3] != recipeIdentity) {
            // A shared machine has one progress counter. Reset it when a
            // different recipe becomes active so progress cannot leak between
            // two inputs/results in the same machine.
            state[2] = 0;
            state[3] = recipeIdentity;
            changed = true;
        }
        ItemStack input = inventory.getItem(0);
        ItemStack fuel = inventory.getItem(1);
        ItemStack output = inventory.getItem(2);
        if (state[0] > 0) {
            state[0]--;
            changed = true;
        }

        String expected = recipe.ingredients().length == 0 ? "" : recipe.ingredients()[0];
        int requiredInputCount = recipe.counts().length == 0 ? 1 : Math.max(1, recipe.counts()[0]);
        boolean inputMatches = !input.isEmpty() && !expected.isEmpty()
            && key(input).equals(expected) && input.getCount() >= requiredInputCount;
        if (!inputMatches) {
            int cooled = Math.max(0, state[2] - 2);
            changed |= cooled != state[2];
            state[2] = cooled;
            return changed;
        }

        ResourceLocation resultId = ResourceLocation.tryParse(recipe.result());
        ResourceLocation fuelId = ResourceLocation.tryParse(recipe.fuel());
        if (resultId == null || fuelId == null) return changed;
        var resultItem = BuiltInRegistries.ITEM.get(resultId);
        var fuelItem = BuiltInRegistries.ITEM.get(fuelId);
        if (!output.isEmpty() && !ItemStack.isSameItem(output, new ItemStack(resultItem))) {
            changed |= state[2] != 0;
            state[2] = 0;
            return changed;
        }
        if (!output.isEmpty() && output.getCount() + recipe.resultCount() > output.getMaxStackSize()) {
            changed |= state[2] != 0;
            state[2] = 0;
            return changed;
        }

        if (state[0] <= 0 && !fuel.isEmpty() && fuel.is(fuelItem)) {
            fuel.shrink(1);
            state[0] = recipe.fuelTicks();
            state[1] = recipe.fuelTicks();
            changed = true;
            inventory.setChanged();
        }
        if (state[0] <= 0) {
            int cooled = Math.max(0, state[2] - 2);
            changed |= cooled != state[2];
            state[2] = cooled;
            return changed;
        }

        state[2]++;
        changed = true;
        if (state[2] >= recipe.cookTicks()) {
            state[2] = 0;
            input.shrink(requiredInputCount);
            if (output.isEmpty()) inventory.setItem(2, new ItemStack(resultItem, recipe.resultCount()));
            else output.grow(recipe.resultCount());
            inventory.setChanged();
        }
        return changed;
    }

    public static boolean tickSequence(String machine, Container inventory, int[] sequence, int sequenceSize) {
        if (sequenceSize != 9 || inventory.getContainerSize() != 4) return false;
        int outputIndex = inventory.getContainerSize() - 1;
        for (Entry recipe : RECIPES) {
            if (!recipe.machine().equals(machine) || !recipe.matching().equals("sequence")
                    || recipe.ingredients().length != 9) continue;
            boolean matches = true;
            for (int step = 0; step < 9; step++) {
                int slot = sequence[step];
                if (slot < 0 || slot >= 3) { matches = false; break; }
                ItemStack stack = inventory.getItem(slot);
                String expected = recipe.ingredients()[step];
                if (expected == null || expected.isEmpty() || stack.isEmpty() || !key(stack).equals(expected)) {
                    matches = false;
                    break;
                }
            }
            if (!matches) continue;
            ResourceLocation resultId = ResourceLocation.tryParse(recipe.result());
            if (resultId == null) continue;
            var resultItem = BuiltInRegistries.ITEM.get(resultId);
            ItemStack output = inventory.getItem(outputIndex);
            if (!output.isEmpty() && !ItemStack.isSameItem(output, new ItemStack(resultItem))) continue;
            if (!output.isEmpty() && output.getCount() + recipe.resultCount() > output.getMaxStackSize()) continue;
            int[] consume = new int[3];
            for (int step = 0; step < 9; step++) {
                consume[sequence[step]]++;
            }
            boolean enough = true;
            for (int slot = 0; slot < 3; slot++) {
                if (inventory.getItem(slot).getCount() < consume[slot]) { enough = false; break; }
            }
            if (!enough) continue;
            for (int slot = 0; slot < 3; slot++) {
                if (consume[slot] > 0) inventory.getItem(slot).shrink(consume[slot]);
            }
            if (output.isEmpty()) inventory.setItem(outputIndex, new ItemStack(resultItem, recipe.resultCount()));
            else output.grow(recipe.resultCount());
            inventory.setChanged();
            return true;
        }
        return false;
    }

    /** Refreshes menu-owned input/output inventories without consuming ingredients. */
    public static void refreshMenu(String machineId, Container inventory) {
        if (inventory == null || inventory.getContainerSize() < 2) return;
        int outputIndex = inventory.getContainerSize() - 1;
        Entry selected = null;
        for (Entry recipe : RECIPES) {
            if (!recipe.machine().equals(machineId) || recipe.matching().equals("fuel_smelting") || recipe.matching().equals("sequence")) continue;
            if (match(recipe, inventory, outputIndex) != null) {
                selected = recipe;
                break;
            }
        }
        ItemStack output = ItemStack.EMPTY;
        if (selected != null) {
            Item item = resolve(selected.result());
            if (item != Items.AIR) output = new ItemStack(item, Math.max(1, selected.resultCount()));
        }
        if (!ItemStack.matches(inventory.getItem(outputIndex), output)) {
            inventory.setItem(outputIndex, output);
        }
    }

    /** Consumes the exact inputs for a menu result only after the result is taken. */
    public static void consumeMenuOutput(String machineId, Container inventory, ItemStack taken) {
        if (inventory == null || inventory.getContainerSize() < 2 || taken == null || taken.isEmpty()) return;
        int outputIndex = inventory.getContainerSize() - 1;
        ItemStack output = taken;
        for (Entry recipe : RECIPES) {
            if (!recipe.machine().equals(machineId)
                    || recipe.matching().equals("fuel_smelting")
                    || recipe.matching().equals("sequence")) continue;
            Item expectedResult = resolve(recipe.result());
            if (expectedResult == Items.AIR
                    || !ItemStack.isSameItem(output, new ItemStack(expectedResult))
                    || output.getCount() < recipe.resultCount()) continue;
            int[] consumed = match(recipe, inventory, outputIndex);
            if (consumed == null) continue;
            for (int slot = 0; slot < consumed.length && slot < outputIndex; slot++) {
                int amount = consumed[slot];
                if (amount <= 0) continue;
                ItemStack input = inventory.getItem(slot);
                if (!input.isEmpty()) {
                    input.shrink(amount);
                    inventory.setItem(slot, input.isEmpty() ? ItemStack.EMPTY : input);
                }
            }
            return;
        }
    }

    private static int[] match(Entry recipe, Container inventory, int inputCount) {
        String[] expected = recipe.ingredients();
        int[] required = recipe.counts();
        int[] consumed = new int[inputCount];
        if (recipe.matching().equals("hybrid")) {
            if (inputCount != 6 || expected.length != 6) return null;
            boolean firstOrder = consumeOne(expected[0], required[0], inventory, consumed, 0)
                    && consumeOne(expected[1], required[1], inventory, consumed, 1);
            if (!firstOrder) {
                java.util.Arrays.fill(consumed, 0);
                if (!consumeOne(expected[1], required[1], inventory, consumed, 0)
                        || !consumeOne(expected[0], required[0], inventory, consumed, 1)) return null;
            }
            if (!consumeOne(expected[2], required[2], inventory, consumed, 2)) return null;
            if (!matchUnordered(expected, required, inventory, consumed, 3, 6, 3, 6)) return null;
            for (int slot = 0; slot < inputCount; slot++) {
                if (!inventory.getItem(slot).isEmpty() && consumed[slot] == 0) return null;
            }
            return consumed;
        }
        if (recipe.matching().equals("unordered")) {
            return matchUnordered(expected, required, inventory, consumed, 0, expected.length, 0, inputCount) ? consumed : null;
        }
        if (recipe.matching().equals("unordered_catalyst")) {
            if (expected.length + 1 != inputCount) return null;
            if (!matchUnordered(expected, required, inventory, consumed, 0, expected.length, 0, expected.length)) return null;
            ItemStack catalyst = inventory.getItem(inputCount - 1);
            if (recipe.catalyst() == null || recipe.catalyst().isEmpty()
                    || catalyst.isEmpty() || !key(catalyst).equals(recipe.catalyst())) return null;
            consumed[inputCount - 1] = 1;
            return consumed;
        }
        if (expected.length != inputCount) return null;
        for (int slot = 0; slot < inputCount; slot++) {
            if (!consumeOne(expected[slot], required[slot], inventory, consumed, slot)) return null;
        }
        return consumed;
    }

    private static boolean consumeOne(String item, int required, Container inventory, int[] consumed, int slot) {
        ItemStack stack = inventory.getItem(slot);
        if (item == null || item.isEmpty()) return stack.isEmpty();
        if (stack.isEmpty() || !key(stack).equals(item) || stack.getCount() < required) return false;
        consumed[slot] += required;
        return true;
    }

    private static boolean matchUnordered(
            String[] expected, int[] required, Container inventory, int[] consumed,
            int firstIngredient, int endIngredient, int firstSlot, int endSlot
    ) {
        for (int ingredient = firstIngredient; ingredient < endIngredient; ingredient++) {
            String item = expected[ingredient];
            if (item == null || item.isEmpty()) continue;
            int remaining = required[ingredient];
            for (int slot = firstSlot; slot < endSlot && slot < inventory.getContainerSize() && slot < consumed.length && remaining > 0; slot++) {
                ItemStack stack = inventory.getItem(slot);
                if (!stack.isEmpty() && key(stack).equals(item)) {
                    int available = stack.getCount() - consumed[slot];
                    if (available > 0) {
                        int take = Math.min(remaining, available);
                        consumed[slot] += take;
                        remaining -= take;
                    }
                }
            }
            if (remaining > 0) return false;
        }
        for (int slot = firstSlot; slot < endSlot && slot < consumed.length; slot++) {
            if (!inventory.getItem(slot).isEmpty() && consumed[slot] == 0) return false;
        }
        return true;
    }
    /** Resolve normalized registry ids without defaulting mod items to minecraft. */
    private static Item resolve(String id) {
        ResourceLocation location = ResourceLocation.tryParse(id);
        return location == null ? Items.AIR : BuiltInRegistries.ITEM.get(location);
    }
}
"#);
    body
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::conversion::recipes::machine_recipes::NativeMachineIngredient;
    use tempfile::tempdir;

    #[test]
    fn generated_runtime_preserves_hybrid_and_catalyst_recipe_modes() {
        let recipes = vec![
            NativeMachineRecipePlan {
                machine_id: "modulator".into(), source_recipe_class: "ModulatorRecipes".into(),
                source_path: "ModulatorRecipes.java".into(), recipe_id: "modulator_prime_helmet".into(),
                ingredients: (0..6).map(|index| NativeMachineIngredient {
                    item: Some(format!("newmod:item_{index}")), count: 1,
                }).collect(),
                result_item: "newmod:prime_helmet".into(), result_count: 1,
                matching_mode: "hybrid".into(), catalyst_item: None, fuel_item: None, fuel_burn_ticks: 0, cook_ticks: 0, associated_blocks: vec!["modulator".into()],
                gui_slot_count: 7, runtime_supported: true, warnings: Vec::new(),
            },
            NativeMachineRecipePlan {
                machine_id: "module_creator".into(), source_recipe_class: "ModuleCreatorRecipes".into(),
                source_path: "ModuleCreatorRecipes.java".into(), recipe_id: "module_creator_power".into(),
                ingredients: (0..3).map(|index| NativeMachineIngredient {
                    item: Some(format!("newmod:ingredient_{index}")), count: 1,
                }).collect(),
                result_item: "newmod:module_power".into(), result_count: 1,
                matching_mode: "unordered_catalyst".into(), catalyst_item: Some("newmod:module_container".into()), fuel_item: None, fuel_burn_ticks: 0, cook_ticks: 0, associated_blocks: vec!["module_creator".into()],
                gui_slot_count: 5, runtime_supported: true, warnings: Vec::new(),
            },
        ];
        let java = generate_machine_recipe_runtime_java("com.example", &recipes);
        assert!(java.contains("\"hybrid\""));
        assert!(java.contains("\"unordered_catalyst\""));
        assert!(java.contains("expected.length + 1 != inputCount"));
        assert!(java.contains("consumed[inputCount - 1] = 1"));
        assert!(java.contains("!key(catalyst).equals(recipe.catalyst())"));
        assert!(java.contains("private static boolean tickFuel"));
        assert!(java.contains("state[2] >= recipe.cookTicks()"));
        assert!(java.contains("String fuel, int fuelTicks, int cookTicks"));
        let tick_start = java.find("public static boolean tick(String machine").unwrap();
        let tick_end = tick_start + java[tick_start..]
            .find("private static boolean tickFuel").unwrap();
        let tick_body = &java[tick_start..tick_end];
        assert!(tick_body.contains("return tickFuel(selected, inventory, machineState, selectedIndex + 1)"));
        assert!(tick_body.contains("return false;"));
        assert!(!tick_body.contains("for (Entry recipe : RECIPES)"),
            "ordinary GUI recipes must not auto-consume from the block-entity ticker");
        assert!(java.contains("public static void refreshMenu(String machineId, Container inventory)"));
        assert!(java.contains("public static void consumeMenuOutput(String machineId, Container inventory, ItemStack taken)"));
        assert!(!java.contains("recipe.runtimeSupported()"),
            "runtime-supported recipes are already filtered before Entry creation");
        assert!(java.contains("recipe.matching().equals(\"fuel_smelting\")"));
        assert!(java.contains("!ItemStack.isSameItem(output, new ItemStack(expectedResult))")
            || java.contains("!ItemStack.isSameItem(output, new ItemStack(expectedResult))"));
        assert!(java.contains("public static boolean tickSequence"));
        assert!(java.contains("public static void refreshMenu(String machineId, Container inventory)"));
        assert!(java.contains("public static void consumeMenuOutput(String machineId, Container inventory, ItemStack taken)"));
        assert!(java.contains("ItemStack.matches(inventory.getItem(outputIndex), output)"));
        assert!(java.contains("consume[sequence[step]]++"));
    }

    #[test]
    fn generated_sequence_runtime_consumes_all_nine_selections_and_stacks_output() {
        let recipe = NativeMachineRecipePlan {
            machine_id: "sequence_machine".into(),
            source_recipe_class: "SequenceMachineRecipes".into(),
            source_path: "SequenceMachineRecipes.class".into(),
            recipe_id: "sequence_machine_output".into(),
            ingredients: (0..9).map(|index| NativeMachineIngredient {
                item: Some(format!("newmod:ingredient_{index}")),
                count: 1,
            }).collect(),
            result_item: "newmod:output".into(),
            result_count: 1,
            matching_mode: "sequence".into(),
            catalyst_item: None,
            fuel_item: None,
            fuel_burn_ticks: 0,
            cook_ticks: 0,
            associated_blocks: vec!["sequence_machine".into()],
            gui_slot_count: 4,
            runtime_supported: true,
            warnings: Vec::new(),
        };
        let java = generate_machine_recipe_runtime_java("com.example", &[recipe]);
        assert!(java.contains("for (int step = 0; step < 9; step++)"));
        assert!(java.contains("consume[sequence[step]]++"));
        assert!(java.contains("!ItemStack.isSameItem(output, new ItemStack(resultItem))"));
        assert!(java.contains("output.getCount() + recipe.resultCount() > output.getMaxStackSize()"));
        assert!(java.contains("else output.grow(recipe.resultCount())"));
    }

    #[test]
    fn fuel_runtime_selects_matching_recipe_before_advancing_shared_progress() {
        let recipes = vec![
            NativeMachineRecipePlan {
                machine_id: "infuser".into(),
                source_recipe_class: "InfuserRecipes".into(),
                source_path: "InfuserRecipes.java".into(),
                recipe_id: "infuser_first".into(),
                ingredients: vec![NativeMachineIngredient { item: Some("newmod:first_input".into()), count: 1 }],
                result_item: "newmod:first_result".into(),
                result_count: 1,
                matching_mode: "fuel_smelting".into(),
                catalyst_item: None,
                fuel_item: Some("newmod:fuel".into()),
                fuel_burn_ticks: 500,
                cook_ticks: 100,
                associated_blocks: vec!["infuser".into()],
                gui_slot_count: 3,
                runtime_supported: true,
                warnings: Vec::new(),
            },
            NativeMachineRecipePlan {
                machine_id: "infuser".into(),
                source_recipe_class: "InfuserRecipes".into(),
                source_path: "InfuserRecipes.java".into(),
                recipe_id: "infuser_second".into(),
                ingredients: vec![NativeMachineIngredient { item: Some("newmod:second_input".into()), count: 1 }],
                result_item: "newmod:second_result".into(),
                result_count: 1,
                matching_mode: "fuel_smelting".into(),
                catalyst_item: None,
                fuel_item: Some("newmod:fuel".into()),
                fuel_burn_ticks: 500,
                cook_ticks: 100,
                associated_blocks: vec!["infuser".into()],
                gui_slot_count: 3,
                runtime_supported: true,
                warnings: Vec::new(),
            },
        ];
        let java = generate_machine_recipe_runtime_java("com.example", &recipes);
        assert!(java.contains("Entry fallbackFuelRecipe = null"));
        assert!(java.contains("Entry activeFuelRecipe = null"));
        assert!(java.contains("int selectedIndex = activeFuelRecipe == null ? fallbackFuelRecipeIndex : activeFuelRecipeIndex"));
        assert!(java.contains("tickFuel(selected, inventory, machineState, selectedIndex + 1)"));
        assert!(java.contains("tickFuel(Entry recipe, Container inventory, int[] state, int recipeIdentity)"));
        assert!(java.contains("if (state[3] != recipeIdentity)"));
        assert!(java.contains("state[2] = 0;"));
        assert!(java.contains("key(input).equals(expected)"));
        assert!(java.contains("return tickFuel(selected, inventory, machineState, selectedIndex + 1)"));
    }

    #[test]
    fn generated_fuel_machine_recipe_contains_fuel_and_cook_configuration() {
        let recipe = NativeMachineRecipePlan {
            machine_id: "nicronium_infuser".into(),
            source_recipe_class: "NicroniumInfuserRecipes".into(),
            source_path: "NicroniumInfuserRecipes.java".into(),
            recipe_id: "nicronium_infuser_infused_nicronium".into(),
            ingredients: vec![NativeMachineIngredient {
                item: Some("newmod:nicronium".into()), count: 1,
            }],
            result_item: "newmod:infused_nicronium".into(),
            result_count: 1,
            matching_mode: "fuel_smelting".into(),
            catalyst_item: None,
            fuel_item: Some("newmod:powerful_polarcronite".into()),
            fuel_burn_ticks: 1000,
            cook_ticks: 1500,
            associated_blocks: vec!["nicronium_infuser".into()],
            gui_slot_count: 3,
            runtime_supported: true,
            warnings: Vec::new(),
        };
        let java = generate_machine_recipe_runtime_java("com.example", &[recipe]);
        assert!(java.contains("\"fuel_smelting\", \"\", \"newmod:powerful_polarcronite\", 1000, 1500"));
        assert!(java.contains("fuel.shrink(1)"));
        assert!(java.contains("public static boolean isFuelItem(String machine, ItemStack stack)"));
        assert!(java.contains("recipe.machine().equals(machine) && !recipe.fuel().isBlank()"));
        assert!(java.contains("recipe.fuel().equals(itemId)"));
        assert!(java.contains("recipe.machine().equals(machine) && !recipe.fuel().isBlank()"));
        assert!(java.contains("state[2] >= recipe.cookTicks()"));
    }

    #[test]
    fn fuel_machine_uses_the_declared_input_stack_count() {
        let recipe = NativeMachineRecipePlan {
            machine_id: "counted_infuser".into(),
            source_recipe_class: "CountedInfuserRecipes".into(),
            source_path: "CountedInfuserRecipes.class".into(),
            recipe_id: "counted_ingot".into(),
            ingredients: vec![NativeMachineIngredient {
                item: Some("newmod:raw_ingot".into()), count: 3,
            }],
            result_item: "newmod:refined_ingot".into(),
            result_count: 1,
            matching_mode: "fuel_smelting".into(),
            catalyst_item: None,
            fuel_item: Some("newmod:coal_cell".into()),
            fuel_burn_ticks: 200,
            cook_ticks: 100,
            associated_blocks: vec!["counted_infuser".into()],
            gui_slot_count: 3,
            runtime_supported: true,
            warnings: Vec::new(),
        };
        let java = generate_machine_recipe_runtime_java("com.example", &[recipe]);
        assert!(java.contains("int requiredInputCount = recipe.counts().length == 0 ? 1 : Math.max(1, recipe.counts()[0])"));
        assert!(java.contains("key(input).equals(expected) && input.getCount() >= requiredInputCount"));
        assert!(java.contains("input.shrink(requiredInputCount)"));
    }

    #[test]
    fn generated_runtime_has_ordered_and_unordered_slot_matching() {
        let recipe = NativeMachineRecipePlan {
            machine_id: "press".into(), source_recipe_class: "PressRecipes".into(),
            source_path: "PressRecipes.java".into(), recipe_id: "press_ingot".into(),
            ingredients: vec![
                NativeMachineIngredient { item: Some("newmod:ore".into()), count: 2 },
                NativeMachineIngredient { item: None, count: 0 },
            ],
            result_item: "newmod:ingot".into(), result_count: 1, matching_mode: "ordered".into(), catalyst_item: None, fuel_item: None, fuel_burn_ticks: 0, cook_ticks: 0,
            associated_blocks: vec!["press".into()], gui_slot_count: 3, runtime_supported: true, warnings: Vec::new(),
        };
        let java = generate_machine_recipe_runtime_java("com.example", &[recipe]);
        assert!(java.contains("RECIPES.add(new Entry(\"press\""));
        assert!(java.contains("stack.getCount() < required"));
        assert!(java.contains("inventory.setChanged()"));
    }

    #[test]
    fn writes_machine_recipe_resources_from_normalized_plans() {
        let root = tempdir().unwrap();
        let recipe = NativeMachineRecipePlan {
            machine_id: "smelter".into(),
            source_recipe_class: "SmelterRecipes".into(),
            source_path: "SmelterRecipes.java".into(),
            recipe_id: "iron_ingot".into(),
            ingredients: vec![NativeMachineIngredient {
                item: Some("testmod:raw_ore".into()),
                count: 2,
            }],
            result_item: "testmod:iron_ingot".into(),
            result_count: 1,
            matching_mode: "ordered".into(),
            catalyst_item: None,
            fuel_item: None,
            fuel_burn_ticks: 0,
            cook_ticks: 0,
            associated_blocks: vec!["smelter".into()],
            gui_slot_count: 3,
            runtime_supported: true,
            warnings: Vec::new(),
        };

        let generated = write_machine_recipe_resources(root.path(), "testmod", &[recipe]).unwrap();
        assert_eq!(
            generated,
            vec!["data/testmod/modport_machine_recipes/smelter/iron_ingot.json"]
        );
        let contents = fs::read_to_string(root.path().join(&generated[0])).unwrap();
        let payload: serde_json::Value = serde_json::from_str(&contents).unwrap();
        assert_eq!(payload["machine"], "smelter");
        assert_eq!(payload["ingredients"][0]["item"], "testmod:raw_ore");
        assert_eq!(payload["ingredients"][0]["count"], 2);
        assert_eq!(payload["result"], "testmod:iron_ingot");
        assert_eq!(payload["count"], 1);
        assert_eq!(payload["runtime_supported"], true);
    }
}
