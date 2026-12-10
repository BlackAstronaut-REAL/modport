//! Extraction and native runtime support for recipes embedded in legacy machine classes.
//!
//! Unlike ordinary crafting JSON, these recipes are tied to a source machine and
//! must remain attached to that machine's menu/inventory.

use anyhow::Result;
use regex::Regex;
use serde::Serialize;
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

use crate::bytecode::{decode_instructions, ClassFile};
use crate::compiled_registry::CompiledRegistryIndex;

use crate::native_gui::{has_selection_sequence_buttons, NativeGuiPlan};
use crate::recipe_bridge::{java_recipe_item_ref, source_field_registered_names};

#[derive(Debug, Clone, Serialize)]
pub struct NativeMachineIngredient {
    pub item: Option<String>,
    pub count: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct NativeMachineRecipePlan {
    pub machine_id: String,
    pub source_recipe_class: String,
    pub source_path: String,
    pub recipe_id: String,
    pub ingredients: Vec<NativeMachineIngredient>,
    pub result_item: String,
    pub result_count: u32,
    pub matching_mode: String,
    pub catalyst_item: Option<String>,
    pub fuel_item: Option<String>,
    pub fuel_burn_ticks: u32,
    pub cook_ticks: u32,
    pub associated_blocks: Vec<String>,
    pub gui_slot_count: usize,
    pub runtime_supported: bool,
    pub warnings: Vec<String>,
}

fn collect_java_files(roots: &[PathBuf]) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for root in roots {
        if !root.exists() { continue; }
        for entry in WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if entry.file_type().is_file()
                && entry.path().extension().and_then(|ext| ext.to_str()).is_some_and(|ext| ext.eq_ignore_ascii_case("java")) {
                files.push(entry.into_path());
            }
        }
    }
    files.sort();
    files
}

fn snake_id(value: &str) -> String {
    let mut out = String::new();
    let mut previous_lower_or_digit = false;
    for ch in value.chars() {
        if ch.is_ascii_alphanumeric() {
            if ch.is_ascii_uppercase() && previous_lower_or_digit && !out.ends_with('_') { out.push('_'); }
            out.push(ch.to_ascii_lowercase());
            previous_lower_or_digit = ch.is_ascii_lowercase() || ch.is_ascii_digit();
        } else {
            if !out.is_empty() && !out.ends_with('_') { out.push('_'); }
            previous_lower_or_digit = false;
        }
    }
    out.trim_matches('_').to_owned()
}

fn simple_class_name(source: &str, path: &Path) -> String {
    Regex::new(r"\b(?:class|record|enum)\s+([A-Za-z_$][A-Za-z0-9_$]*)").ok()
        .and_then(|regex| regex.captures(source))
        .and_then(|capture| capture.get(1))
        .map(|value| value.as_str().to_owned())
        .or_else(|| path.file_stem().and_then(|s| s.to_str()).map(str::to_owned))
        .unwrap_or_else(|| "UnknownSource".to_owned())
}

fn native_item_id(reference: &str, source_modid: &str, target_modid: &str) -> Option<String> {
    let reference = reference.trim();
    if reference.is_empty() || reference.eq_ignore_ascii_case("Items.AIR") { return None; }
    if let Some(custom) = reference.strip_prefix("CUSTOM:") {
        let path = snake_id(custom);
        return (!path.is_empty()).then(|| format!("{target_modid}:{path}"));
    }
    if let Some(item) = reference.strip_prefix("Items.") { return Some(format!("minecraft:{}", snake_id(item))); }
    if let Some(block) = reference.strip_prefix("Blocks.") {
        return Some(format!("minecraft:{}", snake_id(block.trim_end_matches("#0"))));
    }
    if let Some((namespace, path)) = reference.split_once(':') {
        let namespace = if namespace.eq_ignore_ascii_case(source_modid) { target_modid } else { namespace };
        return Some(format!("{namespace}:{}", snake_id(path)));
    }
    None
}

