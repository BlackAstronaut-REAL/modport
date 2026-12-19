//! Version-neutral legacy Java recipe and registration recovery.
//!
//! Converts Java recipe helper calls and registration fields into normalized
//! item references and recipe payloads. MCreator workspace export remains in
//! `targets::mcreator::recipes` and consumes these recovery records.

use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use walkdir::WalkDir;

pub(crate) fn compact_registry(path: &str) -> String {
    path.chars().filter(|ch| ch.is_ascii_alphanumeric()).flat_map(char::to_lowercase).collect()
}

pub(crate) fn snake_name(value: &str) -> String {
    let chars: Vec<char> = value.chars().collect();
    let mut result = String::new();
    for (index, ch) in chars.iter().copied().enumerate() {
        if ch.is_ascii_uppercase() && index > 0 {
            let previous = chars[index - 1];
            if previous.is_ascii_lowercase() || previous.is_ascii_digit() { result.push('_'); }
        }

#[derive(Debug, Clone, serde::Serialize)]
pub struct JavaRecipePayload {
    pub name: String,
    pub payload: Value,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct JavaBrewingRecipePayload {
    pub name: String,
    pub input: String,
    pub ingredient: String,
    pub result: String,
}

fn qualified_java_call_arguments(source: &str, receiver: &str, method: &str) -> Vec<String> {
    use crate::source::java::{extract_balanced, strip_java_comments};
    let source = strip_java_comments(source);
    let pattern = crate::regex_cache::cached_regex(&format!(
        r"\b{}\s*\.\s*{}\s*\(",
        regex::escape(receiver),
        regex::escape(method),
    )).expect("qualified Java recipe call regex");
    pattern.find_iter(&source).filter_map(|matched| {
        let open = matched.end().saturating_sub(1);
        extract_balanced(&source, open, '(', ')').ok().map(|(arguments, _)| arguments)
    }).collect()
}


fn normalize_java_item_ref(expression: &str) -> String {
    let mut expression = expression.trim().trim_matches('"').trim_matches('\'').to_owned();
    if let Some(path) = expression.strip_prefix("minecraft:block/") {
        return format!("minecraft:{path}");
    }
    if let Some(path) = expression.strip_prefix("minecraft:item/") {
        return format!("minecraft:{path}");
    }
    if let Some(tail) = expression.strip_prefix("Items.").or_else(|| expression.strip_prefix("items.")) {
        let mut tail = tail.to_owned();
        for prefix in ["ITEMS.", "items."] {
            while let Some(next) = tail.strip_prefix(prefix) {
                tail = next.to_owned();
            }
        }
        let field = tail.to_ascii_uppercase().replace('-', "_");
        let mapped = match field.as_str() {
            "FIELD_151068_BN" => "POTION",
            "FIELD_185155_BH" => "SPLASH_POTION",
            "FIELD_185156_BI" => "LINGERING_POTION",
            _ => field.as_str(),
        };
        return format!("Items.{mapped}");
    }
    if let Some(tail) = expression.strip_prefix("Blocks.").or_else(|| expression.strip_prefix("blocks.")) {
        let mut tail = tail.to_owned();
        for prefix in ["BLOCKS.", "blocks."] {
            while let Some(next) = tail.strip_prefix(prefix) {
                tail = next.to_owned();
            }
        }
        return format!("Blocks.{}", tail.to_ascii_uppercase().replace('-', "_"));
    }
    expression = expression.trim().to_owned();
    expression
}

fn java_call_arguments(source: &str, wanted: &[&str]) -> Vec<(String, String)> {
    use crate::source::java::{extract_balanced, strip_java_comments};

    let source = strip_java_comments(source);
    let bytes = source.as_bytes();
    let mut result = Vec::new();
    let mut index = 0usize;
    while index < bytes.len() {
        if bytes[index] == b'"' || bytes[index] == b'\'' {
            let quote = bytes[index];
            index += 1;
            while index < bytes.len() {
                if bytes[index] == b'\\' {
                    index = (index + 2).min(bytes.len());
                } else if bytes[index] == quote {
                    index += 1;
                    break;
                } else {
                    index += 1;
                }
            }
            continue;
        }
        if bytes[index].is_ascii_alphabetic() || bytes[index] == b'_' || bytes[index] == b'$' {
            let name_start = index;
            index += 1;
            while index < bytes.len()
                && (bytes[index].is_ascii_alphanumeric() || bytes[index] == b'_' || bytes[index] == b'$')
            {
                index += 1;
            }
            let name = &source[name_start..index];
            if !wanted.contains(&name) {
                continue;
            }
            let mut open = index;
            while open < bytes.len() && bytes[open].is_ascii_whitespace() {
                open += 1;
            }
            if open >= bytes.len() || bytes[open] != b'(' {
                continue;
            }
            if let Ok((arguments, end)) = extract_balanced(&source, open, '(', ')') {
                result.push((name.to_owned(), arguments));
                index = end;
            }
            continue;
        }
        index += 1;
    }
    result
}

fn java_string_literals(value: &str) -> Vec<String> {
    use crate::source::java::unquote_java_string;

    let bytes = value.as_bytes();
    let mut literals = Vec::new();
    let mut index = 0usize;
    while index < bytes.len() {
        if bytes[index] != b'"' {
            index += 1;
            continue;
        }
        let start = index;
        index += 1;
        while index < bytes.len() {
            if bytes[index] == b'\\' {
                index = (index + 2).min(bytes.len());
            } else if bytes[index] == b'"' {
                index += 1;
                break;
            } else {
                index += 1;
            }
        }
        literals.push(unquote_java_string(&value[start..index]));
    }
    literals
}

fn terminal_java_identifier(expression: &str) -> String {
    let trimmed = expression.trim().trim_end_matches(|ch: char| ch == ')' || ch == '(');
    let bytes = trimmed.as_bytes();
    let mut start = bytes.len();
    while start > 0 {
        let ch = bytes[start - 1];
        if ch.is_ascii_alphanumeric() || ch == b'_' || ch == b'$' {
            start -= 1;
        } else {
            break;
        }
    }
    trimmed[start..].to_owned()
}

/// Read registry names associated with static item/block fields from Java registration calls.
pub fn source_field_registered_names(
    source_roots: &[PathBuf],
    source_modid: &str,
) -> BTreeMap<String, std::collections::BTreeSet<String>> {
    let mut java_files = Vec::new();
    for root in source_roots {
        if !root.exists() {
            continue;
        }
        for entry in WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if entry.file_type().is_file()
                && entry.path().extension().and_then(|value| value.to_str())
                    .is_some_and(|value| value.eq_ignore_ascii_case("java"))
            {
                java_files.push(entry.into_path());
            }
        }
    }
    java_files.sort();

    let mut combined = String::new();
    for path in &java_files {
        if let Ok(bytes) = fs::read(path) {
            combined.push_str(&String::from_utf8_lossy(&bytes));
            combined.push('\n');
        }
    }

    let mut field_map = BTreeMap::<String, std::collections::BTreeSet<String>>::new();
    use crate::source::java::split_top_level;
    for (_call, raw_args) in java_call_arguments(&combined, &["registerItem", "registerBlock"]) {
        let args = split_top_level(&raw_args, ',');
        if args.len() < 2 {
            continue;
        }
        let field = terminal_java_identifier(&args[0]);
        if field.is_empty() {
            continue;
        }
        let literals = java_string_literals(&args[1]);
        let Some(raw_registry) = literals.last() else {
            continue;
        };
        let registry = if let Some((namespace, path)) = raw_registry.split_once(':') {
            if !namespace.eq_ignore_ascii_case(source_modid) {
                continue;
            }
            path
        } else {
            raw_registry.as_str()
        };
        let registry = snake_name(registry);
        if !registry.is_empty() {
            field_map.entry(field).or_default().insert(registry);
        }
    }

    // NeoForge DeferredRegister fields are commonly declared as:
    // RegistryObject<Item> RUBY = ITEMS.register("ruby", () -> new RubyItem()).
    let modern = crate::regex_cache::cached_regex(
        r#"(?s)\b([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*(?:ITEMS|BLOCKS|ITEM_REGISTRY|BLOCK_REGISTRY)\s*\.\s*register\s*\(\s*"([^"]+)"\s*,\s*[^;]{0,1800}\)\s*;"#
    ).expect("modern deferred registration expression");
    for capture in modern.captures_iter(&combined) {
        let field = capture.get(1).map(|value| value.as_str()).unwrap_or("");
        let registry = snake_name(capture.get(2).map(|value| value.as_str()).unwrap_or(""));
        if !field.is_empty() && !registry.is_empty() {
            field_map.entry(field.to_owned()).or_default().insert(registry);
        }
    }

    // Legacy item initialization commonly assigns an Item subclass directly
    // to ItemInit fields and publishes the instances through a shared list.
    // In those cases the first constructor string is the registry name.
    let item_constructor_assignment = crate::regex_cache::cached_regex(
        r"(?m)\b([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*(?:(?:\([A-Za-z_$][\w.$<>?, \[\]]*\)\s*)|\(*\s*)new\s+(Item[A-Za-z_$][A-Za-z0-9_$.]*)\s*\("
    ).expect("static legacy item constructor assignment regex");
    let class_name_pattern = crate::regex_cache::cached_regex(
        r"\bclass\s+([A-Za-z_$][A-Za-z0-9_$]*)"
    ).expect("static Java class name regex");
    for path in &java_files {
        let Ok(bytes) = fs::read(path) else { continue };
        let source = crate::source::java::strip_java_comments(&String::from_utf8_lossy(&bytes));
        let class_name = class_name_pattern.captures(&source)
            .and_then(|capture| capture.get(1))
            .map(|capture| capture.as_str().to_owned())
            .or_else(|| path.file_stem().and_then(|value| value.to_str()).map(str::to_owned))
            .unwrap_or_default();
        for capture in item_constructor_assignment.captures_iter(&source) {
            let Some(field) = capture.get(1).map(|value| value.as_str()) else { continue };
            let Some(constructor) = capture.get(0) else { continue };
            let open = constructor.end().saturating_sub(1);
            let Ok((arguments, _)) = crate::source::java::extract_balanced(&source, open, '(', ')') else { continue };
            let Some(raw_registry) = java_string_literals(&arguments).first().cloned() else { continue };
            let registry = if let Some((namespace, path)) = raw_registry.split_once(':') {
                if !namespace.eq_ignore_ascii_case(source_modid) { continue; }
                path
            } else {
                raw_registry.as_str()
            };
            let registry = snake_name(registry);
            if !registry.is_empty() {
                field_map.entry(field.to_owned()).or_default().insert(registry.clone());
                if !class_name.is_empty() {
                    field_map.entry(format!("{class_name}.{field}"))
                        .or_default()
                        .insert(registry);
                }
            }
        }
    }

    // Legacy block initialization uses the same direct-constructor pattern,
    // but block classes do not start with "Item". Resolve these fields too so
    // use-on-block handlers can bind source BlockInit fields to ModBlocks.
    let block_constructor_assignment = crate::regex_cache::cached_regex(
        r"(?m)\b([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*(?:(?:\([A-Za-z_$][\w.$<>?, \[\]]*\)\s*)|\(*\s*)new\s+Block[A-Za-z_$][A-Za-z0-9_$.]*\s*\("
    ).expect("static legacy block constructor assignment regex");
    for path in &java_files {
        let Ok(bytes) = fs::read(path) else { continue };
        let source = crate::source::java::strip_java_comments(&String::from_utf8_lossy(&bytes));
        let class_name = class_name_pattern.captures(&source)
            .and_then(|capture| capture.get(1))
            .map(|capture| capture.as_str().to_owned())
            .or_else(|| path.file_stem().and_then(|value| value.to_str()).map(str::to_owned))
            .unwrap_or_default();
        for capture in block_constructor_assignment.captures_iter(&source) {
            let Some(field) = capture.get(1).map(|value| value.as_str()) else { continue };
            let Some(constructor) = capture.get(0) else { continue };
            let open = constructor.end().saturating_sub(1);
            let Ok((arguments, _)) = crate::source::java::extract_balanced(&source, open, '(', ')') else { continue };
            let Some(raw_registry) = java_string_literals(&arguments).first().cloned() else { continue };
            let registry = if let Some((namespace, path)) = raw_registry.split_once(':') {
                if !namespace.eq_ignore_ascii_case(source_modid) { continue; }
                path
            } else {
                raw_registry.as_str()
            };
            let registry = snake_name(registry);
            if !registry.is_empty() {
                field_map.entry(field.to_owned()).or_default().insert(registry.clone());
                if !class_name.is_empty() {
                    field_map.entry(format!("{class_name}.{field}"))
                        .or_default()
                        .insert(registry);
                }
            }
        }
    }

    // Legacy armor sets often register their four concrete items through
    // registerAll(set.getArmor()) instead of registerItem(field, name).
    // Recover the qualified ArmorSet field and its constructor name so
    // expressions such as ArmorInit.vampyreonPrimeSet.helmet resolve uniquely.
    let armor_set_assignment = crate::regex_cache::cached_regex(
        r#"(?m)\b([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*new\s+ArmorSet\s*\(\s*"([^"]+)""#
    ).expect("static legacy ArmorSet assignment regex");
    for path in &java_files {
        let Ok(bytes) = fs::read(path) else { continue };
        let source = crate::source::java::strip_java_comments(&String::from_utf8_lossy(&bytes));
        let class_name = class_name_pattern.captures(&source)
            .and_then(|capture| capture.get(1))
            .map(|capture| capture.as_str().to_owned())
            .or_else(|| path.file_stem().and_then(|value| value.to_str()).map(str::to_owned))
            .unwrap_or_default();
        if class_name.is_empty() { continue; }
        for capture in armor_set_assignment.captures_iter(&source) {
            let Some(set_field) = capture.get(1).map(|value| value.as_str()) else { continue };
            let Some(set_name) = capture.get(2).map(|value| value.as_str()) else { continue };
            let base = snake_name(set_name);
            if base.is_empty() { continue; }
            for part in ["helmet", "chestplate", "leggings", "boots"] {
                field_map.entry(format!("{class_name}.{set_field}.{part}"))
                    .or_default().insert(format!("{base}_{part}"));
            }
        }
    }
    field_map
}

/// Resolve one Java ItemStack/Ingredient expression to an MCreator item token.
pub fn java_recipe_item_ref(
    expression: &str,
    field_map: &BTreeMap<String, std::collections::BTreeSet<String>>,
    registry_to_element: &BTreeMap<String, String>,
    source_modid: &str,
) -> String {
    use crate::source::java::split_top_level;

    let mut expression = normalize_java_item_ref(expression);
    for wrapper in ["new ItemStack", "Ingredient.of"] {
        if let Some(position) = expression.find(wrapper) {
            if let Some(open_rel) = expression[position..].find('(') {
                let open = position + open_rel;
                if let Ok((arguments, _)) = crate::source::java::extract_balanced(&expression, open, '(', ')') {
                    if let Some(first) = split_top_level(&arguments, ',').first() {
                        expression = normalize_java_item_ref(first);
                    }
                }
            }
        }
    }

    if let Some(position) = expression.to_ascii_lowercase().find("createvanillaspawnegg") {
        if let Some(open_rel) = expression[position..].find('(') {
            let open = position + open_rel;
            if let Ok((arguments, _)) = crate::source::java::extract_balanced(&expression, open, '(', ')') {
                if let Some(value) = split_top_level(&arguments, ',').first() {
                    let entity = value.trim().trim_matches('"').trim_matches('\'');
                    if !entity.is_empty() {
                        let path = entity.split(':').last().unwrap_or(entity);
                        return format!("Items.{}_SPAWN_EGG", path.to_ascii_uppercase().replace('-', "_"));
                    }
                }
            }
        }
    }

    let normalized = normalize_java_item_ref(&expression);
    if normalized == "AIR" {
        return "Items.AIR".to_owned();
    }
    // Prefer a fully-qualified source field when one exists; this matters
    // for legacy ArmorSet members whose leaf names repeat across every set.
    if let Some(registries) = field_map.get(&normalized) {
        for registry in registries {
            if let Some(element) = registry_to_element.get(&compact_registry(registry)) {
                return format!("CUSTOM:{element}");
            }
        }
        if let Some(registry) = registries.iter().next() {
            return format!("CUSTOM:{registry}");
        }
    }
    let parts: Vec<&str> = normalized.split('.').collect();
    if let Some(name) = parts.last().copied() {
        if !name.is_empty()
            && parts.iter().all(|part| {
                !part.is_empty() && part.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '$')
            })
        {
            if let Some(registries) = field_map.get(name) {
                for registry in registries {
                    if let Some(element) = registry_to_element.get(&compact_registry(registry)) {
                        return format!("CUSTOM:{element}");
                    }
                }
                if let Some(registry) = registries.iter().next() {
                    return format!("CUSTOM:{registry}");
                }
            }
            if normalized.starts_with("Items.") {
                return format!("Items.{}", name.to_ascii_uppercase());
            }
            if normalized.starts_with("Blocks.") {
                return format!("Blocks.{}#0", name.to_ascii_uppercase());
            }
        }
    }

    if normalized.starts_with("Items.") || normalized.starts_with("Blocks.") {
        return normalized;
    }
    let _ = source_modid;
    String::new()
}

/// Recover old Forge simple BrewingRecipeRegistry.addRecipe calls.
pub fn java_brewing_recipe_payloads(
    source_roots: &[PathBuf],
    source_modid: &str,
    field_map: &BTreeMap<String, std::collections::BTreeSet<String>>,
    registry_to_element: &BTreeMap<String, String>,
) -> Vec<JavaBrewingRecipePayload> {
    let mut java_files = Vec::new();
    for root in source_roots {
        if !root.exists() { continue; }
        for entry in WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if entry.file_type().is_file()
                && entry.path().extension().and_then(|value| value.to_str())
                    .is_some_and(|value| value.eq_ignore_ascii_case("java")) {
                java_files.push(entry.into_path());
            }
        }
    }
    java_files.sort();
    let mut combined = String::new();
    for path in java_files {
        if let Ok(bytes) = fs::read(path) {
            combined.push_str(&String::from_utf8_lossy(&bytes));
            combined.push('\n');
        }
    }

    use crate::source::java::split_top_level;
    let mut output = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for raw_args in qualified_java_call_arguments(&combined, "BrewingRecipeRegistry", "addRecipe") {
        let args = split_top_level(&raw_args, ',');
        if args.len() < 3 { continue; }
        let input = java_recipe_item_ref(&args[0], field_map, registry_to_element, source_modid);
        let ingredient = java_recipe_item_ref(&args[1], field_map, registry_to_element, source_modid);
        let result = java_recipe_item_ref(&args[2], field_map, registry_to_element, source_modid);
        if input.is_empty() || ingredient.is_empty() || result.is_empty() { continue; }
        let ingredient_leaf = ingredient.strip_prefix("CUSTOM:")
            .unwrap_or_else(|| ingredient.split(':').last().unwrap_or(&ingredient));
        let result_leaf = result.strip_prefix("CUSTOM:")
            .unwrap_or_else(|| result.split(':').last().unwrap_or(&result));
        let name = snake_name(&format!("brewing_{ingredient_leaf}_to_{result_leaf}"));
        if name.is_empty() || !seen.insert(name.clone()) { continue; }
        output.push(JavaBrewingRecipePayload { name, input, ingredient, result });
    }
    output
}

