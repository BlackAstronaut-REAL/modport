//! Source-backed registry discovery for Lost Infinity's Cthulhu encounter.
//!
//! Cthulhu is not an arena-token boss: the original encounter is initialized by
//! the four-part Inter-dimensional Rift Generator and consumes Eterno Cells.

use serde::Serialize;
use crate::discovery::mod_graph::{EntityMetadata, ModGraph};

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct NativeCthulhuBossPlan {
    pub entity_registry_name: String,
    pub spawner_block_registry_name: Option<String>,
    pub fuel_item_registry_name: Option<String>,
    pub spawner_tile_entity_class: Option<String>,
    pub turret_registry_name: Option<String>,
    pub cloud_registry_name: Option<String>,
    pub tentacle_registry_name: Option<String>,
    pub persistent_tentacle_registry_name: Option<String>,
    pub beam_registry_name: Option<String>,
    pub black_hole_registry_name: Option<String>,
    pub rift_registry_name: Option<String>,
    pub healing_orb_registry_name: Option<String>,
    pub statue_registry_name: Option<String>,
    pub death_fx_registry_name: Option<String>,
    pub missile_registry_name: Option<String>,
    pub meteor_registry_name: Option<String>,
    pub turret_bullet_registry_name: Option<String>,
    pub spear_entity_registry_name: Option<String>,
    pub spear_item_registry_name: Option<String>,
    pub sword_balance_item_registry_name: Option<String>,
    pub sword_war_item_registry_name: Option<String>,
    pub sword_peace_item_registry_name: Option<String>,
    pub sword_uncertainty_item_registry_name: Option<String>,
    pub protected_effect_registry_name: Option<String>,
}

fn simple_name(value: &str) -> &str {
    value.rsplit(['.', '/', '$']).next().unwrap_or(value)
}

fn resource_path(value: &str) -> &str {
    value.rsplit_once(':').map(|(_, path)| path).unwrap_or(value)
}

fn target_id(value: &str, target_mod_id: &str) -> String {
    let (namespace, path) = value.split_once(':').unwrap_or((target_mod_id, value));
    if namespace == "minecraft" {
        value.to_owned()
    } else {
        format!("{target_mod_id}:{path}")
    }
}

fn field_id(graph: &ModGraph, path: &str, target_mod_id: &str) -> Option<String> {
    graph.field_registry.values()
        .find(|value| resource_path(value) == path)
        .map(|value| target_id(value, target_mod_id))
}

fn entity_id(entities: &[EntityMetadata], class: &str, target_mod_id: &str) -> Option<String> {
    entities.iter()
        .find(|entity| simple_name(&entity.class_name) == class)
        .map(|entity| target_id(&entity.registry_name, target_mod_id))
}

fn class_exists(graph: &ModGraph, class: &str) -> bool {
    graph.java_files.keys().chain(graph.class_files.keys())
        .any(|name| simple_name(name) == class)
}