fn registration_expression_map(roots: &[PathBuf], source_modid: &str) -> BTreeMap<String, String> {
    use crate::source::java::{extract_balanced, split_top_level};
    let mut map = BTreeMap::new();
    for path in collect_java_files(roots) {
        let Ok(bytes) = fs::read(&path) else { continue };
        let source = crate::source::java::strip_java_comments(&String::from_utf8_lossy(&bytes));
        for call in ["registerItem", "registerBlock"] {
            let mut cursor = 0usize;
            while let Some(relative) = source[cursor..].find(call) {
                let start = cursor + relative;
                let Some(paren_rel) = source[start + call.len()..].find('(') else { break };
                let paren = start + call.len() + paren_rel;
                let Ok((args_text, end)) = extract_balanced(&source, paren, '(', ')') else {
                    cursor = paren.saturating_add(1);
                    continue;
                };
                let args = split_top_level(&args_text, ',');
                if args.len() >= 2 {
                    let literals = Regex::new(r#""((?:\\.|[^"\\])*)""#).unwrap();
                    if let Some(raw) = literals.captures_iter(&args[1]).last().and_then(|c| c.get(1)) {
                        let registered = raw.as_str();
                        if let Some((namespace, item_path)) = registered.split_once(':') {
                            if namespace.eq_ignore_ascii_case(source_modid) {
                                map.insert(args[0].trim().to_owned(), snake_id(item_path));
                            }
                        } else {
                            map.insert(args[0].trim().to_owned(), snake_id(registered));
                        }
                    }
                }
                cursor = end.max(paren + 1);
            }
        }
    }
    map
}

fn resolve_item_expression(
    expression: &str,
    fields: &BTreeMap<String, BTreeSet<String>>,
    exact: &BTreeMap<String, String>,
    source_modid: &str,
    target_modid: &str,
) -> Option<String> {
    let expression = expression.trim();
    if expression.contains("field_190927_a") || expression == "ItemStack.EMPTY" { return None; }
    if let Some(path) = exact.get(expression) { return Some(format!("{target_modid}:{path}")); }
    let empty = BTreeMap::new();
    let reference = java_recipe_item_ref(expression, fields, &empty, source_modid);
    native_item_id(&reference, source_modid, target_modid)
}

fn parse_stack_expression(
    expression: &str,
    aliases: &BTreeMap<String, NativeMachineIngredient>,
    fields: &BTreeMap<String, BTreeSet<String>>,
    exact: &BTreeMap<String, String>,
    source_modid: &str,
    target_modid: &str,
) -> NativeMachineIngredient {
    use crate::source::java::{extract_balanced, split_top_level};
    let value = expression.trim();
    if value.contains("field_190927_a") || value == "ItemStack.EMPTY" {
        return NativeMachineIngredient { item: None, count: 0 };
    }
    if let Some(alias) = aliases.get(value) { return alias.clone(); }
    let constructor = value.find("new ItemStack").and_then(|at| {
        let open = value[at..].find('(').map(|offset| at + offset)?;
        let (args, _) = extract_balanced(value, open, '(', ')').ok()?;
        Some(args)
    });
    if let Some(args) = constructor {
        let args = split_top_level(&args, ',');
        let item = args.first().and_then(|arg| resolve_item_expression(arg, fields, exact, source_modid, target_modid));
        let count = args.get(1).and_then(|arg| arg.trim().parse::<u32>().ok()).unwrap_or(1).max(1);
        return NativeMachineIngredient { item, count };
    }
    NativeMachineIngredient {
        item: resolve_item_expression(value, fields, exact, source_modid, target_modid),
        count: 1,
    }
}

fn local_stack_aliases(
    source: &str,
    fields: &BTreeMap<String, BTreeSet<String>>,
    exact: &BTreeMap<String, String>,
    source_modid: &str,
    target_modid: &str,
) -> BTreeMap<String, NativeMachineIngredient> {
    use crate::source::java::{extract_balanced, split_top_level};
    let mut aliases = BTreeMap::new();
    let declaration = Regex::new(r"\bItemStack\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*new\s+ItemStack\s*\(").unwrap();
    for capture in declaration.captures_iter(source) {
        let Some(name) = capture.get(1).map(|m| m.as_str()) else { continue };
        let Some(open) = capture.get(0).map(|m| m.end().saturating_sub(1)) else { continue };
        let Ok((args_text, _)) = extract_balanced(source, open, '(', ')') else { continue };
        let args = split_top_level(&args_text, ',');
        let item = args.first().and_then(|arg| resolve_item_expression(arg, fields, exact, source_modid, target_modid));
        let count = args.get(1).and_then(|arg| arg.trim().parse::<u32>().ok()).unwrap_or(1).max(1);
        aliases.insert(name.to_owned(), NativeMachineIngredient { item, count });
    }
    aliases
}

fn matching_mode(source: &str, ingredient_count: usize) -> String {
    let method = Regex::new(r"(?s)\bgetResult\s*\([^)]*\)\s*\{").unwrap()
        .captures(source).and_then(|capture| capture.get(0))
        .and_then(|matched| {
            let open = matched.as_str().rfind('{')? + matched.start();
            crate::source::java::extract_balanced(source, open, '{', '}').ok().map(|pair| pair.0)
        }).unwrap_or_default();
    if method.contains("inputs.length == 9") && method.contains("inputs[8]") {
        return "sequence".to_owned();
    }
    if method.contains("foundIngots") || (method.contains("inputs[0]") && method.contains("inputs[1]") && method.contains("containsAll")) {
        return "hybrid".to_owned();
    }
    // Fossil Combiner first compares every recipe value against the input
    // at the same index (including empty slots), then uses containsAll only
    // as a final aggregate check. Preserve that positional layout.
    if method.contains("neededInputs.get(k)") && method.contains("inputs[k]") {
        return "ordered".to_owned();
    }
    if method.contains("foundInputs") && method.contains("neededInputs") && method.contains("containsAll") {
        return "unordered".to_owned();
    }
    if ingredient_count == 1 { "ordered".to_owned() } else { "ordered".to_owned() }
}

fn java_method_body(source: &str, method: &str) -> Option<String> {
    use crate::source::java::extract_balanced;
    let pattern = Regex::new(&format!(
        r"(?s)\b{}\s*\([^)]*\)\s*\{{",
        regex::escape(method)
    )).ok()?;
    let matched = pattern.find(source)?;
    let open = matched.end().saturating_sub(1);
    extract_balanced(source, open, '{', '}').ok().map(|(body, _)| body)
}

fn fuel_machine_settings(
    source: &str,
    fields: &BTreeMap<String, BTreeSet<String>>,
    exact: &BTreeMap<String, String>,
    source_modid: &str,
    target_modid: &str,
) -> Option<(String, u32, u32)> {
    let burn_body = java_method_body(source, "getItemBurnTime")?;
    let fuel_match = Regex::new(
        r"(?s)==\s*(ItemInit\.[A-Za-z_$][A-Za-z0-9_$]*)\s*\?\s*(\d+)\s*:\s*0"
    ).ok()?.captures(&burn_body)?;
    let fuel_expression = fuel_match.get(1)?.as_str();
    let fuel_ticks = fuel_match.get(2)?.as_str().parse::<u32>().ok()?;
    let fuel_item = resolve_item_expression(fuel_expression, fields, exact, source_modid, target_modid)?;
    let cook_body = java_method_body(source, "getCookTime")?;
    let cook_ticks = Regex::new(r"\breturn\s+(\d+)\s*;").ok()?
        .captures(&cook_body)?.get(1)?.as_str().parse::<u32>().ok()?;
    if fuel_ticks == 0 || cook_ticks == 0 { return None; }
    Some((fuel_item, fuel_ticks, cook_ticks))
}

fn parse_recipe_array(raw: &str) -> Option<Vec<String>> {
    use crate::source::java::extract_balanced;
    let open = raw.find('{')?;
    let (inside, _) = extract_balanced(raw, open, '{', '}').ok()?;
    Some(crate::source::java::split_top_level(&inside, ','))
}

fn parse_recipe_declarations(
    path: &Path,
    source: &str,
    fields: &BTreeMap<String, BTreeSet<String>>,
    exact: &BTreeMap<String, String>,
    source_modid: &str,
    target_modid: &str,
) -> Vec<NativeMachineRecipePlan> {
    use crate::source::java::{extract_balanced, split_top_level};
    let class_name = simple_class_name(source, path);
    if !class_name.ends_with("Recipes") { return Vec::new(); }
    let machine_base = class_name.trim_end_matches("Recipes");
    let machine_id = snake_id(machine_base);
    if machine_id.is_empty() { return Vec::new(); }
    let aliases = local_stack_aliases(source, fields, exact, source_modid, target_modid);
    let mut plans = Vec::new();
    let mut cursor = 0usize;
    let mut seen = BTreeSet::new();
    while let Some(relative) = source[cursor..].find("new Recipe") {
        let start = cursor + relative;
        let Some(open_rel) = source[start..].find('(') else { break };
        let open = start + open_rel;
        let Ok((raw_args, end)) = extract_balanced(source, open, '(', ')') else {
            cursor = open.saturating_add(1);
            continue;
        };
        cursor = end.max(open + 1);
        let args = split_top_level(&raw_args, ',');
        if args.len() < 2 { continue; }
        let Some(result_item) = resolve_item_expression(&args[0], fields, exact, source_modid, target_modid) else { continue };
        let Some(raw_inputs) = parse_recipe_array(&args[1]) else { continue };
        let ingredients: Vec<NativeMachineIngredient> = raw_inputs.iter()
            .map(|raw| parse_stack_expression(raw, &aliases, fields, exact, source_modid, target_modid))
            .collect();
        if ingredients.is_empty() || ingredients.iter().all(|ingredient| ingredient.item.is_none()) { continue; }
        let result_leaf = result_item.split(':').last().unwrap_or("result");
        let base_id = snake_id(&format!("{machine_id}_{result_leaf}"));
        let mut recipe_id = base_id.clone();
        let mut suffix = 2usize;
        while !seen.insert(recipe_id.clone()) {
            recipe_id = format!("{base_id}_{suffix}");
            suffix += 1;
        }
        let mode = matching_mode(source, ingredients.len());
        plans.push(NativeMachineRecipePlan {
            machine_id: machine_id.clone(),
            source_recipe_class: class_name.clone(),
            source_path: path.to_string_lossy().replace('\\', "/"),
            recipe_id,
            ingredients,
            result_item,
            result_count: 1,
            matching_mode: mode,
            catalyst_item: None,
            fuel_item: None,
            fuel_burn_ticks: 0,
            cook_ticks: 0,
            associated_blocks: Vec::new(),
            gui_slot_count: 0,
            runtime_supported: false,
            warnings: Vec::new(),
        });
    }
    plans
}

/// Discover legacy machine recipe declarations and link them through the
/// TileEntity that invokes each recipe class.
pub fn discover_native_machine_recipes(
    source_roots: &[PathBuf],
    source_modid: &str,
    target_modid: &str,
    block_entity_bindings: &[(String, Vec<String>)],
    guis: &[NativeGuiPlan],
) -> Result<Vec<NativeMachineRecipePlan>> {
    let files = collect_java_files(source_roots);
    let fields = source_field_registered_names(source_roots, source_modid);
    let exact = registration_expression_map(source_roots, source_modid);
    let mut sources = Vec::new();
    let mut recipes = Vec::new();
    for path in &files {
        let Ok(bytes) = fs::read(path) else { continue };
        let source = crate::source::java::strip_java_comments(&String::from_utf8_lossy(&bytes));
        let class_name = simple_class_name(&source, path);
        if class_name.starts_with("TileEntity") || class_name.starts_with("Container") {
            sources.push((class_name.clone(), path.to_path_buf(), source.clone()));
        }
        recipes.extend(parse_recipe_declarations(path, &source, &fields, &exact, source_modid, target_modid));
    }

    let mut output = Vec::new();
    for recipe in recipes {
        let mut matching_blocks = BTreeSet::new();
        let mut directly_linked_guis = BTreeSet::new();
        for (caller_class, _path, caller_source) in &sources {
            if caller_class == &recipe.source_recipe_class || !caller_source.contains(&recipe.source_recipe_class) {
                continue;
            }
            if caller_class.starts_with("TileEntity") {
                if let Some((_, blocks)) = block_entity_bindings.iter()
                    .find(|(source_class, _)| source_class.rsplit('.').next().unwrap_or(source_class) == caller_class) {
                    matching_blocks.extend(blocks.iter().cloned());
                }
            } else if caller_class.starts_with("Container") {
                for (index, gui) in guis.iter().enumerate() {
                    if gui.source_menu_class.rsplit('.').next().unwrap_or(&gui.source_menu_class) == caller_class {
                        directly_linked_guis.insert(index);
                    }
                }
            }
        }
        let linked_guis: Vec<&NativeGuiPlan> = guis.iter().enumerate()
            .filter(|(index, gui)| directly_linked_guis.contains(index)
                || (!gui.associated_blocks.is_empty()
                    && gui.associated_blocks.iter().any(|block| matching_blocks.contains(block))))
            .map(|(_, gui)| gui)
            .collect();

        if linked_guis.is_empty() {
            let mut orphan = recipe.clone();
            orphan.warnings.push(
                "Recipe declaration recovered, but no source TileEntity → registered block → GUI chain was found; it is exported for inspection and is not wired to a runtime machine.".to_owned()
            );
            output.push(orphan);
            continue;
        }
        for gui in linked_guis {
            let mut linked = recipe.clone();
            linked.machine_id = gui.key.clone();
            linked.associated_blocks = gui.associated_blocks.clone();
            linked.gui_slot_count = gui.slots.iter().map(|slot| slot.index.saturating_add(1)).max().unwrap_or(0);
            let input_slots = linked.gui_slot_count.saturating_sub(1);
            let container_source = sources.iter()
                .find(|(name, _, _)| name == gui.source_menu_class.rsplit('.').next().unwrap_or(&gui.source_menu_class))
                .map(|(_, _, source)| source.as_str()).unwrap_or("");
            let has_catalyst_slot = linked.matching_mode == "unordered"
                && linked.ingredients.len() + 1 == input_slots
                && gui.source_menu_class.rsplit('.').next().unwrap_or(&gui.source_menu_class).starts_with("Container")
                && container_source.contains("InventoryCraftResult")
                && container_source.contains("updateOutput");
            if has_catalyst_slot {
                let catalyst_field = Regex::new(r"\bItemInit\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)")
                    .unwrap().captures(container_source)
                    .and_then(|capture| capture.get(1))
                    .map(|capture| format!("ItemInit.{}", capture.as_str()));
                linked.catalyst_item = catalyst_field.and_then(|field| {
                    resolve_item_expression(&field, &fields, &exact, source_modid, target_modid)
                });
                if linked.catalyst_item.is_some() {
                    linked.matching_mode = "unordered_catalyst".to_owned();
                }
            }
            let has_extra_catalyst = linked.matching_mode == "unordered_catalyst";
            if linked.ingredients.len() == 1 && linked.gui_slot_count == 3 {
                let tile_source = block_entity_bindings.iter()
                    .find(|(_, blocks)| blocks.iter().any(|block| gui.associated_blocks.contains(block)))
                    .and_then(|(source_class, _)| {
                        let simple = source_class.rsplit('.').next().unwrap_or(source_class);
                        sources.iter().find(|(name, _, _)| name == simple)
                    })
                    .map(|(_, _, source)| source.as_str());
                if let Some(tile_source) = tile_source {
                    if let Some((fuel, burn_ticks, cook_ticks)) = fuel_machine_settings(
                        tile_source, &fields, &exact, source_modid, target_modid
                    ) {
                        linked.matching_mode = "fuel_smelting".to_owned();
                        linked.fuel_item = Some(fuel);
                        linked.fuel_burn_ticks = burn_ticks;
                        linked.cook_ticks = cook_ticks;
                    }
                }
            }
            let fuel_supported = linked.matching_mode == "fuel_smelting"
                && linked.fuel_item.is_some()
                && linked.fuel_burn_ticks > 0
                && linked.cook_ticks > 0
                && linked.gui_slot_count == 3;
            let sequence_supported = linked.matching_mode == "sequence"
                && linked.ingredients.len() == 9
                && input_slots == 3
                && has_selection_sequence_buttons(gui);
            linked.runtime_supported = fuel_supported || sequence_supported
                || (matches!(linked.matching_mode.as_str(), "ordered" | "unordered" | "hybrid" | "unordered_catalyst")
                    && (linked.ingredients.len() == input_slots || has_extra_catalyst) && input_slots > 0);
            if !linked.runtime_supported {
                linked.warnings.push(format!(
                    "Recipe has {} ingredient position(s) but the recovered GUI inventory exposes {} machine slot(s) before its output; source-specific processing (mixing, fuel, progress, or button actions) needs a dedicated adapter.",
                    linked.ingredients.len(), input_slots
                ));
            }
            output.push(linked);
        }
    }
    output.sort_by(|left, right| (&left.machine_id, &left.recipe_id).cmp(&(&right.machine_id, &right.recipe_id)));
    Ok(output)
}


fn compiled_simple_name(value: &str) -> &str {
    value.rsplit('/').next().unwrap_or(value).rsplit('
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
import net.minecraft.world.SimpleContainer;
import net.minecraft.world.item.ItemStack;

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

    public static boolean tick(String machine, SimpleContainer inventory, int[] machineState) {
        if (inventory.getContainerSize() < 2) return false;
        int outputIndex = inventory.getContainerSize() - 1;

        // Choose the recipe matching the current input before advancing shared
        // machine fuel/progress state. A machine may have many recipes and must
        // only burn/tick once per game tick.
        Entry fallbackFuelRecipe = null;
        Entry activeFuelRecipe = null;
        if (inventory.getContainerSize() == 3) {
            for (Entry candidate : RECIPES) {
                if (!candidate.machine().equals(machine) || !candidate.matching().equals("fuel_smelting")) continue;
                if (fallbackFuelRecipe == null) fallbackFuelRecipe = candidate;
                String expected = candidate.ingredients().length == 0 ? "" : candidate.ingredients()[0];
                ItemStack input = inventory.getItem(0);
                if (!expected.isEmpty() && !input.isEmpty() && key(input).equals(expected)) {
                    activeFuelRecipe = candidate;
                    break;
                }
            }
        }
        if (fallbackFuelRecipe != null) {
            return tickFuel(activeFuelRecipe == null ? fallbackFuelRecipe : activeFuelRecipe, inventory, machineState);
        }

        for (Entry recipe : RECIPES) {
            if (!recipe.machine().equals(machine) || recipe.matching().equals("fuel_smelting")) continue;
            int ingredientCount = recipe.ingredients().length;
            boolean slotCountMatches = !recipe.matching().equals("sequence") && (
                    recipe.matching().equals("unordered_catalyst")
                        ? ingredientCount + 1 == outputIndex
                        : ingredientCount == outputIndex
            );
            if (!slotCountMatches) continue;
            int[] consumeFrom = match(recipe, inventory, outputIndex);
            if (consumeFrom == null) continue;
            ResourceLocation resultId = ResourceLocation.tryParse(recipe.result());
            if (resultId == null) continue;
            var item = BuiltInRegistries.ITEM.get(resultId);
            ItemStack output = inventory.getItem(outputIndex);
            if (!output.isEmpty() && !ItemStack.isSameItem(output, new ItemStack(item))) continue;
            if (!output.isEmpty() && output.getCount() + recipe.resultCount() > output.getMaxStackSize()) continue;
            for (int slot = 0; slot < consumeFrom.length; slot++) {
                int amount = consumeFrom[slot];
                if (amount > 0) inventory.getItem(slot).shrink(amount);
            }
            if (output.isEmpty()) inventory.setItem(outputIndex, new ItemStack(item, recipe.resultCount()));
            else output.grow(recipe.resultCount());
            inventory.setChanged();
            return true;
        }
        return false;
    }

    private static boolean tickFuel(Entry recipe, SimpleContainer inventory, int[] state) {
        if (inventory.getContainerSize() != 3 || state == null || state.length < 4) return false;
        ItemStack input = inventory.getItem(0);
        ItemStack fuel = inventory.getItem(1);
        ItemStack output = inventory.getItem(2);
        boolean changed = false;
        if (state[0] > 0) {
            state[0]--;
            changed = true;
        }

        String expected = recipe.ingredients().length == 0 ? "" : recipe.ingredients()[0];
        boolean inputMatches = !input.isEmpty() && !expected.isEmpty() && key(input).equals(expected);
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
            input.shrink(1);
            if (output.isEmpty()) inventory.setItem(2, new ItemStack(resultItem, recipe.resultCount()));
            else output.grow(recipe.resultCount());
            inventory.setChanged();
        }
        return changed;
    }

    public static boolean tickSequence(String machine, SimpleContainer inventory, int[] sequence, int sequenceSize) {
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
            ItemStack output = inventory.getItem(outputIndex);
            if (!output.isEmpty()) continue;
            int[] consume = new int[3];
            for (int step = 0; step < 3; step++) consume[sequence[step]]++;
            boolean enough = true;
            for (int slot = 0; slot < 3; slot++) {
                if (inventory.getItem(slot).getCount() < consume[slot]) { enough = false; break; }
            }
            if (!enough) continue;
            ResourceLocation resultId = ResourceLocation.tryParse(recipe.result());
            if (resultId == null) continue;
            var resultItem = BuiltInRegistries.ITEM.get(resultId);
            for (int slot = 0; slot < 3; slot++) {
                if (consume[slot] > 0) inventory.getItem(slot).shrink(consume[slot]);
            }
            inventory.setItem(outputIndex, new ItemStack(resultItem, recipe.resultCount()));
            inventory.setChanged();
            return true;
        }
        return false;
    }

    private static int[] match(Entry recipe, SimpleContainer inventory, int inputCount) {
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

    private static boolean consumeOne(String item, int required, SimpleContainer inventory, int[] consumed, int slot) {
        ItemStack stack = inventory.getItem(slot);
        if (item == null || item.isEmpty()) return stack.isEmpty();
        if (stack.isEmpty() || !key(stack).equals(item) || stack.getCount() < required) return false;
        consumed[slot] += required;
        return true;
    }

    private static boolean matchUnordered(
            String[] expected, int[] required, SimpleContainer inventory, int[] consumed,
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
}
"#);
    body
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;


    #[test]
    fn recovers_compiled_machine_recipe_result_and_input_fields() {
        use crate::bytecode::{CodeAttribute, ConstantPoolEntry, MemberInfo};

        let class = ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 0,
            this_class: 2,
            super_class: 4,
            interfaces: Vec::new(),
            constant_pool: vec![
                None,
                Some(ConstantPoolEntry::Utf8("test/ModulatorRecipes".into())),
                Some(ConstantPoolEntry::Class { name_index: 1 }),
                Some(ConstantPoolEntry::Utf8("java/lang/Object".into())),
                Some(ConstantPoolEntry::Class { name_index: 3 }),
                Some(ConstantPoolEntry::Utf8("test/Recipe".into())),
                Some(ConstantPoolEntry::Class { name_index: 5 }),
                Some(ConstantPoolEntry::Utf8("test/ItemInit".into())),
                Some(ConstantPoolEntry::Class { name_index: 7 }),
                Some(ConstantPoolEntry::Utf8("result".into())),
                Some(ConstantPoolEntry::Utf8("Lnet/minecraft/item/Item;".into())),
                Some(ConstantPoolEntry::NameAndType { name_index: 9, descriptor_index: 10 }),
                Some(ConstantPoolEntry::Fieldref { class_index: 8, name_and_type_index: 11 }),
                Some(ConstantPoolEntry::Utf8("ingredient".into())),
                Some(ConstantPoolEntry::NameAndType { name_index: 13, descriptor_index: 10 }),
                Some(ConstantPoolEntry::Fieldref { class_index: 8, name_and_type_index: 14 }),
                Some(ConstantPoolEntry::Utf8("<init>".into())),
                Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/item/Item;[Lnet/minecraft/item/ItemStack;)V".into())),
                Some(ConstantPoolEntry::NameAndType { name_index: 16, descriptor_index: 17 }),
                Some(ConstantPoolEntry::Methodref { class_index: 6, name_and_type_index: 18 }),
            ],
            fields: Vec::new(),
            methods: vec![MemberInfo {
                access_flags: 0x0008,
                name: "init".into(),
                descriptor: "()V".into(),
                attributes: Vec::new(),
                code: Some(CodeAttribute {
                    max_stack: 3,
                    max_locals: 0,
                    code: vec![
                        0xbb, 0, 6,       // new Recipe
                        0x59,             // dup
                        0xb2, 0, 12,      // getstatic ItemInit.result
                        0xb2, 0, 15,      // getstatic ItemInit.ingredient
                        0xb7, 0, 19,      // invokespecial Recipe.<init>
                        0xb1,
                    ],
                    exception_table: Vec::new(),
                    attributes: Vec::new(),
                    line_numbers: Vec::new(),
                }),
            }],
            attributes: Vec::new(),
            bootstrap_methods: Vec::new(),
        };
        let mut index = CompiledRegistryIndex::default();
        index.field_registry.insert("test/ItemInit#result".into(), "module_output".into());
        index.field_registry.insert("test/ItemInit#ingredient".into(), "iron_ingot".into());

        let entries = compiled_recipe_entries(&class, &index, "lostinfinity", "converted");
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].0, "converted:module_output");
        assert_eq!(entries[0].1.len(), 1);
        assert_eq!(entries[0].1[0].item.as_deref(), Some("converted:iron_ingot"));
    }

    #[test]
    fn resolves_armor_set_outputs_and_inputs_in_modulator_recipe_declarations() {
        let temp = tempdir().unwrap();
        let root = temp.path();
        fs::create_dir_all(root).unwrap();
        fs::write(root.join("ArmorInit.java"), r#"
            class ArmorInit {
                static ArmorSet vampyreonSet, vampyreonPrimeSet;
                static {
                    vampyreonSet = new ArmorSet("Vampyreon", ItemVampyreonArmor.class);
                    vampyreonPrimeSet = new ArmorSet("Vampyreon_prime", ItemVampyreonPrimeArmor.class);
                }
            }
        "#).unwrap();
        fs::write(root.join("ItemInit.java"), r#"
            class ItemInit {
                static Item moduleRange = new ItemBasicDescription("module_range", Tabs.MODULES);
            }
        "#).unwrap();
        let recipe_source = r#"
            class ModulatorRecipes {
                static void init() {
                    new Recipe(ArmorInit.vampyreonPrimeSet.helmet, new ItemStack[]{
                        new ItemStack(ItemInit.moduleRange),
                        new ItemStack(ItemInit.moduleRange),
                        new ItemStack(ArmorInit.vampyreonSet.helmet),
                        ItemStack.field_190927_a, ItemStack.field_190927_a, ItemStack.field_190927_a
                    });
                }
                static ItemStack getResult(ItemStack[] inputs) {
                    if (inputs[0].equals(inputs[1]) && inputs[1].equals(inputs[0]) && inputs.length == 6
                        && inputs[0].equals(inputs[1]) && foundIngots.containsAll(ingots)) return null;
                    return null;
                }
            }
        "#;
        let path = root.join("ModulatorRecipes.java");
        fs::write(&path, recipe_source).unwrap();
        let fields = source_field_registered_names(&[root.to_path_buf()], "oldmod");
        let exact = registration_expression_map(&[root.to_path_buf()], "oldmod");
        let recipes = parse_recipe_declarations(
            &path, recipe_source, &fields, &exact, "oldmod", "newmod"
        );
        assert_eq!(recipes.len(), 1);
        assert_eq!(recipes[0].result_item, "newmod:vampyreon_prime_helmet");
        assert_eq!(recipes[0].ingredients[2].item.as_deref(), Some("newmod:vampyreon_helmet"));
    }

    #[test]
    fn extracts_machine_recipe_arrays_and_local_stack_aliases() {
        let temp = tempdir().unwrap();
        let path = temp.path().join("ModuleCreatorRecipes.java");
        fs::write(&path, r#"
            class ModuleCreatorRecipes {
                private static void init() {
                    ItemStack powerDisc = new ItemStack(ItemInit.powerControlDisc);
                    new Recipe(ItemInit.modulePower, new ItemStack[]{
                        powerDisc, new ItemStack(ItemInit.overchargedCell), new ItemStack(ItemInit.powerClamp)
                    });
                }
                public static ItemStack getResult(ItemStack... inputs) {
                    ArrayList<ItemStack> foundInputs = new ArrayList();
                    ArrayList<ItemStack> neededInputs = new ArrayList();
                    if (foundInputs.containsAll(neededInputs)) return new ItemStack(ItemInit.modulePower);
                    return null;
                }
            }
        "#).unwrap();
        let fields = BTreeMap::from([
            ("powerControlDisc".to_owned(), BTreeSet::from(["power_control_disc".to_owned()])),
            ("overchargedCell".to_owned(), BTreeSet::from(["overcharged_cell".to_owned()])),
            ("powerClamp".to_owned(), BTreeSet::from(["power_clamp".to_owned()])),
            ("modulePower".to_owned(), BTreeSet::from(["module_power".to_owned()])),
        ]);
        let recipes = parse_recipe_declarations(&path, &fs::read_to_string(&path).unwrap(), &fields, &BTreeMap::new(), "oldmod", "newmod");
        assert_eq!(recipes.len(), 1);
        assert_eq!(recipes[0].matching_mode, "unordered");
        assert_eq!(recipes[0].ingredients[0].item.as_deref(), Some("newmod:power_control_disc"));
        assert_eq!(recipes[0].result_item, "newmod:module_power");
    }

    #[test]
    fn links_recipe_classes_called_by_custom_container_menus() {
        let temp = tempdir().unwrap();
        let root = temp.path();
        fs::create_dir_all(root).unwrap();
        fs::write(root.join("Items.java"), r#"
            class Items {
                static Item powerControlDisc, overchargedCell, powerClamp, modulePower;
                void register() {
                    registerItem(Items.powerControlDisc, "power_control_disc");
                    registerItem(Items.overchargedCell, "overcharged_cell");
                    registerItem(Items.powerClamp, "power_clamp");
                    registerItem(Items.modulePower, "module_power");
                }
            }
        "#).unwrap();
        fs::write(root.join("ItemInit.java"), r#"
            class ItemInit {
                static Item moduleContainer;
                void register() { registerItem(ItemInit.moduleContainer, "module_container"); }
            }
        "#).unwrap();
        fs::write(root.join("ModuleCreatorRecipes.java"), r#"
            class ModuleCreatorRecipes {
                static void init() {
                    new Recipe(Items.modulePower, new ItemStack[]{
                        new ItemStack(Items.powerControlDisc),
                        new ItemStack(Items.overchargedCell),
                        new ItemStack(Items.powerClamp)
                    });
                }
                static ItemStack getResult(ItemStack a, ItemStack b, ItemStack c) {
                    ArrayList<ItemStack> foundInputs = new ArrayList<>();
                    ArrayList<ItemStack> neededInputs = new ArrayList<>();
                    if (foundInputs.containsAll(neededInputs)) return new ItemStack(Items.modulePower);
                    return null;
                }
            }
        "#).unwrap();
        fs::write(root.join("ContainerModuleCreator.java"), r#"
            class ContainerModuleCreator {
                Inventory outputSlot = new InventoryCraftResult();
                Slot catalyst = new Slot(inputSlots, 3, 43, 54) {
                    public boolean mayPlace(ItemStack stack) { return stack.getItem().equals(ItemInit.moduleContainer); }
                };
                void updateOutput() {
                    ModuleCreatorRecipes.getResult(a, b, c);
                }
            }
        "#).unwrap();
        let gui = NativeGuiPlan {
            key: "module_creator".into(), source_gui_id: "module_creator".into(),
            source_handler_class: "GuiHandler".into(), source_screen_class: "GuiModuleCreator".into(),
            source_menu_class: "ContainerModuleCreator".into(), source_path: "GuiModuleCreator.java".into(),
            texture_path: None, image_width: 176, image_height: 166,
            slots: (0..5).map(|index| crate::native_gui::NativeGuiSlot {
                index, x: (index as i32) * 18, y: 20,
            }).collect(),
            associated_blocks: vec!["module_creator".into()], buttons: Vec::new(), warnings: Vec::new(),
        };
        let plans = discover_native_machine_recipes(
            &[root.to_path_buf()], "oldmod", "newmod", &[], &[gui]
        ).unwrap();
        assert_eq!(plans.len(), 1);
        assert_eq!(plans[0].matching_mode, "unordered_catalyst");
        assert!(plans[0].runtime_supported);
        assert_eq!(plans[0].catalyst_item.as_deref(), Some("newmod:module_container"));
        assert_eq!(plans[0].associated_blocks, vec!["module_creator"]);
    }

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
        assert!(java.contains("ingredientCount + 1 == outputIndex"));
        assert!(java.contains("consumed[inputCount - 1] = 1"));
        assert!(java.contains("!key(catalyst).equals(recipe.catalyst())"));
        assert!(java.contains("private static boolean tickFuel"));
        assert!(java.contains("state[2] >= recipe.cookTicks()"));
        assert!(java.contains("String fuel, int fuelTicks, int cookTicks"));
        assert!(java.contains("public static boolean tickSequence"));
        assert!(java.contains("consume[sequence[step]]++"));
    }

    #[test]
    fn links_fuel_driven_infuser_recipe_to_its_menu_and_tick_settings() {
        let temp = tempdir().unwrap();
        let root = temp.path();
        fs::create_dir_all(root).unwrap();
        fs::write(root.join("ItemInit.java"), r#"
            class ItemInit {
                static Item nicronium, infusedNicronium, powerfulPolarcronite;
                void register() {
                    registerItem(ItemInit.nicronium, "nicronium");
                    registerItem(ItemInit.infusedNicronium, "infused_nicronium");
                    registerItem(ItemInit.powerfulPolarcronite, "powerful_polarcronite");
                }
            }
        "#).unwrap();
        fs::write(root.join("NicroniumInfuserRecipes.java"), r#"
            class NicroniumInfuserRecipes {
                static void init() {
                    new Recipe(ItemInit.infusedNicronium, new ItemStack[]{new ItemStack(ItemInit.nicronium)});
                }
                public static ItemStack getResult(ItemStack input) {
                    return new ItemStack(ItemInit.infusedNicronium);
                }
            }
        "#).unwrap();
        fs::write(root.join("TileEntityNicroniumInfuser.java"), r#"
            class TileEntityNicroniumInfuser {
                void update() { NicroniumInfuserRecipes.getResult(inventory.get(0)); }
                private int getCookTime(ItemStack stack) { return 1500; }
                private static int getItemBurnTime(ItemStack fuel) {
                    return fuel.getItem() == ItemInit.powerfulPolarcronite ? 1000 : 0;
                }
            }
        "#).unwrap();
        fs::write(root.join("ContainerNicroniumInfuser.java"), r#"
            class ContainerNicroniumInfuser {
                void update() { NicroniumInfuserRecipes.getResult(tile.getStackInSlot(0)); }
            }
        "#).unwrap();
        let gui = NativeGuiPlan {
            key: "nicronium_infuser_nicronium_infuser".into(),
            source_gui_id: "nicronium_infuser".into(),
            source_handler_class: "GuiHandler".into(),
            source_screen_class: "GuiNicroniumInfuser".into(),
            source_menu_class: "ContainerNicroniumInfuser".into(),
            source_path: "GuiNicroniumInfuser.java".into(),
            texture_path: None,
            image_width: 176,
            image_height: 166,
            slots: vec![
                crate::native_gui::NativeGuiSlot { index: 0, x: 17, y: 21 },
                crate::native_gui::NativeGuiSlot { index: 1, x: 17, y: 57 },
                crate::native_gui::NativeGuiSlot { index: 2, x: 98, y: 39 },
            ],
            buttons: Vec::new(),
            associated_blocks: vec!["nicronium_infuser".into()],
            warnings: Vec::new(),
        };
        let plans = discover_native_machine_recipes(
            &[root.to_path_buf()],
            "oldmod",
            "newmod",
            &[("TileEntityNicroniumInfuser".into(), vec!["nicronium_infuser".into()])],
            &[gui],
        ).unwrap();
        assert_eq!(plans.len(), 1);
        assert!(plans[0].runtime_supported);
        assert_eq!(plans[0].matching_mode, "fuel_smelting");
        assert_eq!(plans[0].fuel_item.as_deref(), Some("newmod:powerful_polarcronite"));
        assert_eq!(plans[0].fuel_burn_ticks, 1000);
        assert_eq!(plans[0].cook_ticks, 1500);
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
        assert!(java.contains("key(input).equals(expected)"));
        assert!(java.contains("return tickFuel(activeFuelRecipe == null ? fallbackFuelRecipe : activeFuelRecipe"));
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
        assert!(java.contains("state[2] >= recipe.cookTicks()"));
    }

    #[test]
    fn fossil_combiner_preserves_positional_empty_recipe_slots() {
        let source = r#"
            class FossilCombinerRecipes {
                public static ItemStack getResult(ItemStack... inputs) {
                    ArrayList<ItemStack> foundInputs = new ArrayList();
                    ArrayList<ItemStack> neededInputs = new ArrayList();
                    if (recipe.values.length == 15) {
                        for (int k = 0; k < 15; ++k) {
                            ItemStack stack = (ItemStack)neededInputs.get(k);
                            if (stack.func_77969_a(inputs[k]) || inputs[k].func_190926_b() && stack.func_190926_b()) {
                                foundInputs.add(stack);
                            }
                        }
                        if (foundInputs.containsAll(neededInputs)) return new ItemStack(recipe.result);
                    }
                    return null;
                }
            }
        "#;
        assert_eq!(matching_mode(source, 15), "ordered");
    }

    #[test]
    fn extracts_fuel_and_cook_durations_from_legacy_tile_entities() {
        let source = r#"
            class TileEntityNicroniumInfuser {
                private int getCookTime(ItemStack stack) { return 1500; }
                private static int getItemBurnTime(ItemStack fuel) {
                    return fuel.getItem() == ItemInit.powerfulPolarcronite ? 1000 : 0;
                }
            }
        "#;
        let fields = BTreeMap::from([
            ("powerfulPolarcronite".to_owned(), BTreeSet::from(["powerful_polarcronite".to_owned()])),
        ]);
        let result = fuel_machine_settings(
            source, &fields, &BTreeMap::new(), "lostinfinity", "lostinfinity"
        ).unwrap();
        assert_eq!(result, ("lostinfinity:powerful_polarcronite".into(), 1000, 1500));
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
}
).next().unwrap_or(value)
}

/// Resolve a GETSTATIC field in compiled legacy recipe code. The outer Option
/// distinguishes an unrelated field from a recognized empty ItemStack slot.
fn compiled_recipe_item_field(
    index: &CompiledRegistryIndex,
    owner: &str,
    field: &str,
    source_modid: &str,
    target_modid: &str,
) -> Option<Option<String>> {
    if field == "field_190927_a" || field == "EMPTY" {
        return Some(None);
    }
    let key = format!("{owner}#{field}");
    if let Some(registry) = index.field_registry.get(&key) {
        return Some(Some(format!("{target_modid}:{registry}")));
    }

    let owner_simple = compiled_simple_name(owner);
    if matches!(owner_simple, "Items" | "Blocks") {
        if owner_simple == "Items" && field.eq_ignore_ascii_case("AIR") {
            return Some(None);
        }
        if let Some(vanilla) = crate::legacy_recipes::vanilla_item_for_field(field) {
            return Some(Some(vanilla));
        }
        return native_item_id(&format!("{owner_simple}.{field}"), source_modid, target_modid)
            .map(Some);
    }
    None
}

/// Recover static Recipe(output, ItemStack[]) declarations from bytecode.
/// Only item fields passed directly into a Recipe constructor are emitted.
fn compiled_recipe_entries(
    class: &ClassFile,
    index: &CompiledRegistryIndex,
    source_modid: &str,
    target_modid: &str,
) -> Vec<(String, Vec<NativeMachineIngredient>)> {
    let mut output = Vec::new();
    for method in &class.methods {
        let Some(code) = &method.code else { continue };
        let Ok(instructions) = decode_instructions(&code.code) else { continue };
        for (start, instruction) in instructions.iter().enumerate() {
            if instruction.opcode != 0xbb { continue; }
            let Some(cp_index) = instruction.operands.get(0..2)
                .map(|bytes| u16::from_be_bytes([bytes[0], bytes[1]])) else { continue };
            let Some(allocated) = class.class_name(cp_index) else { continue };
            if compiled_simple_name(allocated) != "Recipe" { continue; }

            let mut fields = Vec::<Option<String>>::new();
            let mut constructor_found = false;
            for candidate in instructions.iter().skip(start + 1) {
                if candidate.opcode == 0xb7 {
                    let Some(cp_index) = candidate.operands.get(0..2)
                        .map(|bytes| u16::from_be_bytes([bytes[0], bytes[1]])) else { continue };
                    if let Some((owner, name, _)) = class.member_reference(cp_index) {
                        if name == "<init>" && owner == allocated {
                            constructor_found = true;
                            break;
                        }
                    }
                }
                if candidate.opcode != 0xb2 { continue; }
                let Some(cp_index) = candidate.operands.get(0..2)
                    .map(|bytes| u16::from_be_bytes([bytes[0], bytes[1]])) else { continue };
                let Some((owner, field, descriptor)) = class.member_reference(cp_index) else { continue };
                let is_item_stack_empty = compiled_simple_name(&owner) == "ItemStack"
                    && (field == "field_190927_a" || field == "EMPTY");
                let is_item_field = descriptor.contains("/item/Item;")
                    || descriptor.contains("/block/Block;")
                    || index.field_registry.contains_key(&format!("{owner}#{field}"));
                if !is_item_stack_empty && !is_item_field { continue; }
                if let Some(item) = compiled_recipe_item_field(index, &owner, &field, source_modid, target_modid) {
                    fields.push(item);
                }
            }
            if !constructor_found { continue; }
            let Some(result_position) = fields.iter().position(Option::is_some) else { continue };
            let result_item = fields.remove(result_position).unwrap();
            let ingredients: Vec<NativeMachineIngredient> = fields.into_iter()
                .map(|item| NativeMachineIngredient { item, count: 1 })
                .collect();
            if ingredients.is_empty() || ingredients.iter().all(|ingredient| ingredient.item.is_none()) {
                continue;
            }
            output.push((result_item, ingredients));
        }
    }
    output
}

fn compiled_recipe_matching_mode(class: &ClassFile) -> String {
    for method in class.methods.iter().filter(|method| {
        method.name.eq_ignore_ascii_case("getResult")
            || method.name.to_ascii_lowercase().contains("recipe")
    }) {
        let Some(code) = &method.code else { continue };
        let Ok(instructions) = decode_instructions(&code.code) else { continue };
        for instruction in instructions.iter().filter(|instruction| (0xb6..=0xb9).contains(&instruction.opcode)) {
            let Some(cp_index) = instruction.operands.get(0..2)
                .map(|bytes| u16::from_be_bytes([bytes[0], bytes[1]])) else { continue };
            if let Some((_, name, _)) = class.member_reference(cp_index) {
                if name == "containsAll" { return "unordered".to_owned(); }
            }
        }
    }
    "ordered".to_owned()
}

fn compiled_class_references_owner(class: &ClassFile, target_owner: &str) -> bool {
    for method in &class.methods {
        let Some(code) = &method.code else { continue };
        let Ok(instructions) = decode_instructions(&code.code) else { continue };
        for instruction in instructions.iter().filter(|instruction| (0xb2..=0xb9).contains(&instruction.opcode)) {
            let Some(cp_index) = instruction.operands.get(0..2)
                .map(|bytes| u16::from_be_bytes([bytes[0], bytes[1]])) else { continue };
            if class.member_reference(cp_index).is_some_and(|(owner, _, _)| owner == target_owner) {
                return true;
            }
        }
    }
    false
}

/// Bytecode counterpart to source discovery. This fills the compiled-only gap
/// for JAR inputs, where recipe source files do not exist but their constructor
/// calls and container references remain in class files.
pub fn discover_compiled_native_machine_recipes(
    index: &CompiledRegistryIndex,
    source_modid: &str,
    target_modid: &str,
    block_entity_bindings: &[(String, Vec<String>)],
    guis: &[NativeGuiPlan],
) -> Vec<NativeMachineRecipePlan> {
    let mut classes: Vec<&ClassFile> = index.parsed_classes.values().map(|class| class.as_ref()).collect();
    classes.sort_by_key(|class| class.this_name().unwrap_or("").to_owned());
    let mut output = Vec::new();

    for class in classes {
        let Some(internal_name) = class.this_name() else { continue };
        let class_name = compiled_simple_name(internal_name);
        let Some(machine_base) = class_name.strip_suffix("Recipes") else { continue };
        let machine_id = snake_id(machine_base);
        if machine_id.is_empty() { continue; }

        let entries = compiled_recipe_entries(class, index, source_modid, target_modid);
        if entries.is_empty() { continue; }
        let mode = compiled_recipe_matching_mode(class);

        let mut caller_names = BTreeSet::new();
        let mut caller_blocks = BTreeSet::new();
        for caller in index.parsed_classes.values() {
            let Some(caller_internal) = caller.this_name() else { continue };
            if caller_internal == internal_name || !compiled_class_references_owner(caller, internal_name) {
                continue;
            }
            let caller_simple = compiled_simple_name(caller_internal).to_owned();
            caller_names.insert(caller_simple.clone());
            if let Some((_, blocks)) = block_entity_bindings.iter().find(|(source_class, _)| {
                compiled_simple_name(source_class) == caller_simple
            }) {
                caller_blocks.extend(blocks.iter().cloned());
            }
        }

        let mut linked_guis: Vec<&NativeGuiPlan> = guis.iter().filter(|gui| {
            let menu = gui.source_menu_class.rsplit('.').next().unwrap_or(&gui.source_menu_class);
            caller_names.contains(menu)
                || (!gui.associated_blocks.is_empty()
                    && gui.associated_blocks.iter().any(|block| caller_blocks.contains(block)))
        }).collect();

        // Some legacy containers inherit recipe lookup from a shared helper.
        // Keep a conservative name-based fallback for direct ContainerFoo/FooRecipes pairs.
        if linked_guis.is_empty() {
            let token: String = machine_base.chars()
                .filter(|character| character.is_ascii_alphanumeric())
                .flat_map(char::to_lowercase)
                .collect();
            linked_guis = guis.iter().filter(|gui| {
                let menu: String = gui.source_menu_class.chars()
                    .filter(|character| character.is_ascii_alphanumeric())
                    .flat_map(char::to_lowercase)
                    .collect();
                let block_match = gui.associated_blocks.iter().any(|block| {
                    let compact: String = block.chars()
                        .filter(|character| character.is_ascii_alphanumeric())
                        .flat_map(char::to_lowercase)
                        .collect();
                    compact.contains(&token)
                });
                !token.is_empty() && (menu.contains(&token) || block_match)
            }).collect();
        }

        let source_path = index.classes.get(class_name)
            .map(|info| info.path.to_string_lossy().replace('\\', "/"))
            .unwrap_or_default();

        let mut ids = BTreeSet::new();
        for (result_item, ingredients) in entries {
            let result_leaf = result_item.split(':').last().unwrap_or("result");
            let base_id = snake_id(&format!("{machine_id}_{result_leaf}"));
            let mut recipe_id = base_id.clone();
            let mut suffix = 2usize;
            while !ids.insert(recipe_id.clone()) {
                recipe_id = format!("{base_id}_{suffix}");
                suffix += 1;
            }

            if linked_guis.is_empty() {
                output.push(NativeMachineRecipePlan {
                    machine_id: machine_id.clone(),
                    source_recipe_class: class_name.to_owned(),
                    source_path: source_path.clone(),
                    recipe_id,
                    ingredients,
                    result_item,
                    result_count: 1,
                    matching_mode: mode.clone(),
                    catalyst_item: None,
                    fuel_item: None,
                    fuel_burn_ticks: 0,
                    cook_ticks: 0,
                    associated_blocks: Vec::new(),
                    gui_slot_count: 0,
                    runtime_supported: false,
                    warnings: vec![
                        "Compiled recipe declaration recovered, but no calling container or owning machine GUI was identified; it is exported for inspection only.".to_owned()
                    ],
                });
                continue;
            }

            for gui in &linked_guis {
                let gui_slot_count = gui.slots.iter()
                    .map(|slot| slot.index.saturating_add(1))
                    .max()
                    .unwrap_or(0);
                let input_slots = gui_slot_count.saturating_sub(1);
                let runtime_supported = input_slots > 0
                    && ingredients.len() == input_slots
                    && matches!(mode.as_str(), "ordered" | "unordered");
                let mut warnings = vec![
                    "Recipe recovered from compiled bytecode; source-specific item counts, catalyst rules, processing state and effects still require runtime comparison.".to_owned()
                ];
                if !runtime_supported {
                    warnings.push(format!(
                        "The compiled recipe has {} ingredient position(s), but the recovered GUI exposes {} input slot(s); a source-specific processing adapter is required.",
                        ingredients.len(), input_slots
                    ));
                }
                output.push(NativeMachineRecipePlan {
                    machine_id: gui.key.clone(),
                    source_recipe_class: class_name.to_owned(),
                    source_path: source_path.clone(),
                    recipe_id: recipe_id.clone(),
                    ingredients: ingredients.clone(),
                    result_item: result_item.clone(),
                    result_count: 1,
                    matching_mode: mode.clone(),
                    catalyst_item: None,
                    fuel_item: None,
                    fuel_burn_ticks: 0,
                    cook_ticks: 0,
                    associated_blocks: gui.associated_blocks.clone(),
                    gui_slot_count,
                    runtime_supported,
                    warnings,
                });
            }
        }
    }
    output.sort_by(|left, right| (&left.machine_id, &left.recipe_id).cmp(&(&right.machine_id, &right.recipe_id)));
    output
}

/// Write inspectable datapack definitions outside vanilla crafting recipes.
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
import net.minecraft.world.SimpleContainer;
import net.minecraft.world.item.ItemStack;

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

    public static boolean tick(String machine, SimpleContainer inventory, int[] machineState) {
        if (inventory.getContainerSize() < 2) return false;
        int outputIndex = inventory.getContainerSize() - 1;

        // Choose the recipe matching the current input before advancing shared
        // machine fuel/progress state. A machine may have many recipes and must
        // only burn/tick once per game tick.
        Entry fallbackFuelRecipe = null;
        Entry activeFuelRecipe = null;
        if (inventory.getContainerSize() == 3) {
            for (Entry candidate : RECIPES) {
                if (!candidate.machine().equals(machine) || !candidate.matching().equals("fuel_smelting")) continue;
                if (fallbackFuelRecipe == null) fallbackFuelRecipe = candidate;
                String expected = candidate.ingredients().length == 0 ? "" : candidate.ingredients()[0];
                ItemStack input = inventory.getItem(0);
                if (!expected.isEmpty() && !input.isEmpty() && key(input).equals(expected)) {
                    activeFuelRecipe = candidate;
                    break;
                }
            }
        }
        if (fallbackFuelRecipe != null) {
            return tickFuel(activeFuelRecipe == null ? fallbackFuelRecipe : activeFuelRecipe, inventory, machineState);
        }

        for (Entry recipe : RECIPES) {
            if (!recipe.machine().equals(machine) || recipe.matching().equals("fuel_smelting")) continue;
            int ingredientCount = recipe.ingredients().length;
            boolean slotCountMatches = !recipe.matching().equals("sequence") && (
                    recipe.matching().equals("unordered_catalyst")
                        ? ingredientCount + 1 == outputIndex
                        : ingredientCount == outputIndex
            );
            if (!slotCountMatches) continue;
            int[] consumeFrom = match(recipe, inventory, outputIndex);
            if (consumeFrom == null) continue;
            ResourceLocation resultId = ResourceLocation.tryParse(recipe.result());
            if (resultId == null) continue;
            var item = BuiltInRegistries.ITEM.get(resultId);
            ItemStack output = inventory.getItem(outputIndex);
            if (!output.isEmpty() && !ItemStack.isSameItem(output, new ItemStack(item))) continue;
            if (!output.isEmpty() && output.getCount() + recipe.resultCount() > output.getMaxStackSize()) continue;
            for (int slot = 0; slot < consumeFrom.length; slot++) {
                int amount = consumeFrom[slot];
                if (amount > 0) inventory.getItem(slot).shrink(amount);
            }
            if (output.isEmpty()) inventory.setItem(outputIndex, new ItemStack(item, recipe.resultCount()));
            else output.grow(recipe.resultCount());
            inventory.setChanged();
            return true;
        }
        return false;
    }

    private static boolean tickFuel(Entry recipe, SimpleContainer inventory, int[] state) {
        if (inventory.getContainerSize() != 3 || state == null || state.length < 4) return false;
        ItemStack input = inventory.getItem(0);
        ItemStack fuel = inventory.getItem(1);
        ItemStack output = inventory.getItem(2);
        boolean changed = false;
        if (state[0] > 0) {
            state[0]--;
            changed = true;
        }

        String expected = recipe.ingredients().length == 0 ? "" : recipe.ingredients()[0];
        boolean inputMatches = !input.isEmpty() && !expected.isEmpty() && key(input).equals(expected);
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
            input.shrink(1);
            if (output.isEmpty()) inventory.setItem(2, new ItemStack(resultItem, recipe.resultCount()));
            else output.grow(recipe.resultCount());
            inventory.setChanged();
        }
        return changed;
    }

    public static boolean tickSequence(String machine, SimpleContainer inventory, int[] sequence, int sequenceSize) {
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
            ItemStack output = inventory.getItem(outputIndex);
            if (!output.isEmpty()) continue;
            int[] consume = new int[3];
            for (int step = 0; step < 3; step++) consume[sequence[step]]++;
            boolean enough = true;
            for (int slot = 0; slot < 3; slot++) {
                if (inventory.getItem(slot).getCount() < consume[slot]) { enough = false; break; }
            }
            if (!enough) continue;
            ResourceLocation resultId = ResourceLocation.tryParse(recipe.result());
            if (resultId == null) continue;
            var resultItem = BuiltInRegistries.ITEM.get(resultId);
            for (int slot = 0; slot < 3; slot++) {
                if (consume[slot] > 0) inventory.getItem(slot).shrink(consume[slot]);
            }
            inventory.setItem(outputIndex, new ItemStack(resultItem, recipe.resultCount()));
            inventory.setChanged();
            return true;
        }
        return false;
    }

    private static int[] match(Entry recipe, SimpleContainer inventory, int inputCount) {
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

    private static boolean consumeOne(String item, int required, SimpleContainer inventory, int[] consumed, int slot) {
        ItemStack stack = inventory.getItem(slot);
        if (item == null || item.isEmpty()) return stack.isEmpty();
        if (stack.isEmpty() || !key(stack).equals(item) || stack.getCount() < required) return false;
        consumed[slot] += required;
        return true;
    }

    private static boolean matchUnordered(
            String[] expected, int[] required, SimpleContainer inventory, int[] consumed,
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
}
"#);
    body
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn resolves_armor_set_outputs_and_inputs_in_modulator_recipe_declarations() {
        let temp = tempdir().unwrap();
        let root = temp.path();
        fs::create_dir_all(root).unwrap();
        fs::write(root.join("ArmorInit.java"), r#"
            class ArmorInit {
                static ArmorSet vampyreonSet, vampyreonPrimeSet;
                static {
                    vampyreonSet = new ArmorSet("Vampyreon", ItemVampyreonArmor.class);
                    vampyreonPrimeSet = new ArmorSet("Vampyreon_prime", ItemVampyreonPrimeArmor.class);
                }
            }
        "#).unwrap();
        fs::write(root.join("ItemInit.java"), r#"
            class ItemInit {
                static Item moduleRange = new ItemBasicDescription("module_range", Tabs.MODULES);
            }
        "#).unwrap();
        let recipe_source = r#"
            class ModulatorRecipes {
                static void init() {
                    new Recipe(ArmorInit.vampyreonPrimeSet.helmet, new ItemStack[]{
                        new ItemStack(ItemInit.moduleRange),
                        new ItemStack(ItemInit.moduleRange),
                        new ItemStack(ArmorInit.vampyreonSet.helmet),
                        ItemStack.field_190927_a, ItemStack.field_190927_a, ItemStack.field_190927_a
                    });
                }
                static ItemStack getResult(ItemStack[] inputs) {
                    if (inputs[0].equals(inputs[1]) && inputs[1].equals(inputs[0]) && inputs.length == 6
                        && inputs[0].equals(inputs[1]) && foundIngots.containsAll(ingots)) return null;
                    return null;
                }
            }
        "#;
        let path = root.join("ModulatorRecipes.java");
        fs::write(&path, recipe_source).unwrap();
        let fields = source_field_registered_names(&[root.to_path_buf()], "oldmod");
        let exact = registration_expression_map(&[root.to_path_buf()], "oldmod");
        let recipes = parse_recipe_declarations(
            &path, recipe_source, &fields, &exact, "oldmod", "newmod"
        );
        assert_eq!(recipes.len(), 1);
        assert_eq!(recipes[0].result_item, "newmod:vampyreon_prime_helmet");
        assert_eq!(recipes[0].ingredients[2].item.as_deref(), Some("newmod:vampyreon_helmet"));
    }

    #[test]
    fn extracts_machine_recipe_arrays_and_local_stack_aliases() {
        let temp = tempdir().unwrap();
        let path = temp.path().join("ModuleCreatorRecipes.java");
        fs::write(&path, r#"
            class ModuleCreatorRecipes {
                private static void init() {
                    ItemStack powerDisc = new ItemStack(ItemInit.powerControlDisc);
                    new Recipe(ItemInit.modulePower, new ItemStack[]{
                        powerDisc, new ItemStack(ItemInit.overchargedCell), new ItemStack(ItemInit.powerClamp)
                    });
                }
                public static ItemStack getResult(ItemStack... inputs) {
                    ArrayList<ItemStack> foundInputs = new ArrayList();
                    ArrayList<ItemStack> neededInputs = new ArrayList();
                    if (foundInputs.containsAll(neededInputs)) return new ItemStack(ItemInit.modulePower);
                    return null;
                }
            }
        "#).unwrap();
        let fields = BTreeMap::from([
            ("powerControlDisc".to_owned(), BTreeSet::from(["power_control_disc".to_owned()])),
            ("overchargedCell".to_owned(), BTreeSet::from(["overcharged_cell".to_owned()])),
            ("powerClamp".to_owned(), BTreeSet::from(["power_clamp".to_owned()])),
            ("modulePower".to_owned(), BTreeSet::from(["module_power".to_owned()])),
        ]);
        let recipes = parse_recipe_declarations(&path, &fs::read_to_string(&path).unwrap(), &fields, &BTreeMap::new(), "oldmod", "newmod");
        assert_eq!(recipes.len(), 1);
        assert_eq!(recipes[0].matching_mode, "unordered");
        assert_eq!(recipes[0].ingredients[0].item.as_deref(), Some("newmod:power_control_disc"));
        assert_eq!(recipes[0].result_item, "newmod:module_power");
    }

    #[test]
    fn links_recipe_classes_called_by_custom_container_menus() {
        let temp = tempdir().unwrap();
        let root = temp.path();
        fs::create_dir_all(root).unwrap();
        fs::write(root.join("Items.java"), r#"
            class Items {
                static Item powerControlDisc, overchargedCell, powerClamp, modulePower;
                void register() {
                    registerItem(Items.powerControlDisc, "power_control_disc");
                    registerItem(Items.overchargedCell, "overcharged_cell");
                    registerItem(Items.powerClamp, "power_clamp");
                    registerItem(Items.modulePower, "module_power");
                }
            }
        "#).unwrap();
        fs::write(root.join("ItemInit.java"), r#"
            class ItemInit {
                static Item moduleContainer;
                void register() { registerItem(ItemInit.moduleContainer, "module_container"); }
            }
        "#).unwrap();
        fs::write(root.join("ModuleCreatorRecipes.java"), r#"
            class ModuleCreatorRecipes {
                static void init() {
                    new Recipe(Items.modulePower, new ItemStack[]{
                        new ItemStack(Items.powerControlDisc),
                        new ItemStack(Items.overchargedCell),
                        new ItemStack(Items.powerClamp)
                    });
                }
                static ItemStack getResult(ItemStack a, ItemStack b, ItemStack c) {
                    ArrayList<ItemStack> foundInputs = new ArrayList<>();
                    ArrayList<ItemStack> neededInputs = new ArrayList<>();
                    if (foundInputs.containsAll(neededInputs)) return new ItemStack(Items.modulePower);
                    return null;
                }
            }
        "#).unwrap();
        fs::write(root.join("ContainerModuleCreator.java"), r#"
            class ContainerModuleCreator {
                Inventory outputSlot = new InventoryCraftResult();
                Slot catalyst = new Slot(inputSlots, 3, 43, 54) {
                    public boolean mayPlace(ItemStack stack) { return stack.getItem().equals(ItemInit.moduleContainer); }
                };
                void updateOutput() {
                    ModuleCreatorRecipes.getResult(a, b, c);
                }
            }
        "#).unwrap();
        let gui = NativeGuiPlan {
            key: "module_creator".into(), source_gui_id: "module_creator".into(),
            source_handler_class: "GuiHandler".into(), source_screen_class: "GuiModuleCreator".into(),
            source_menu_class: "ContainerModuleCreator".into(), source_path: "GuiModuleCreator.java".into(),
            texture_path: None, image_width: 176, image_height: 166,
            slots: (0..5).map(|index| crate::native_gui::NativeGuiSlot {
                index, x: (index as i32) * 18, y: 20,
            }).collect(),
            associated_blocks: vec!["module_creator".into()], buttons: Vec::new(), warnings: Vec::new(),
        };
        let plans = discover_native_machine_recipes(
            &[root.to_path_buf()], "oldmod", "newmod", &[], &[gui]
        ).unwrap();
        assert_eq!(plans.len(), 1);
        assert_eq!(plans[0].matching_mode, "unordered_catalyst");
        assert!(plans[0].runtime_supported);
        assert_eq!(plans[0].catalyst_item.as_deref(), Some("newmod:module_container"));
        assert_eq!(plans[0].associated_blocks, vec!["module_creator"]);
    }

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
        assert!(java.contains("ingredientCount + 1 == outputIndex"));
        assert!(java.contains("consumed[inputCount - 1] = 1"));
        assert!(java.contains("!key(catalyst).equals(recipe.catalyst())"));
        assert!(java.contains("private static boolean tickFuel"));
        assert!(java.contains("state[2] >= recipe.cookTicks()"));
        assert!(java.contains("String fuel, int fuelTicks, int cookTicks"));
        assert!(java.contains("public static boolean tickSequence"));
        assert!(java.contains("consume[sequence[step]]++"));
    }

    #[test]
    fn links_fuel_driven_infuser_recipe_to_its_menu_and_tick_settings() {
        let temp = tempdir().unwrap();
        let root = temp.path();
        fs::create_dir_all(root).unwrap();
        fs::write(root.join("ItemInit.java"), r#"
            class ItemInit {
                static Item nicronium, infusedNicronium, powerfulPolarcronite;
                void register() {
                    registerItem(ItemInit.nicronium, "nicronium");
                    registerItem(ItemInit.infusedNicronium, "infused_nicronium");
                    registerItem(ItemInit.powerfulPolarcronite, "powerful_polarcronite");
                }
            }
        "#).unwrap();
        fs::write(root.join("NicroniumInfuserRecipes.java"), r#"
            class NicroniumInfuserRecipes {
                static void init() {
                    new Recipe(ItemInit.infusedNicronium, new ItemStack[]{new ItemStack(ItemInit.nicronium)});
                }
                public static ItemStack getResult(ItemStack input) {
                    return new ItemStack(ItemInit.infusedNicronium);
                }
            }
        "#).unwrap();
        fs::write(root.join("TileEntityNicroniumInfuser.java"), r#"
            class TileEntityNicroniumInfuser {
                void update() { NicroniumInfuserRecipes.getResult(inventory.get(0)); }
                private int getCookTime(ItemStack stack) { return 1500; }
                private static int getItemBurnTime(ItemStack fuel) {
                    return fuel.getItem() == ItemInit.powerfulPolarcronite ? 1000 : 0;
                }
            }
        "#).unwrap();
        fs::write(root.join("ContainerNicroniumInfuser.java"), r#"
            class ContainerNicroniumInfuser {
                void update() { NicroniumInfuserRecipes.getResult(tile.getStackInSlot(0)); }
            }
        "#).unwrap();
        let gui = NativeGuiPlan {
            key: "nicronium_infuser_nicronium_infuser".into(),
            source_gui_id: "nicronium_infuser".into(),
            source_handler_class: "GuiHandler".into(),
            source_screen_class: "GuiNicroniumInfuser".into(),
            source_menu_class: "ContainerNicroniumInfuser".into(),
            source_path: "GuiNicroniumInfuser.java".into(),
            texture_path: None,
            image_width: 176,
            image_height: 166,
            slots: vec![
                crate::native_gui::NativeGuiSlot { index: 0, x: 17, y: 21 },
                crate::native_gui::NativeGuiSlot { index: 1, x: 17, y: 57 },
                crate::native_gui::NativeGuiSlot { index: 2, x: 98, y: 39 },
            ],
            buttons: Vec::new(),
            associated_blocks: vec!["nicronium_infuser".into()],
            warnings: Vec::new(),
        };
        let plans = discover_native_machine_recipes(
            &[root.to_path_buf()],
            "oldmod",
            "newmod",
            &[("TileEntityNicroniumInfuser".into(), vec!["nicronium_infuser".into()])],
            &[gui],
        ).unwrap();
        assert_eq!(plans.len(), 1);
        assert!(plans[0].runtime_supported);
        assert_eq!(plans[0].matching_mode, "fuel_smelting");
        assert_eq!(plans[0].fuel_item.as_deref(), Some("newmod:powerful_polarcronite"));
        assert_eq!(plans[0].fuel_burn_ticks, 1000);
        assert_eq!(plans[0].cook_ticks, 1500);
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
        assert!(java.contains("key(input).equals(expected)"));
        assert!(java.contains("return tickFuel(activeFuelRecipe == null ? fallbackFuelRecipe : activeFuelRecipe"));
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
        assert!(java.contains("state[2] >= recipe.cookTicks()"));
    }

    #[test]
    fn fossil_combiner_preserves_positional_empty_recipe_slots() {
        let source = r#"
            class FossilCombinerRecipes {
                public static ItemStack getResult(ItemStack... inputs) {
                    ArrayList<ItemStack> foundInputs = new ArrayList();
                    ArrayList<ItemStack> neededInputs = new ArrayList();
                    if (recipe.values.length == 15) {
                        for (int k = 0; k < 15; ++k) {
                            ItemStack stack = (ItemStack)neededInputs.get(k);
                            if (stack.func_77969_a(inputs[k]) || inputs[k].func_190926_b() && stack.func_190926_b()) {
                                foundInputs.add(stack);
                            }
                        }
                        if (foundInputs.containsAll(neededInputs)) return new ItemStack(recipe.result);
                    }
                    return null;
                }
            }
        "#;
        assert_eq!(matching_mode(source, 15), "ordered");
    }

    #[test]
    fn extracts_fuel_and_cook_durations_from_legacy_tile_entities() {
        let source = r#"
            class TileEntityNicroniumInfuser {
                private int getCookTime(ItemStack stack) { return 1500; }
                private static int getItemBurnTime(ItemStack fuel) {
                    return fuel.getItem() == ItemInit.powerfulPolarcronite ? 1000 : 0;
                }
            }
        "#;
        let fields = BTreeMap::from([
            ("powerfulPolarcronite".to_owned(), BTreeSet::from(["powerful_polarcronite".to_owned()])),
        ]);
        let result = fuel_machine_settings(
            source, &fields, &BTreeMap::new(), "lostinfinity", "lostinfinity"
        ).unwrap();
        assert_eq!(result, ("lostinfinity:powerful_polarcronite".into(), 1000, 1500));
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
}