/// Recover addShapedRecipe/addShapelessRecipe Java helper calls when recipe JSON is absent.
pub fn java_recipe_payloads(
    source_roots: &[PathBuf],
    source_modid: &str,
    field_map: &BTreeMap<String, std::collections::BTreeSet<String>>,
    registry_to_element: &BTreeMap<String, String>,
) -> Vec<JavaRecipePayload> {
    let mut java_files = Vec::new();
    for root in source_roots {
        if !root.exists() {
            continue;
        }
        for entry in WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if entry.file_type().is_file()
                && entry.path().extension().and_then(|value| value.to_str())
                    .is_some_and(|value| value.eq_ignore_ascii_case("java"))
            {
                java_files.push(entry.into_path());
            }
        }
    }
    java_files.sort();

    let mut combined = String::new();
    for path in java_files {
        if let Ok(bytes) = fs::read(path) {
            combined.push_str(&String::from_utf8_lossy(&bytes));
            combined.push('\n');
        }
    }

    use crate::source::java::{split_top_level, unquote_java_string};
    let mut output = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for (call_name, raw_args) in java_call_arguments(&combined, &["addShapelessRecipe", "addShapedRecipe", "addSmelting"]) {
        let args = split_top_level(&raw_args, ',');
        if call_name == "addSmelting" {
            if args.len() < 3 { continue; }
            let input_ref = java_recipe_item_ref(&args[0], field_map, registry_to_element, source_modid);
            let output_ref = java_recipe_item_ref(&args[1], field_map, registry_to_element, source_modid);
            if input_ref.is_empty() || output_ref.is_empty() { continue; }
            let leaf = input_ref.strip_prefix("CUSTOM:").unwrap_or_else(|| input_ref.split(':').last().unwrap_or(&input_ref));
            let name = snake_name(&format!("smelting_{leaf}"));
            if name.is_empty() || !seen.insert(name.clone()) { continue; }
            let experience = args[2].trim().trim_end_matches('F').trim_end_matches('f')
                .parse::<f64>().unwrap_or(0.0);
            output.push(JavaRecipePayload {
                name,
                payload: json!({
                    "type":"minecraft:smelting",
                    "ingredient":{"item":input_ref},
                    "result":output_ref,
                    "experience":experience,
                    "cookingtime":200
                }),
                warnings: Vec::new(),
            });
            continue;
        }
        if args.len() < 4 {
            continue;
        }

        let first_arg = &args[0];
        let recipe_id = if let Some(position) = first_arg.find("cpId") {
            let tail = &first_arg[position..];
            let Some(start) = tail.find('"') else { continue };
            let literal = &tail[start..];
            let Some(end) = literal[1..].find('"') else { continue };
            unquote_java_string(&literal[..end + 2])
        } else {
            let literals = java_string_literals(first_arg);
            literals.into_iter().next().unwrap_or_default()
        };
        let name = snake_name(&recipe_id);
        if name.is_empty() || !seen.insert(name.clone()) {
            continue;
        }

        let output_ref = java_recipe_item_ref(&args[2], field_map, registry_to_element, source_modid);
        if output_ref.is_empty() {
            continue;
        }

        let mut warnings = Vec::new();
        let payload = if call_name == "addShapelessRecipe" {
            let mut ingredients = Vec::new();
            for argument in args.iter().skip(3) {
                let reference = java_recipe_item_ref(argument, field_map, registry_to_element, source_modid);
                if !reference.is_empty() {
                    ingredients.push(json!({"item":reference}));
                }
            }
            if ingredients.is_empty() {
                continue;
            }
            json!({
                "type":"minecraft:crafting_shapeless",
                "ingredients":ingredients,
                "result":{"item":output_ref,"count":1}
            })
        } else {
            let mut patterns = Vec::new();
            let mut index = 3usize;
            while index < args.len() {
                let value = args[index].trim();
                if value.starts_with('"') && value.ends_with('"') {
                    let decoded = unquote_java_string(value);
                    if !decoded.is_empty() && decoded.chars().count() <= 3 {
                        patterns.push(decoded);
                        index += 1;
                        continue;
                    }
                }
                break;
            }

            let mut key = serde_json::Map::new();
            while index + 1 < args.len() {
                let token = args[index].trim();
                let value = args[index + 1].trim();
                index += 2;
                let Some(start) = token.find('\'') else {
                    continue;
                };
                let Some(end_rel) = token[start + 1..].find('\'') else {
                    continue;
                };
                let character = &token[start + 1..start + 1 + end_rel];
                let reference = java_recipe_item_ref(value, field_map, registry_to_element, source_modid);
                if !reference.is_empty() {
                    key.insert(character.to_owned(), json!({"item":reference}));
                }
            }
            if patterns.is_empty() || key.is_empty() {
                continue;
            }
            json!({
                "type":"minecraft:crafting_shaped",
                "pattern":patterns,
                "key":key,
                "result":{"item":output_ref,"count":1}
            })
        };
        output.push(JavaRecipePayload { name, payload, warnings:std::mem::take(&mut warnings) });
    }
    output
}

