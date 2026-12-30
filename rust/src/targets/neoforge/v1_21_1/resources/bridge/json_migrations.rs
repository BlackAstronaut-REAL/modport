//! Pure legacy JSON rewrites used during NeoForge resource migration.

use super::*;

pub(super) fn rewrite_sound_json(value: Value, source_modid: &str, target_modid: &str) -> Value {
    match value {
        Value::String(text) => {
            let mut output = text;
            if let Some((namespace, path)) = output.split_once(':') {
                if namespace.eq_ignore_ascii_case(source_modid.trim()) {
                    output = format!("{}:{path}", target_modid.trim().to_lowercase());
                }
            }
            if let Some(path) = output.strip_prefix("sounds/") {
                output = format!("sounds/{}", path.to_lowercase());
            } else if let Some((namespace, path)) = output.split_once(':') {
                if namespace.eq_ignore_ascii_case(target_modid.trim()) && path.starts_with("sounds/") {
                    output = format!("{namespace}:sounds/{}", &path[7..].to_lowercase());
                }
            }
            // 1.13+ resource locations are lowercase-only; sound names are ids, not prose.
            if !output.chars().any(char::is_whitespace) { output = output.to_lowercase(); }
            Value::String(output)
        }
        Value::Array(values) => Value::Array(values.into_iter().map(|v| rewrite_sound_json(v, source_modid, target_modid)).collect()),
        Value::Object(values) => Value::Object(values.into_iter().map(|(k, v)| (k.to_lowercase(), rewrite_sound_json(v, source_modid, target_modid))).collect()),
        other => other,
    }
}

/// 1.7.10 `sounds.json` entries name files without a namespace; 1.21 reads those as `minecraft:`.
pub(super) fn namespace_bare_sounds(mut value: Value, target_modid: &str) -> Value {
    let ns = target_modid.trim().to_lowercase();
    let fix = |v: &mut Value| match v {
        Value::String(t) if !t.contains(':') => *t = format!("{ns}:{t}"),
        Value::Object(o) => {
            if let Some(Value::String(t)) = o.get_mut("name") { if !t.contains(':') { *t = format!("{ns}:{t}"); } }
        }
        _ => {}
    };
    if let Value::Object(events) = &mut value {
        for event in events.values_mut() {
            if let Some(Value::Array(list)) = event.get_mut("sounds") { list.iter_mut().for_each(fix); }
        }
    }
    value
}

fn add_minecraft_namespace(value: &mut Value) {
    if let Value::String(text) = value {
        if !text.contains(':') {
            *text = format!("minecraft:{text}");
        }
    }
}

fn migrate_loot_number_provider(value: &mut Value) {
    let Value::Object(object) = value else { return; };
    if object.contains_key("type") { return; }
    if object.contains_key("min") && object.contains_key("max") {
        object.insert("type".to_owned(), Value::String("minecraft:uniform".to_owned()));
    }
}

/// Convert the Forge 1.12 loot-table constructs still present in LIS resources
/// into the 1.21.1 datapack format, without changing item identities/count ranges.
pub(super) fn migrate_legacy_loot_table(
    value: Value,
    source_modid: &str,
    target_modid: &str,
) -> Value {
    fn visit(value: &mut Value) {
        let Value::Object(object) = value else {
            if let Value::Array(values) = value {
                for child in values { visit(child); }
            }
            return;
        };

        for key in ["type", "condition", "function"] {
            if let Some(value) = object.get_mut(key) {
                add_minecraft_namespace(value);
            }
        }

        let legacy_function = object.get("function").and_then(Value::as_str).map(str::to_owned);
        if let Some(function) = legacy_function {
            if function == "minecraft:looting_enchant" {
                object.insert(
                    "function".to_owned(),
                    Value::String("minecraft:enchanted_count_increase".to_owned()),
                );
                object.insert(
                    "enchantment".to_owned(),
                    Value::String("minecraft:looting".to_owned()),
                );
            }
        }

        if let Some(count) = object.get_mut("count") {
            migrate_loot_number_provider(count);
        }
        if let Some(rolls) = object.get_mut("rolls") {
            migrate_loot_number_provider(rolls);
        }
        for child in object.values_mut() {
            visit(child);
        }
    }

    let mut value = rewrite_namespace(value, source_modid, target_modid);
    if let Value::Object(root) = &mut value {
        root.entry("type".to_owned()).or_insert_with(|| Value::String("minecraft:entity".to_owned()));
    }
    visit(&mut value);
    value
}

pub(super) fn migrate_legacy_recipe_result(value: Value) -> Value {
    match value {
        Value::Object(mut object) => {
            for child in object.values_mut() {
                *child = migrate_legacy_recipe_result(std::mem::take(child));
            }
            if let Some(Value::Object(result)) = object.get_mut("result") {
                if !result.contains_key("id") {
                    if let Some(item) = result.remove("item") {
                        result.insert("id".to_owned(), item);
                    }
                }
            }
            Value::Object(object)
        }
        Value::Array(values) => Value::Array(values.into_iter().map(migrate_legacy_recipe_result).collect()),
        other => other,
    }
}

pub(super) fn rewrite_biome_modifier_type(value: Value) -> Value {
    match value {
        Value::String(text) if text.eq_ignore_ascii_case("forge:add_features") => Value::String("neoforge:add_features".to_owned()),
        Value::Array(values) => Value::Array(values.into_iter().map(rewrite_biome_modifier_type).collect()),
        Value::Object(values) => Value::Object(values.into_iter().map(|(k, v)| (k, rewrite_biome_modifier_type(v))).collect()),
        other => other,
    }
}