/// Recognize Cthulhu only when its main entity is actually registered. Every
/// supporting minion/item remains optional so partial source or compiled imports
/// still get a usable boss encounter without invented registry entries.
pub fn discover_cthulhu_boss_plan(
    graph: &ModGraph,
    entities: &[EntityMetadata],
    target_mod_id: &str,
) -> Option<NativeCthulhuBossPlan> {
    let entity_registry_name = entity_id(entities, "EntityCthulhu", target_mod_id)?;
    let spawner_tile_entity_class = class_exists(graph, "TileEntityCthulhuSpawner")
        .then(|| "TileEntityCthulhuSpawner".to_owned());

    Some(NativeCthulhuBossPlan {
        entity_registry_name,
        spawner_block_registry_name: field_id(graph, "cthulhu_spawner", target_mod_id),
        fuel_item_registry_name: field_id(graph, "eterno_cell", target_mod_id),
        spawner_tile_entity_class,
        turret_registry_name: entity_id(entities, "EntityCthulhuTurret", target_mod_id),
        cloud_registry_name: entity_id(entities, "EntityCthulhuCloud", target_mod_id),
        tentacle_registry_name: entity_id(entities, "EntityCthulhuTentacle", target_mod_id),
        persistent_tentacle_registry_name: entity_id(entities, "EntityCthulhuTentaclePersist", target_mod_id),
        beam_registry_name: entity_id(entities, "EntityCthulhuBeam", target_mod_id),
        black_hole_registry_name: entity_id(entities, "EntityCthulhuBlackHole", target_mod_id),
        rift_registry_name: entity_id(entities, "EntityCthulhuRift", target_mod_id),
        healing_orb_registry_name: entity_id(entities, "EntityCthulhuHealingOrb", target_mod_id),
        statue_registry_name: entity_id(entities, "EntityCelestialStatue", target_mod_id),
        death_fx_registry_name: entity_id(entities, "EntityCthulhuDeathFX", target_mod_id),
        missile_registry_name: entity_id(entities, "EntityCthulhuMissile", target_mod_id),
        meteor_registry_name: entity_id(entities, "EntityCthulhuMeteor", target_mod_id),
        turret_bullet_registry_name: entity_id(entities, "EntityCthulhuTurretBullet", target_mod_id),
        spear_entity_registry_name: entity_id(entities, "EntityCthulhuSpear", target_mod_id),
        spear_item_registry_name: field_id(graph, "cthulhu_spear", target_mod_id),
        sword_balance_item_registry_name: field_id(graph, "cthulhu_sword_of_balance", target_mod_id),
        sword_war_item_registry_name: field_id(graph, "cthulhu_sword_of_war", target_mod_id),
        sword_peace_item_registry_name: field_id(graph, "cthulhu_sword_of_peace", target_mod_id),
        sword_uncertainty_item_registry_name: field_id(graph, "cthulhu_sword_of_uncertainty", target_mod_id),
        protected_effect_registry_name: field_id(graph, "protected", target_mod_id),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::discovery::mod_graph::ModGraph;
    use std::collections::BTreeMap;
    use std::path::PathBuf;

    fn entity(class: &str, id: &str) -> EntityMetadata {
        EntityMetadata {
            class_name: class.to_owned(),
            display_name: class.to_owned(),
            registry_name: id.to_owned(),
            superclass: String::new(),
            width: 1.0,
            height: 1.0,
            health: 20.0,
            movement_speed: 0.25,
            attack_damage: 2.0,
            armor: 0.0,
            follow_range: 16.0,
            xp: 0,
            fire_immune: false,
            water_mob: false,
            flying_mob: false,
            ai_classes: Vec::new(),
            warnings: Vec::new(),
            behavior: Default::default(),
        }
    }

    #[test]
    fn discovers_cthulhu_and_remaps_the_spawner_fuel_weapons_and_minions() {
        let graph = ModGraph {
            root: PathBuf::new(),
            source_roots: Vec::new(),
            class_files: BTreeMap::new(),
            java_files: BTreeMap::from([(
                "xol.lostinfinity.block.tileentity.TileEntityCthulhuSpawner".to_owned(),
                PathBuf::new(),
            )]),
            registrations: Vec::new(),
            entities: BTreeMap::new(),
            registry_names: BTreeMap::new(),
            field_registry: BTreeMap::from([
                ("cthulhuSpawner".to_owned(), "lostinfinity:cthulhu_spawner".to_owned()),
                ("eternoCell".to_owned(), "lostinfinity:eterno_cell".to_owned()),
                ("cthulhuSpear".to_owned(), "lostinfinity:cthulhu_spear".to_owned()),
                ("cthulhuSwordBalance".to_owned(), "lostinfinity:cthulhu_sword_of_balance".to_owned()),
                ("cthulhuSwordWar".to_owned(), "lostinfinity:cthulhu_sword_of_war".to_owned()),
                ("cthulhuSwordPeace".to_owned(), "lostinfinity:cthulhu_sword_of_peace".to_owned()),
                ("cthulhuSwordUncertainty".to_owned(), "lostinfinity:cthulhu_sword_of_uncertainty".to_owned()),
            ]),
            egg_colors: BTreeMap::new(),
            warnings: Vec::new(),
        };
        let entities = vec![
            entity("EntityCthulhu", "lostinfinity:cthulhu"),
            entity("EntityCthulhuTurret", "lostinfinity:cthulhu_turret"),
            entity("EntityCthulhuMissile", "lostinfinity:cthulhu_missile"),
            entity("EntityCthulhuMeteor", "lostinfinity:cthulhu_meteor"),
            entity("EntityCelestialStatue", "lostinfinity:celestial_statue"),
        ];
        let plan = discover_cthulhu_boss_plan(&graph, &entities, "lis")
            .expect("registered Cthulhu should be recognized");
        assert_eq!(plan.entity_registry_name, "lis:cthulhu");
        assert_eq!(plan.spawner_block_registry_name.as_deref(), Some("lis:cthulhu_spawner"));
        assert_eq!(plan.fuel_item_registry_name.as_deref(), Some("lis:eterno_cell"));
        assert_eq!(plan.spawner_tile_entity_class.as_deref(), Some("TileEntityCthulhuSpawner"));
        assert_eq!(plan.turret_registry_name.as_deref(), Some("lis:cthulhu_turret"));
        assert_eq!(plan.missile_registry_name.as_deref(), Some("lis:cthulhu_missile"));
        assert_eq!(plan.sword_balance_item_registry_name.as_deref(), Some("lis:cthulhu_sword_of_balance"));
        assert_eq!(plan.sword_uncertainty_item_registry_name.as_deref(), Some("lis:cthulhu_sword_of_uncertainty"));
    }

    #[test]
    fn does_not_invent_a_boss_for_imports_without_the_registered_entity() {
        let graph = ModGraph {
            root: PathBuf::new(),
            source_roots: Vec::new(),
            class_files: BTreeMap::new(),
            java_files: BTreeMap::new(),
            registrations: Vec::new(),
            entities: BTreeMap::new(),
            registry_names: BTreeMap::new(),
            field_registry: BTreeMap::new(),
            egg_colors: BTreeMap::new(),
            warnings: Vec::new(),
        };
        assert!(discover_cthulhu_boss_plan(&graph, &[], "lis").is_none());
    }
}