#[cfg(test)]
mod java_recipe_tests {
    use super::*;

    #[test]
    fn normalizes_wrapped_vanilla_and_custom_java_recipe_references() {
        let field_map = BTreeMap::from([
            ("IRON_INGOT".to_owned(), std::collections::BTreeSet::from(["iron_ingot".to_owned()]))
        ]);
        let registry = BTreeMap::from([("ironingot".to_owned(),"IronIngot".to_owned())]);
        assert_eq!(java_recipe_item_ref("Items.ITEMS.STICK", &field_map, &registry, "demo"), "Items.STICK");
        assert_eq!(java_recipe_item_ref("new ItemStack(Blocks.BLOCKS.STONE, 1)", &field_map, &registry, "demo"), "Blocks.STONE#0");
        assert_eq!(java_recipe_item_ref("Ingredient.of(Items.IRON_INGOT)", &field_map, &registry, "demo"), "CUSTOM:IronIngot");
        assert_eq!(java_recipe_item_ref(r#"Items.createVanillaSpawnEgg("minecraft:zombie")"#, &field_map, &registry, "demo"), "Items.ZOMBIE_SPAWN_EGG");
    }

    #[test]
    fn recovers_java_shaped_and_shapeless_recipe_helper_calls() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("source");
        fs::create_dir_all(&source).unwrap();
        fs::write(source.join("Recipes.java"), r#"
            // addShapelessRecipe(cpId("ignored"), 0, Items.STICK, Items.STONE);
            public void register() {
              addShapelessRecipe(cpId("magic_dust"), 0, Items.STICK,
                  Items.REDSTONE, Ingredient.of(Items.GLOWSTONE_DUST));
              addShapedRecipe(cpId("test_sword"), 0, Items.DIAMOND_SWORD,
                  " D ", " D ", " S ", 'D', Items.DIAMOND, 'S', Items.STICK);
            }
        "#).unwrap();
        let field_map = BTreeMap::new();
        let registry = BTreeMap::new();
        let recovered = java_recipe_payloads(&[source], "demo", &field_map, &registry);
        assert_eq!(recovered.len(), 2);
        assert_eq!(recovered[0].name, "magic_dust");
        assert_eq!(recovered[0].payload["type"], "minecraft:crafting_shapeless");
        assert_eq!(recovered[1].name, "test_sword");
        assert_eq!(recovered[1].payload["type"], "minecraft:crafting_shaped");
        assert_eq!(recovered[1].payload["pattern"][0], " D ");
        assert_eq!(recovered[1].payload["key"]["D"]["item"], "Items.DIAMOND");
    }

    #[test]
    fn recovers_legacy_smelting_calls_and_mcp_potion_aliases() {
        let temp = tempfile::tempdir().unwrap();
        fs::create_dir_all(temp.path()).unwrap();
        fs::write(temp.path().join("CustomRecipes.java"), r#"
            class CustomRecipes {
                void register() {
                    GameRegistry.addSmelting(ItemInit.honeyJar, new ItemStack(ItemInit.amber), 0.7F);
                }
            }
        "#).unwrap();
        let fields = BTreeMap::from([
            ("honeyJar".to_owned(), std::collections::BTreeSet::from(["honey_jar".to_owned()])),
            ("amber".to_owned(), std::collections::BTreeSet::from(["amber".to_owned()])),
        ]);
        let recovered = java_recipe_payloads(&[temp.path().to_path_buf()], "demo", &fields, &BTreeMap::new());
        assert_eq!(recovered.len(), 1);
        assert_eq!(recovered[0].name, "smelting_honey_jar");
        assert_eq!(recovered[0].payload["type"], "minecraft:smelting");
        assert_eq!(recovered[0].payload["ingredient"]["item"], "CUSTOM:honey_jar");
        assert_eq!(recovered[0].payload["result"], "CUSTOM:amber");
        assert_eq!(recovered[0].payload["experience"], 0.7);
        assert_eq!(normalize_java_item_ref("Items.field_151068_bn"), "Items.POTION");
    }

    #[test]
    fn recovers_qualified_legacy_brewing_registry_calls() {
        let temp = tempfile::tempdir().unwrap();
        fs::create_dir_all(temp.path()).unwrap();
        fs::write(temp.path().join("CustomBrewingRecipes.java"), r#"
            class CustomBrewingRecipes {
                void register() {
                    BrewingRecipeRegistry.addRecipe(
                        new ItemStack(Items.field_151068_bn),
                        new ItemStack(ItemInit.explosiveSack),
                        new ItemStack(ItemInit.firebloodSolution));
                }
            }
        "#).unwrap();
        let fields = BTreeMap::from([
            ("explosiveSack".to_owned(), std::collections::BTreeSet::from(["explosive_sack".to_owned()])),
            ("firebloodSolution".to_owned(), std::collections::BTreeSet::from(["fireblood_solution".to_owned()])),
        ]);
        let recovered = java_brewing_recipe_payloads(&[temp.path().to_path_buf()], "demo", &fields, &BTreeMap::new());
        assert_eq!(recovered.len(), 1);
        assert_eq!(recovered[0].input, "Items.POTION");
        assert_eq!(recovered[0].ingredient, "CUSTOM:explosive_sack");
        assert_eq!(recovered[0].result, "CUSTOM:fireblood_solution");
    }

    #[test]
    fn derives_registry_names_from_modern_deferred_register_fields() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        std::fs::write(root.join("ModItems.java"), r#"
            public class ModItems {
                public static final RegistryObject<Item> RUBY = ITEMS.register("ruby", () -> new RubyItem());
                public static final RegistryObject<Block> RUBY_ORE = BLOCKS.register("ruby_ore", () -> new RubyOreBlock());
            }
            class RubyItem extends Item { }
            class RubyOreBlock extends Block { }
        "#).unwrap();
        let fields = source_field_registered_names(&[root.to_path_buf()], "demo");
        assert_eq!(fields["RUBY"].iter().next().unwrap(), "ruby");
        assert_eq!(fields["RUBY_ORE"].iter().next().unwrap(), "ruby_ore");
    }

    #[test]
    fn derives_custom_field_registry_names_from_registration_calls() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("source");
        fs::create_dir_all(&source).unwrap();
        fs::write(source.join("ModItems.java"), r#"
            public final class ModItems {
                public static void register() {
                    registerItem(ModItems.IRON_INGOT, "demo:iron_ingot");
                    registerBlock(ModBlocks.COPPER_ORE, "copper_ore");
                }
            }
        "#).unwrap();
        let fields = source_field_registered_names(&[source], "demo");
        assert_eq!(fields["IRON_INGOT"].iter().next().unwrap(), "iron_ingot");
        assert_eq!(fields["COPPER_ORE"].iter().next().unwrap(), "copper_ore");
    }

    #[test]
    fn emitter_recovers_java_recipes_when_resource_json_is_absent() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("source");
        fs::create_dir_all(&source).unwrap();
        fs::write(source.join("ModItems.java"), r#"
            public class ModItems {
                public static void register() {
                    registerItem(ModItems.IRON_INGOT, "iron_ingot");
                    addShapelessRecipe(cpId("iron_dust"), 0, ModItems.IRON_INGOT,
                        Items.REDSTONE, Ingredient.of(Items.GLOWSTONE_DUST));
                }
            }
        "#).unwrap();
        let mut workspace = serde_json::json!({"mod_elements":[]});
        let registry_map = BTreeMap::from([("ironingot".to_owned(), "IronIngot".to_owned())]);
        let output = temp.path().join("elements");
        let report = emit_recipe_elements(&[source], &output, &mut workspace, "demo", &registry_map, 89).unwrap();
        assert_eq!(report.exported.len(), 1);
        assert_eq!(report.exported[0].registry_name, "iron_dust");
        let element: Value = serde_json::from_slice(&std::fs::read(output.join("IronDustRecipe.mod.json")).unwrap()).unwrap();
        assert_eq!(element["definition"]["recipeReturnStack"], "CUSTOM:IronIngot");
        assert_eq!(element["definition"]["recipeSlots"][0], "Items.REDSTONE");
        assert_eq!(element["definition"]["recipeSlots"][1], "Items.GLOWSTONE_DUST");
    }
}

#[cfg(test)]
mod additional_legacy_field_tests {
    use super::*;

    #[test]
    fn discovers_legacy_plural_and_modern_singular_recipe_directories() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("source");
        let legacy = root.join("assets/legacy/recipes/old.json");
        let modern = root.join("data/modern/recipe/new.json");
        std::fs::create_dir_all(legacy.parent().unwrap()).unwrap();
        std::fs::create_dir_all(modern.parent().unwrap()).unwrap();
        std::fs::write(&legacy, "{}").unwrap();
        std::fs::write(&modern, "{}").unwrap();

        let files = recipe_source_files(&[root]);
        assert_eq!(files.len(), 2);
        assert!(files.iter().any(|path| path.ends_with("old.json")));
        assert!(files.iter().any(|path| path.ends_with("new.json")));
    }

    #[test]
    fn resolves_legacy_armor_set_members_by_qualified_field() {
        let temp = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(temp.path()).unwrap();
        std::fs::write(temp.path().join("ArmorInit.java"), r#"
            class ArmorInit {
                static ArmorSet vampyreonPrimeSet;
                static ArmorSet spectrosPrimeSet;
                static {
                    vampyreonPrimeSet = new ArmorSet("Vampyreon_prime", ItemVampyreonPrimeArmor.class);
                    spectrosPrimeSet = new ArmorSet("Spectros_prime", ItemSpectrosPrimeArmor.class);
                }
            }
        "#).unwrap();
        let fields = source_field_registered_names(&[temp.path().to_path_buf()], "lostinfinity");
        assert_eq!(
            java_recipe_item_ref("ArmorInit.vampyreonPrimeSet.helmet", &fields, &BTreeMap::new(), "lostinfinity"),
            "CUSTOM:vampyreon_prime_helmet"
        );
        assert_eq!(
            java_recipe_item_ref("ArmorInit.spectrosPrimeSet.chestplate", &fields, &BTreeMap::new(), "lostinfinity"),
            "CUSTOM:spectros_prime_chestplate"
        );
    }


    #[test]
    fn discovers_legacy_plural_and_modern_singular_recipe_directories() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("source");
        let legacy = root.join("assets/legacy/recipes/old.json");
        let modern = root.join("data/modern/recipe/new.json");
        std::fs::create_dir_all(legacy.parent().unwrap()).unwrap();
        std::fs::create_dir_all(modern.parent().unwrap()).unwrap();
        std::fs::write(&legacy, "{}").unwrap();
        std::fs::write(&modern, "{}").unwrap();

        let files = recipe_source_files(&[root]);
        assert_eq!(files.len(), 2);
        assert!(files.iter().any(|path| path.ends_with("old.json")));
        assert!(files.iter().any(|path| path.ends_with("new.json")));
    }

    #[test]
    fn resolves_legacy_armor_set_members_by_qualified_field() {
        let temp = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(temp.path()).unwrap();
        std::fs::write(temp.path().join("ArmorInit.java"), r#"
            class ArmorInit {
                static ArmorSet vampyreonPrimeSet;
                static ArmorSet spectrosPrimeSet;
                static {
                    vampyreonPrimeSet = new ArmorSet("Vampyreon_prime", ItemVampyreonPrimeArmor.class);
                    spectrosPrimeSet = new ArmorSet("Spectros_prime", ItemSpectrosPrimeArmor.class);
                }
            }
        "#).unwrap();
        let fields = source_field_registered_names(&[temp.path().to_path_buf()], "lostinfinity");
        assert_eq!(
            java_recipe_item_ref("ArmorInit.vampyreonPrimeSet.helmet", &fields, &BTreeMap::new(), "lostinfinity"),
            "CUSTOM:vampyreon_prime_helmet"
        );
        assert_eq!(
            java_recipe_item_ref("ArmorInit.spectrosPrimeSet.chestplate", &fields, &BTreeMap::new(), "lostinfinity"),
            "CUSTOM:spectros_prime_chestplate"
        );
    }

    #[test]
    fn maps_legacy_iteminit_fields_from_item_constructor_registry_names() {
        let temp = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(temp.path()).unwrap();
        std::fs::write(temp.path().join("ItemInit.java"), r#"
            public class ItemInit {
                public static final Item smolderingGhastTear =
                    new ItemBasicDescription("smoldering_ghasttear", TabsInit.TAB_SUPERMUTATED, "Use a Water Bucket.");
                public static Item modulePower;
                static {
                    modulePower = new ItemBasicDescription("module_power", TabsInit.TAB_MODULES, "A powered module.");
                }
            }
        "#).unwrap();
        let fields = source_field_registered_names(&[temp.path().to_path_buf()], "lostinfinity");
        assert!(fields["smolderingGhastTear"].contains("smoldering_ghasttear"));
        assert!(fields["ItemInit.smolderingGhastTear"].contains("smoldering_ghasttear"));
        assert!(fields["modulePower"].contains("module_power"));
        assert!(fields["ItemInit.modulePower"].contains("module_power"));
        assert_eq!(
            java_recipe_item_ref("ItemInit.smolderingGhastTear", &fields, &BTreeMap::new(), "lostinfinity"),
            "CUSTOM:smoldering_ghasttear"
        );
    }

}
