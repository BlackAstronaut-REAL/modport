//! Post-content localization and item-model resource completion.
//!
//! Migrates legacy language values, supplies target keys for recovered tabs/GUI/effects,
//! and writes mode-specific item model variants plus entity fallback textures.

use super::*;

pub(super) struct ContentLocalizationContext<'a> {
    pub(super) roots: &'a [PathBuf],
    pub(super) source_mod_id: &'a str,
    pub(super) target_mod_id: &'a str,
    pub(super) resources_root: &'a Path,
    pub(super) creative_tab_catalog: &'a CreativeTabCatalog,
    pub(super) native_guis: &'a [NativeGuiPlan],
    pub(super) legacy_potion_effects: &'a [crate::conversion::combat::plan::NativeLegacyPotionEffect],
    pub(super) legacy_held_items: &'a [crate::source::forge::common::items::held_items::LegacyHeldItemPlan],
    pub(super) returning_projectile_model_items: &'a [String],
    pub(super) native_combat: &'a Option<crate::conversion::combat::plan::NativeCombatPlan>,
    pub(super) item_records: &'a [ItemRecord],
    pub(super) tool_records: &'a [ToolRecord],
    pub(super) health_overlay_texture: Option<String>,
    pub(super) generated_resource_files: &'a mut Vec<String>,
}

fn mode_model_variant_count(
    mode: &crate::source::forge::common::items::held_items::LegacyItemModeUpdatePlan,
) -> usize {
    let tooltip_count = mode.mode_tooltip_lines.len().max(2) as u32;
    mode.cycle_limit.unwrap_or(tooltip_count).max(2) as usize
}

fn include_returning_projectile_models(
    mode_model_variants: &mut BTreeMap<String, usize>,
    returning_items: &[String],
) {
    for item in returning_items {
        mode_model_variants.entry(normalized_id(item))
            .and_modify(|count| *count = (*count).max(2))
            .or_insert(2);
    }
}

fn gui_display_name(
    gui: &NativeGuiPlan,
    language: &BTreeMap<String, String>,
    target_mod_id: &str,
) -> String {
    for (category, ids) in [("block", &gui.associated_blocks), ("item", &gui.associated_items)] {
        for id in ids {
            let path = id.rsplit(':').next().unwrap_or(id);
            let key = format!("{category}.{target_mod_id}.{path}");
            if let Some(name) = language.get(&key).filter(|name| !name.trim().is_empty()) {
                return name.clone();
            }
        }
    }

    let fallback_id = gui.associated_blocks.first()
        .or_else(|| gui.associated_items.first())
        .map(|id| id.rsplit(':').next().unwrap_or(id))
        .unwrap_or_else(|| {
            gui.key.strip_prefix("item_").unwrap_or(&gui.key)
        });
    display_name_from_id(fallback_id)
}

fn apply_gui_titles(
    guis: &[NativeGuiPlan],
    language: &mut BTreeMap<String, String>,
    target_mod_id: &str,
) {
    for gui in guis {
        let title = gui_display_name(gui, language, target_mod_id);
        // The associated registered content's translation is more reliable than
        // legacy GUI/container keys that sometimes repeat the block or item name.
        language.insert(format!("container.{target_mod_id}.{}", gui.key), title);
    }
}

