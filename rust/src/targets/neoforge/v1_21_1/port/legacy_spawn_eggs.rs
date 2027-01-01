//! Spawn eggs for mobs registered with egg colors (`registerModEntity`, `registerGlobalEntityID`, or a helper taking
//! `(Class, String, int, int)`). Each becomes a `DeferredSpawnEggItem`, which shows up in the creative spawn egg tab,
//! carries the legacy colors, and is recognised as a spawn egg by recipe viewers.

use super::*;
use regex::Regex;

fn spawn_egg_item_field(item_id: &str) -> String {
    super::java_field_name(item_id, "ITEM")
}

pub(super) fn write(
    output_root: &Path,
    resources_root: &Path,
    package: &str,
    mod_id: &str,
    graph: &crate::discovery::mod_graph::ModGraph,
) -> Result<usize> {
    if graph.egg_colors.is_empty() { return Ok(0); }
    let registry_dir = output_root.join("src/main/java").join(package.replace('.', "/")).join("registry");
    let items_path = registry_dir.join("ModItems.java");
    let (Ok(entities), Ok(mut items)) = (fs::read_to_string(registry_dir.join("ModEntities.java")), fs::read_to_string(&items_path)) else { return Ok(0) };
    let holder_re = crate::parsing::regex_cache::cached_regex(r#"(ENTITY_\w+)\s*=\s*ENTITY_TYPES\.register\("([^"]+)""#)?;
    let holders: BTreeMap<String, String> = holder_re.captures_iter(&entities).map(|c| (c[2].to_owned(), c[1].to_owned())).collect();

    let assets = resources_root.join("assets").join(mod_id);
    let lang_path = assets.join("lang/en_us.json");
    let mut lang: Map<String, Value> = fs::read(&lang_path).ok()
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
        .and_then(|value| value.as_object().cloned()).unwrap_or_default();
    let mut lines = String::new();
    let mut egg_ids = Vec::new();
    for (class, (primary, secondary)) in &graph.egg_colors {
        let Some(entity) = graph.entities.get(class) else { continue };
        let registry = normalized_id(&entity.registry_name);
        let Some(holder) = holders.get(&registry) else { continue };
        let item_id = format!("{registry}_spawn_egg");
        if items.contains(&format!("\"{item_id}\"")) { continue; }
        let field = spawn_egg_item_field(&item_id);
        lines.push_str(&format!(
            "    public static final DeferredItem<Item> {field} = ITEMS.register(\"{item_id}\", () -> new net.neoforged.neoforge.common.DeferredSpawnEggItem(() -> (EntityType<? extends net.minecraft.world.entity.Mob>) (EntityType<?>) ModEntities.{holder}.get(), 0x{:06X}, 0x{:06X}, new Item.Properties()));\n",
            primary & 0xFFFFFF, secondary & 0xFFFFFF
        ));
        let model = assets.join(format!("models/item/{item_id}.json"));
        if !model.exists() {
            if let Some(parent) = model.parent() { fs::create_dir_all(parent)?; }
            fs::write(&model, "{\n  \"parent\": \"minecraft:item/template_spawn_egg\"\n}\n")?;
        }
        lang.entry(format!("item.{mod_id}.{item_id}")).or_insert_with(|| json!(format!("{} Spawn Egg", entity.display_name)));
        egg_ids.push(item_id);
    }
    if egg_ids.is_empty() { return Ok(0); }
    let Some(end) = items.rfind('}') else { return Ok(0) };
    items.insert_str(end, &format!("\n{lines}"));
    if !items.contains("import net.minecraft.world.entity.EntityType;") {
        items = items.replacen("\nimport ", "\nimport net.minecraft.world.entity.EntityType;\nimport ", 1);
    }
    fs::write(&items_path, items)?;
    if let Some(parent) = lang_path.parent() { fs::create_dir_all(parent)?; }
    fs::write(&lang_path, serde_json::to_vec_pretty(&Value::Object(lang))?)?;
    let tag = resources_root.join("data/c/tags/item/spawn_eggs.json");
    if let Some(parent) = tag.parent() { fs::create_dir_all(parent)?; }
    let values: Vec<Value> = egg_ids.iter().map(|id| json!(format!("{mod_id}:{id}"))).collect();
    fs::write(&tag, serde_json::to_vec_pretty(&json!({ "replace": false, "values": values }))?)?;
    Ok(egg_ids.len())
}

#[cfg(test)]
mod tests {
    use super::spawn_egg_item_field;

    #[test]
    fn spawn_egg_fields_are_valid_java_identifiers_for_resource_paths() {
        assert_eq!(
            spawn_egg_item_field("orespawn:alpha.beta/mob_spawn_egg"),
            "ITEM_ALPHA_BETA_MOB_SPAWN_EGG"
        );
        assert_eq!(
            spawn_egg_item_field("orespawn:plain_mob_spawn_egg"),
            "ITEM_PLAIN_MOB_SPAWN_EGG"
        );
    }
}
