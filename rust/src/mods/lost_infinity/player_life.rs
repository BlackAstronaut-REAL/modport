//! Generic player-life, armor-set passive, and item/entity binding recovery.

use std::collections::BTreeSet;

#[derive(Debug, Clone, Default)]
pub struct NativePlayerLifePlan {
    pub life_vessel_item: Option<String>,
    pub puppet_master_item: Option<String>,
    pub pickle_item: Option<String>,
    pub blightcyst_piece_ids: Vec<String>,
    pub bionic_veggitron_piece_ids: Vec<String>,
    pub pickle_man_entity: Option<String>,
}

fn path_id(value: &str) -> &str {
    value.rsplit(':').next().unwrap_or(value)
}

fn is_armor_piece_id(value: &str, set_name: &str) -> bool {
    let lower = value.to_ascii_lowercase();
    lower.contains(set_name)
        && ["helmet", "helm", "head", "chest", "body", "plate", "leggings", "boots"]
            .iter()
            .any(|part| lower.contains(part))
}

/// Recover item/entity bindings from registration IDs and discovered armor-set records.
pub fn discover_player_life_plan(
    item_registry_names: &[String],
    armor_sets: &[(String, Vec<String>)],
    entity_registry_names: &[String],
) -> NativePlayerLifePlan {
    let life_vessel_item = item_registry_names.iter()
        .find(|id| {
            let lower = path_id(id).to_ascii_lowercase();
            lower == "lifevessel" || lower == "life_vessel"
        })
        .cloned();
    let puppet_master_item = item_registry_names.iter()
        .find(|id| matches!(path_id(id).to_ascii_lowercase().as_str(), "puppet_master" | "puppetmaster"))
        .cloned();
    let pickle_item = item_registry_names.iter()
        .find(|id| path_id(id).eq_ignore_ascii_case("pickle"))
        .cloned();

    let mut blightcyst = BTreeSet::new();
    let mut bionic = BTreeSet::new();
    for (prefix, pieces) in armor_sets {
        let lower = prefix.to_ascii_lowercase();
        if lower.contains("blightcyst") && !lower.contains("prime") {
            blightcyst.extend(pieces.iter().cloned());
        }
        if lower.contains("bionic") && lower.contains("veggitron") {
            bionic.extend(pieces.iter().cloned());
        }
    }
    for id in item_registry_names {
        let lower = path_id(id).to_ascii_lowercase();
        if !lower.contains("prime") && is_armor_piece_id(id, "blightcyst") {
            blightcyst.insert(id.clone());
        }
        if is_armor_piece_id(id, "bionicveggitron") || is_armor_piece_id(id, "bionic_veggitron") {
            bionic.insert(id.clone());
        }
    }

    let pickle_man_entity = entity_registry_names.iter()
        .find(|id| {
            let lower = path_id(id).to_ascii_lowercase();
            lower.contains("pickleman") || lower.contains("pickle_man")
        })
        .cloned();

    NativePlayerLifePlan {
        life_vessel_item,
        puppet_master_item,
        pickle_item,
        blightcyst_piece_ids: blightcyst.into_iter().collect(),
        bionic_veggitron_piece_ids: bionic.into_iter().collect(),
        pickle_man_entity,
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discovers_life_vessel_armor_sets_and_pickle_man_by_registry_ids() {
        let items = vec![
            "lostinfinity:lifevessel".to_owned(),
            "lostinfinity:puppet_master".to_owned(),
            "lostinfinity:pickle".to_owned(),
            "lostinfinity:blightcyst_helmet".to_owned(),
            "lostinfinity:blightcyst_chestplate".to_owned(),
            "lostinfinity:bionicveggitron_helmet".to_owned(),
        ];
        let armor_sets = vec![
            ("Blightcyst".to_owned(), vec![
                "lostinfinity:blightcyst_leggings".to_owned(),
                "lostinfinity:blightcyst_boots".to_owned(),
            ]),
            ("BionicVeggitron".to_owned(), vec![
                "lostinfinity:bionicveggitron_chestplate".to_owned(),
                "lostinfinity:bionicveggitron_leggings".to_owned(),
                "lostinfinity:bionicveggitron_boots".to_owned(),
            ]),
        ];
        let entities = vec!["lostinfinity:pickle_man".to_owned()];
        let plan = discover_player_life_plan(&items, &armor_sets, &entities);
        assert_eq!(plan.life_vessel_item.as_deref(), Some("lostinfinity:lifevessel"));
        assert_eq!(plan.puppet_master_item.as_deref(), Some("lostinfinity:puppet_master"));
        assert_eq!(plan.pickle_item.as_deref(), Some("lostinfinity:pickle"));
        assert_eq!(plan.blightcyst_piece_ids.len(), 4);
        assert_eq!(plan.bionic_veggitron_piece_ids.len(), 4);
        assert_eq!(plan.pickle_man_entity.as_deref(), Some("lostinfinity:pickle_man"));
    }


}