pub(super) fn complete_content_localization(context: ContentLocalizationContext<'_>) -> Result<()> {
    let ContentLocalizationContext {
        roots, source_mod_id, target_mod_id, resources_root, creative_tab_catalog,
        native_guis, legacy_potion_effects, legacy_held_items, returning_projectile_model_items, native_combat, item_records, tool_records,
        health_overlay_texture, generated_resource_files,
    } = context;

let mut migrated_language = crate::localization::migrate_legacy_language_entries(
    roots, &source_mod_id, &target_mod_id
);
for (tab_id, tab) in &creative_tab_catalog.custom_tabs {
    let key = format!("itemGroup.{target_mod_id}.{tab_id}");
    if !migrated_language.contains_key(&key) {
        let legacy_key = format!("itemGroup.{target_mod_id}.tab_{tab_id}");
        let title = migrated_language.get(&legacy_key).cloned().unwrap_or_else(|| tab.title.clone());
        migrated_language.insert(key, title);
    }
}
apply_gui_titles(native_guis, &mut migrated_language, target_mod_id);
for effect in legacy_potion_effects {
    migrated_language.entry(format!("effect.{target_mod_id}.{}", effect.registry_name))
        .or_insert_with(|| display_name_from_id(&effect.registry_name));
}
if !migrated_language.is_empty() {
    let lang_path = resources_root.join("assets").join(&target_mod_id).join("lang/en_us.json");
    if let Some(parent) = lang_path.parent() { fs::create_dir_all(parent)?; }
    let mut entries = if lang_path.is_file() {
        serde_json::from_slice::<Value>(&fs::read(&lang_path)?).ok()
            .and_then(|value| value.as_object().cloned()).unwrap_or_default()
    } else { Map::new() };
    for (key, value) in migrated_language {
        entries.insert(key, json!(value));
    }
    fs::write(&lang_path, format!("{}\n", serde_json::to_string_pretty(&Value::Object(entries))?))?;
}
let mut mode_model_variants = BTreeMap::<String, usize>::new();
// Item-level IModeSelect plans also own model variants. This covers the
// Elementium bow tier limits and the Dawn/Dusk paired mode models even when
// no combat-only plan happened to classify the item's attack hook.
for item in legacy_held_items {
    let Some(mode) = item.mode_update.as_ref() else { continue; };
    let count = mode_model_variant_count(mode);
    mode_model_variants.insert(normalized_id(&mode.registry_name), count);
}
include_returning_projectile_models(&mut mode_model_variants, returning_projectile_model_items);
if let Some(combat) = native_combat.as_ref() {
    for rule in &combat.mode_switch_melee_items {
        mode_model_variants.insert(normalized_id(&rule.registry_name), 2);
    }
    for rule in combat.max_health_attack_items.iter().filter(|rule| rule.mode_toggle_tag.is_some()) {
        mode_model_variants.insert(normalized_id(&rule.registry_name), 2);
    }
    for rule in &combat.name_selection_items {
        mode_model_variants.insert(normalized_id(&rule.registry_name), rule.group_patterns.len().max(1));
    }
}
generated_resource_files.extend(write_mode_item_model_variants(
    &resources_root, &target_mod_id, &item_records, &tool_records, &mode_model_variants
)?);
generated_resource_files.extend(write_missing_entity_texture(&resources_root, &target_mod_id)?);
if let Some(path) = health_overlay_texture {
    if !generated_resource_files.contains(&path) {
        generated_resource_files.push(path);
    }
}

    Ok(())
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::forge::common::items::held_items::LegacyItemModeUpdatePlan;

    fn mode_plan(id: &str, limit: Option<u32>, tooltip_modes: usize) -> LegacyItemModeUpdatePlan {
        LegacyItemModeUpdatePlan {
            registry_name: id.to_owned(),
            tag: "elements_data".to_owned(),
            integer_mode: true,
            model_data_offset: 0,
            cycle_limit_tag: Some("elements_stored".to_owned()),
            cycle_limit: limit,
            mode_tooltip_lines: (0..tooltip_modes)
                .map(|index| vec![format!("Mode {index}")])
                .collect(),
            paired_item_registry_name: None,
            unpaired_tooltip_lines: Vec::new(),
            paired_tooltip_lines: Vec::new(),
        }
    }

    fn gui_plan(key: &str, blocks: Vec<String>, items: Vec<String>) -> NativeGuiPlan {
        NativeGuiPlan {
            key: key.to_owned(),
            source_gui_id: "74".to_owned(),
            source_handler_class: "GuiHandler".to_owned(),
            source_screen_class: "GuiPortableBeacon".to_owned(),
            source_menu_class: "ContainerPortableBeacon".to_owned(),
            source_path: String::new(),
            texture_path: None,
            image_width: 176,
            image_height: 166,
            slots: Vec::new(),
            buttons: Vec::new(),
            associated_blocks: blocks,
            associated_items: items,
            requires_sneaking: false,
            requires_not_sneaking: false,
            item_potion_effects: None,
            warnings: Vec::new(),
        }
    }

    #[test]
    fn gui_titles_use_associated_block_and_item_translations() {
        let block_gui = gui_plan(
            "fabrication_station_fabrication_station",
            vec!["lostinfinity:fabrication_station".to_owned()],
            Vec::new(),
        );
        let item_gui = gui_plan(
            "item_portable_beacon_74",
            Vec::new(),
            vec!["lostinfinity:portable_beacon".to_owned()],
        );
        let language = BTreeMap::from([
            ("block.ported.fabrication_station".to_owned(), "Fabrication Station".to_owned()),
            ("item.ported.portable_beacon".to_owned(), "Portable Beacon".to_owned()),
        ]);

        assert_eq!(gui_display_name(&block_gui, &language, "ported"), "Fabrication Station");
        assert_eq!(gui_display_name(&item_gui, &language, "ported"), "Portable Beacon");
    }

    #[test]
    fn associated_content_translation_overrides_stale_legacy_gui_title() {
        let gui = gui_plan(
            "fabrication_station_fabrication_station",
            vec!["lostinfinity:fabrication_station".to_owned()],
            Vec::new(),
        );
        let key = "container.ported.fabrication_station_fabrication_station".to_owned();
        let mut language = BTreeMap::from([
            ("block.ported.fabrication_station".to_owned(), "Fabrication Station".to_owned()),
            (key.clone(), "Fabrication Station Fabrication Station".to_owned()),
        ]);

        apply_gui_titles(&[gui], &mut language, "ported");

        assert_eq!(language.get(&key).map(String::as_str), Some("Fabrication Station"));
    }

    #[test]
    fn gui_title_fallback_uses_content_id_not_generated_item_gui_key() {
        let item_gui = gui_plan(
            "item_portable_beacon_74",
            Vec::new(),
            vec!["lostinfinity:portable_beacon".to_owned()],
        );
        assert_eq!(gui_display_name(&item_gui, &BTreeMap::new(), "ported"), "Portable Beacon");
    }

    #[test]
    fn item_mode_resources_preserve_each_elementium_tier_limit() {
        assert_eq!(mode_model_variant_count(&mode_plan("elementium_bow_mk1", Some(4), 0)), 4);
        assert_eq!(mode_model_variant_count(&mode_plan("elementium_bow_mk2", Some(5), 0)), 5);
        assert_eq!(mode_model_variant_count(&mode_plan("elementium_bow_mk3", Some(7), 0)), 7);
    }

    #[test]
    fn returning_projectiles_generate_active_item_model_states_for_all_launchers() {
        let returning_items = vec![
            "infinity_trident_mk1".to_owned(),
            "infinity_trident_mk2".to_owned(),
        ];
        let mut variants = BTreeMap::new();
        include_returning_projectile_models(&mut variants, &returning_items);
        assert_eq!(variants.get("infinity_trident_mk1"), Some(&2));
        assert_eq!(variants.get("infinity_trident_mk2"), Some(&2));
    }

    #[test]
    fn paired_mode_item_models_use_both_dynamic_tooltip_variants() {
        assert_eq!(mode_model_variant_count(&mode_plan("dawn_of_eternity", Some(2), 2)), 2);
    }
}
