//! NeoForge 1.21.1 creative-tab membership recovery.
//!
//! This translates recovered legacy/custom creative-tab membership into
//! generated target item fields. Java source generation remains in creative_emit.

use super::*;

fn creative_mode_tab_key(legacy_tab: &str) -> &'static str {
    match legacy_tab {
        "BUILDING_BLOCKS" => "BUILDING_BLOCKS",
        "DECORATIONS" => "NATURAL_BLOCKS",
        "REDSTONE" => "REDSTONE_BLOCKS",
        "TRANSPORTATION" => "FUNCTIONAL_BLOCKS",
        "TOOLS" => "TOOLS_AND_UTILITIES",
        "COMBAT" => "COMBAT",
        "FOOD" => "FOOD_AND_DRINKS",
        "SPAWN_EGGS" => "SPAWN_EGGS",
        "OP_BLOCKS" => "OP_BLOCKS",
        // Modern Minecraft no longer has the old Misc / Materials / Brewing
        // tabs. Ingredients is the closest built-in home for those entries.
        "MISC" | "MATERIALS" | "BREWING" => "INGREDIENTS",
        _ => "INGREDIENTS",
    }
}

fn add_creative_tab_assignment(
    assignments: &mut BTreeMap<String, BTreeSet<String>>,
    catalog: &CreativeTabCatalog,
    class_name: &str,
    source_text: &str,
    fallback_tab: &str,
    item_field: String,
) {
    if let Some(custom_tab) = catalog.resolve_custom(class_name, source_text) {
        assignments.entry(format!("CUSTOM::{custom_tab}"))
            .or_default()
            .insert(item_field);
        return;
    }
    let legacy_tab = catalog.resolve(class_name, source_text)
        .unwrap_or_else(|| fallback_tab.to_owned());
    assignments.entry(creative_mode_tab_key(&legacy_tab).to_owned())
        .or_default()
        .insert(item_field);
}

pub(super) fn native_creative_tab_assignments(
    catalog: &CreativeTabCatalog,
    items: &[ItemRecord],
    tools: &[ToolRecord],
    blocks: &[BlockRecord],
    armors: &[ArmorSetRecord],
    equipment: &[EquipmentSource],
    block_sources: &[BlockSource],
    source_registry_fields: &BTreeMap<String, BTreeSet<String>>,
) -> BTreeMap<String, BTreeSet<String>> {
    let mut assignments = BTreeMap::<String, BTreeSet<String>>::new();

    for item in items {
        let fallback = if item.food.is_some() { "FOOD" } else { "MISC" };
        add_creative_tab_assignment(
            &mut assignments, catalog, &item.class_name, &item.source_text, fallback,
            java_field_name(&item.id, "ITEM"),
        );
    }
    for tool in tools {
        let source_text = equipment.iter()
            .find(|source| source.class_name == tool.class_name)
            .map(|source| source.source_text.as_str())
            .unwrap_or("");
        let fallback = if matches!(tool.kind.as_str(), "Sword" | "Axe" | "Bow") {
            "COMBAT"
        } else {
            "TOOLS"
        };
        add_creative_tab_assignment(
            &mut assignments, catalog, &tool.class_name, source_text, fallback,
            java_field_name(&tool.id, "ITEM"),
        );
    }
    for block in blocks.iter().filter(|block| super::cake_block::placing_item_id(block).is_none()) {
        let source_text = block_sources.iter()
            .find(|source| source.class_name == block.class_name)
            .map(|source| source.source_text.as_str())
            .unwrap_or("");
        add_creative_tab_assignment(
            &mut assignments, catalog, &block.class_name, source_text, "BUILDING_BLOCKS",
            java_field_name(&block.id, "BLOCK_ITEM"),
        );
    }
    for armor in armors {
        for piece in &armor.pieces {
            let source_text = equipment.iter()
                .find(|source| source.class_name == piece.class_name)
                .map(|source| source.source_text.as_str())
                .unwrap_or("");
            add_creative_tab_assignment(
                &mut assignments, catalog, &piece.class_name, source_text, "COMBAT",
                java_field_name(&piece.id, "ARMOR"),
            );
        }
    }

    // Modern NeoForge tabs own their item lists inside displayItems(). Convert
    // those source holder fields back into the generated ModItems fields.
    let mut generated_fields_by_registry = BTreeMap::<String, BTreeSet<String>>::new();
    for item in items {
        generated_fields_by_registry.entry(item.id.clone()).or_default()
            .insert(java_field_name(&item.id, "ITEM"));
    }
    for tool in tools {
        generated_fields_by_registry.entry(tool.id.clone()).or_default()
            .insert(java_field_name(&tool.id, "ITEM"));
    }
    for block in blocks.iter().filter(|block| super::cake_block::placing_item_id(block).is_none()) {
        generated_fields_by_registry.entry(block.id.clone()).or_default()
            .insert(java_field_name(&block.id, "BLOCK_ITEM"));
    }
    for armor in armors {
        for piece in &armor.pieces {
            generated_fields_by_registry.entry(piece.id.clone()).or_default()
                .insert(java_field_name(&piece.id, "ARMOR"));
        }
    }

    let mut explicitly_custom_items = BTreeSet::<String>::new();
    for (tab, source_fields) in &catalog.custom_item_fields {
        let target = assignments.entry(format!("CUSTOM::{tab}")).or_default();
        for source_field in source_fields {
            let Some(registries) = source_registry_fields.get(source_field) else { continue };
            for registry in registries {
                if let Some(generated_fields) = generated_fields_by_registry.get(registry) {
                    for field in generated_fields {
                        target.insert(field.clone());
                        explicitly_custom_items.insert(field.clone());
                    }
                }
            }
        }
    }
    // An explicit displayItems list is authoritative for that content. Do not
    // duplicate the same generated item into a guessed vanilla fallback tab.
    for (tab, fields) in &mut assignments {
        if !tab.starts_with("CUSTOM::") {
            fields.retain(|field| !explicitly_custom_items.contains(field));
        }
    }
    assignments.retain(|_, fields| !fields.is_empty());
    assignments
}
pub(super) struct CreativeTabRecoveryStage {
    pub(super) catalog: CreativeTabCatalog,
    pub(super) assignments: BTreeMap<String, BTreeSet<String>>,
}

pub(super) fn discover_creative_tabs(
    roots: &[PathBuf],
    items: &[ItemRecord],
    tools: &[ToolRecord],
    blocks: &[BlockRecord],
    armors: &[ArmorSetRecord],
    equipment: &[EquipmentSource],
    block_sources: &[BlockSource],
    source_registry_fields: &BTreeMap<String, BTreeSet<String>>,
    warnings: &mut Vec<String>,
) -> CreativeTabRecoveryStage {
    let catalog = CreativeTabCatalog::load(roots);
    let assignments = native_creative_tab_assignments(
        &catalog, items, tools, blocks, armors, equipment, block_sources, source_registry_fields
    );
    if !assignments.is_empty() {
        warnings.push(format!(
            "Assigned {} generated item(s) to recovered legacy/modern vanilla and custom creative tabs.",
            assignments.values().map(BTreeSet::len).sum::<usize>()
        ));
    }
    CreativeTabRecoveryStage { catalog, assignments }
}
