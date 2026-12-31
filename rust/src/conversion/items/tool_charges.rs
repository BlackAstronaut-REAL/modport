//! Reconstructs crystal-charged mining tools from registered item/block conventions.
//!
//! A charging-table block, a pickaxe-class item, and Reactive Crystal items define
//! a reusable material-charge system. Ore and chunk identifiers are paired by
//! material path rather than by a Lost Infinity-specific lookup table.

use serde::Serialize;
use std::collections::BTreeSet;

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct NativeToolChargeMaterial {
    pub material: String,
    pub crystal_registry_name: String,
    pub ore_registry_name: Option<String>,
    pub ore_chunk_registry_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct NativeToolChargePlan {
    pub tool_registry_name: String,
    pub station_registry_names: Vec<String>,
    pub charges_per_crystal: u32,
    pub maximum_charges_per_material: u32,
    /// Legacy depleted placeholder that random-ticks back into one of the Starforge ores.
    pub depleted_ore_registry_name: Option<String>,
    /// Registered ore block IDs eligible for random replenishment.
    pub replenishment_ore_registry_names: Vec<String>,
    pub materials: Vec<NativeToolChargeMaterial>,
}

#[derive(Debug, Clone)]
pub struct NativeToolChargeItemInput {
    pub registry_name: String,
    pub class_name: String,
}

#[derive(Debug, Clone)]
pub struct NativeToolChargeBlockInput {
    pub registry_name: String,
    pub class_name: String,
    pub source_text: String,
}

fn registry_path(value: &str) -> &str {
    value.rsplit_once(':').map(|(_, path)| path).unwrap_or(value)
}

fn compact(value: &str) -> String {
    value.chars()
        .filter(|character| character.is_ascii_alphanumeric())
        .map(|character| character.to_ascii_lowercase())
        .collect()
}

fn simple_class_name(value: &str) -> &str {
    value.rsplit(['.', '/']).next().unwrap_or(value)
}

fn is_charging_station(block: &NativeToolChargeBlockInput) -> bool {
    let registry = compact(registry_path(&block.registry_name));
    let class = compact(simple_class_name(&block.class_name));
    registry.contains("chargingtable")
        || registry.contains("chargingstation")
        || class.contains("chargingtable")
        || class.contains("chargingstation")
        || class.contains("pickaxecharger")
}

fn item_is_pickaxe(item: &NativeToolChargeItemInput) -> bool {
    compact(registry_path(&item.registry_name)).contains("pickaxe")
        || compact(simple_class_name(&item.class_name)).contains("pickaxe")
}

fn source_references_item(source: &str, item: &NativeToolChargeItemInput) -> bool {
    let source = compact(source);
    let path = compact(registry_path(&item.registry_name));
    let class = compact(simple_class_name(&item.class_name));
    let class_without_item = class.strip_prefix("item").unwrap_or(&class);
    (!path.is_empty() && source.contains(&path))
        || (!class.is_empty() && source.contains(&class))
        || (!class_without_item.is_empty() && source.contains(class_without_item))
}

/// Find a registered pickaxe associated with a charging table and pair
/// Reactive Crystal items with matching ore and ore-chunk items. Materials
/// without an ore remain chargeable, so the plan can preserve the complete
/// crystal set even when some ore content is absent from the supplied input.
pub fn discover_native_tool_charge_systems(
    items: &[NativeToolChargeItemInput],
    blocks: &[NativeToolChargeBlockInput],
) -> Vec<NativeToolChargePlan> {
    let stations = blocks.iter().filter(|block| is_charging_station(block)).collect::<Vec<_>>();
    if stations.is_empty() {
        return Vec::new();
    }

    let station_source = stations.iter()
        .map(|station| station.source_text.as_str())
        .filter(|source| !source.trim().is_empty())
        .collect::<Vec<_>>()
        .join("\n");

    let mut candidates = items.iter().filter(|item| item_is_pickaxe(item)).collect::<Vec<_>>();
    candidates.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));

    let referenced = candidates.iter().copied()
        .filter(|item| !station_source.is_empty() && source_references_item(&station_source, item))
        .collect::<Vec<_>>();
    let is_forgefire_pickaxe = |item: &&NativeToolChargeItemInput| {
        compact(registry_path(&item.registry_name)).contains("forgefirepickaxe")
            || compact(simple_class_name(&item.class_name)).contains("forgefirepickaxe")
    };
    let tool = referenced.iter().find(|item| is_forgefire_pickaxe(item)).copied()
        .or_else(|| referenced.first().copied())
        .or_else(|| candidates.iter().copied().find(|item| {
            compact(registry_path(&item.registry_name)).contains("forgefirepickaxe")
                || compact(simple_class_name(&item.class_name)).contains("forgefirepickaxe")
        }))
        .or_else(|| (candidates.len() == 1).then(|| candidates[0]));

    let Some(tool) = tool else {
        return Vec::new();
    };

    let block_paths = blocks.iter()
        .map(|block| registry_path(&block.registry_name).to_owned())
        .collect::<BTreeSet<_>>();
    let item_paths = items.iter()
        .map(|item| registry_path(&item.registry_name).to_owned())
        .collect::<BTreeSet<_>>();

    let mut materials = items.iter().filter_map(|item| {
        let path = registry_path(&item.registry_name);
        let material = path.strip_prefix("reactive_crystal_")?;
        if material.is_empty() {
            return None;
        }
        let ore_path = format!("{material}_ore");
        let chunk_path = material.to_owned();
        Some(NativeToolChargeMaterial {
            material: material.to_owned(),
            crystal_registry_name: path.to_owned(),
            ore_registry_name: block_paths.contains(&ore_path).then_some(ore_path),
            ore_chunk_registry_name: item_paths.contains(&chunk_path).then_some(chunk_path),
        })
    }).collect::<Vec<_>>();

    materials.sort_by(|left, right| left.material.cmp(&right.material));
    materials.dedup_by(|left, right| left.material == right.material);
    // Crystal charging is independent of the optional ore-drop/replenishment
    // integration. A renamed or absent ore/chunk must not disable per-material
    // charge storage at the charging table.
    if materials.is_empty() {
        return Vec::new();
    }

    let replenishment_ore_registry_names = materials.iter()
        .filter_map(|material| {
            (material.ore_registry_name.is_some() && material.ore_chunk_registry_name.is_some())
                .then(|| material.ore_registry_name.clone())
                .flatten()
        })
        .collect::<Vec<_>>();
    let depleted_ore_registry_name = blocks.iter().find_map(|block| {
        let path = compact(registry_path(&block.registry_name));
        let class = compact(simple_class_name(&block.class_name));
        ((path == "depletedore" || (path.contains("depletedore") && class.contains("starforgeore"))))
            .then(|| registry_path(&block.registry_name).to_owned())
    });
    let depleted_ore_registry_name = if replenishment_ore_registry_names.is_empty() {
        None
    } else {
        depleted_ore_registry_name
    };

    let mut station_registry_names = stations.iter()
        .map(|station| registry_path(&station.registry_name).to_owned())
        .collect::<Vec<_>>();
    station_registry_names.sort();
    station_registry_names.dedup();

    vec![NativeToolChargePlan {
        tool_registry_name: registry_path(&tool.registry_name).to_owned(),
        station_registry_names,
        charges_per_crystal: 25,
        maximum_charges_per_material: 250,
        depleted_ore_registry_name,
        replenishment_ore_registry_names,
        materials,
    }]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lis_items() -> Vec<NativeToolChargeItemInput> {
        vec![
            NativeToolChargeItemInput { registry_name: "lostinfinity:forgefirepickaxe".into(), class_name: "ItemForgefirePickaxe".into() },
            NativeToolChargeItemInput { registry_name: "lostinfinity:celestial_miners_pickaxe".into(), class_name: "ItemCelestialMinersPickaxe".into() },
            NativeToolChargeItemInput { registry_name: "lostinfinity:reactive_crystal_emberium".into(), class_name: "ItemReactiveCrystal".into() },
            NativeToolChargeItemInput { registry_name: "lostinfinity:reactive_crystal_xerovium".into(), class_name: "ItemReactiveCrystal".into() },
            NativeToolChargeItemInput { registry_name: "lostinfinity:emberium".into(), class_name: "ItemEmberium".into() },
        ]
    }

    #[test]
    fn discovers_crystal_charges_and_matching_ore_chunk_without_mod_specific_tables() {
        let items = lis_items();
        let blocks = vec![
            NativeToolChargeBlockInput {
                registry_name: "lostinfinity:pickchargingtable".into(),
                class_name: "BlockPickaxeChargingTable".into(),
                source_text: "ItemStack pickaxe = new ItemStack(ItemInit.forgeFirePickaxe);".into(),
            },
            NativeToolChargeBlockInput { registry_name: "lostinfinity:emberium_ore".into(), class_name: "BlockStarforgeOre".into(), source_text: String::new() },
            NativeToolChargeBlockInput { registry_name: "lostinfinity:depleted_ore".into(), class_name: "BlockStarforgeOre".into(), source_text: "new BlockStarforgeOre(\"depleted_ore\", true)".into() },
        ];
        let plans = discover_native_tool_charge_systems(&items, &blocks);
        assert_eq!(plans.len(), 1);
        let plan = &plans[0];
        assert_eq!(plan.tool_registry_name, "forgefirepickaxe");
        assert_eq!(plan.station_registry_names, vec!["pickchargingtable"]);
        assert_eq!(plan.charges_per_crystal, 25);
        assert_eq!(plan.maximum_charges_per_material, 250);
        assert_eq!(plan.depleted_ore_registry_name.as_deref(), Some("depleted_ore"));
        assert_eq!(plan.replenishment_ore_registry_names, vec!["emberium_ore"]);
        assert_eq!(plan.materials.len(), 2);
        let emberium = plan.materials.iter().find(|material| material.material == "emberium").unwrap();
        assert_eq!(emberium.ore_registry_name.as_deref(), Some("emberium_ore"));
        assert_eq!(emberium.ore_chunk_registry_name.as_deref(), Some("emberium"));
        let xerovium = plan.materials.iter().find(|material| material.material == "xerovium").unwrap();
        assert!(xerovium.ore_registry_name.is_none());
        assert!(xerovium.ore_chunk_registry_name.is_none());
    }

    #[test]
    fn charge_storage_is_discovered_even_when_no_matching_ore_chunk_is_registered() {
        let items = vec![
            NativeToolChargeItemInput {
                registry_name: "lostinfinity:forgefirepickaxe".into(),
                class_name: "ItemForgefirePickaxe".into(),
            },
            NativeToolChargeItemInput {
                registry_name: "lostinfinity:reactive_crystal_emberium".into(),
                class_name: "ItemReactiveCrystal".into(),
            },
        ];
        let blocks = vec![NativeToolChargeBlockInput {
            registry_name: "lostinfinity:pickchargingtable".into(),
            class_name: "BlockPickaxeChargingTable".into(),
            source_text: "new ItemStack(ItemInit.forgeFirePickaxe);".into(),
        }];
        let plans = discover_native_tool_charge_systems(&items, &blocks);
        assert_eq!(plans.len(), 1);
        assert_eq!(plans[0].tool_registry_name, "forgefirepickaxe");
        assert_eq!(plans[0].materials.len(), 1);
        assert_eq!(plans[0].materials[0].material, "emberium");
        assert!(plans[0].materials[0].ore_registry_name.is_none());
        assert!(plans[0].materials[0].ore_chunk_registry_name.is_none());
        assert!(plans[0].replenishment_ore_registry_names.is_empty());
        assert!(plans[0].depleted_ore_registry_name.is_none());
    }


    #[test]
    fn discovers_all_twelve_registered_forgefire_reactive_crystals() {
        let materials = [
            "emberium", "hextorium", "crystonium", "astrallium",
            "kylaxium", "vellorium", "incadium", "noxerium",
            "olysium", "detherium", "xerovium", "phytrosium",
        ];
        let mut items = vec![NativeToolChargeItemInput {
            registry_name: "lostinfinity:forgefirepickaxe".into(),
            class_name: "ItemForgefirePickaxe".into(),
        }];
        items.extend(materials.iter().map(|material| NativeToolChargeItemInput {
            registry_name: format!("lostinfinity:reactive_crystal_{material}"),
            class_name: "ItemBasic".into(),
        }));
        let blocks = vec![NativeToolChargeBlockInput {
            registry_name: "lostinfinity:pickchargingtable".into(),
            class_name: "BlockPickaxeChargingTable".into(),
            source_text: "new ItemStack(ItemInit.forgeFirePickaxe); ItemInit.getValidPickChargingCrystals();".into(),
        }];

        let plans = discover_native_tool_charge_systems(&items, &blocks);
        assert_eq!(plans.len(), 1);
        let plan = &plans[0];
        assert_eq!(plan.tool_registry_name, "forgefirepickaxe");
        assert_eq!(plan.materials.len(), 12);
        assert_eq!(plan.charges_per_crystal, 25);
        assert_eq!(plan.maximum_charges_per_material, 250);
        assert_eq!(
            plan.materials.iter().map(|material| material.material.as_str()).collect::<BTreeSet<_>>(),
            materials.into_iter().collect::<BTreeSet<_>>()
        );
        assert!(plan.materials.iter().all(|material|
            material.ore_registry_name.is_none() && material.ore_chunk_registry_name.is_none()
        ));
    }

    #[test]
    fn charging_table_reference_wins_over_other_pickaxe_candidates() {
        let mut items = lis_items();
        items.push(NativeToolChargeItemInput {
            registry_name: "lostinfinity:crystal_pickaxe".into(),
            class_name: "ItemCrystalPickaxe".into(),
        });
        let blocks = vec![
            NativeToolChargeBlockInput {
                registry_name: "lostinfinity:pickchargingtable".into(),
                class_name: "BlockPickaxeChargingTable".into(),
                source_text: "new ItemStack(ItemInit.crystalPickaxe); new ItemStack(ItemInit.forgeFirePickaxe);".into(),
            },
            NativeToolChargeBlockInput { registry_name: "lostinfinity:emberium_ore".into(), class_name: "BlockEmberiumOre".into(), source_text: String::new() },
        ];
        let plans = discover_native_tool_charge_systems(&items, &blocks);
        assert_eq!(plans[0].tool_registry_name, "forgefirepickaxe");
    }
}
