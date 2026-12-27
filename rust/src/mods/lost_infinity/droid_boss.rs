//! Recovery and runtime plan for Lost Infinity's multi-form Droid Boss encounter.
use serde::Serialize;
use std::fs;
use std::path::Path;

use crate::bytecode::{decode_instructions, ClassFile, ConstantPoolEntry};
use crate::discovery::mod_graph::{EntityMetadata, ModGraph};

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct NativeDroidBossPlan {
    pub entity_registry_name: String,
    pub form_nbt_key: String,
    pub clone_form: i8,
    pub clone_positions: Vec<[f64; 3]>,
    pub arena_min: [i32; 3],
    pub arena_max: [i32; 3],
    pub first_form_message: String,
    pub final_form_message: String,
    pub urogo_registry_name: Option<String>,
    pub urogo_position: [f64; 3],
}

const CLONE_POSITIONS: [[f64; 3]; 12] = [
    [10.0, 61.2, -79.0],
    [10.0, 61.2, -87.0],
    [10.0, 61.2, -94.0],
    [10.0, 61.2, -102.0],
    [41.0, 61.2, -79.0],
    [41.0, 61.2, -87.0],
    [41.0, 61.2, -94.0],
    [41.0, 61.2, -102.0],
    [34.0, 61.2, -79.0],
    [34.0, 61.2, -102.0],
    [17.0, 61.2, -79.0],
    [17.0, 61.2, -102.0],
];

fn simple_name(name: &str) -> &str {
    name.rsplit(['/', '.', '$']).next().unwrap_or(name)
}

fn has_utf8(class: &ClassFile, expected: &str) -> bool {
    class.constant_pool.iter().any(|entry| {
        matches!(entry, Some(ConstantPoolEntry::Utf8(value)) if value == expected)
    })
}

fn has_utf8_fragment(class: &ClassFile, expected: &str) -> bool {
    class.constant_pool.iter().any(|entry| {
        matches!(entry, Some(ConstantPoolEntry::Utf8(value)) if value.contains(expected))
    })
}

fn has_double(class: &ClassFile, expected: f64) -> bool {
    class.constant_pool.iter().any(|entry| {
        matches!(entry, Some(ConstantPoolEntry::Double(value)) if (*value - expected).abs() < 1.0e-8)
    })
}

fn invocation_count_for_owner(
    class: &ClassFile,
    code: &[u8],
    expected_owner: &str,
    expected_names: &[&str],
) -> Option<usize> {
    let instructions = decode_instructions(code).ok()?;
    Some(instructions.iter().filter(|instruction| {
        if !(0xb6..=0xb9).contains(&instruction.opcode) {
            return false;
        }
        let Some(bytes) = instruction.operands.get(0..2) else {
            return false;
        };
        let index = u16::from_be_bytes([bytes[0], bytes[1]]);
        class.member_reference(index).is_some_and(|(owner, name, _)| {
            simple_name(&owner) == expected_owner
                && expected_names.iter().any(|expected| name == *expected)
        })
    }).count())
}

fn constructed_class_count(class: &ClassFile, code: &[u8], expected: &str) -> Option<usize> {
    let instructions = decode_instructions(code).ok()?;
    Some(instructions.iter().filter(|instruction| {
        if instruction.opcode != 0xbb || instruction.operands.len() < 2 {
            return false;
        }
        let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
        class.class_name(index).is_some_and(|name| simple_name(name) == expected)
    }).count())
}

fn registry_for(
    name: &str,
    graph: &ModGraph,
    entities: &[EntityMetadata],
) -> Option<String> {
    graph.registry_names.iter()
        .find(|entry| simple_name(&entry.0) == name)
        .map(|entry| entry.1.clone())
        .or_else(|| entities.iter()
            .find(|entity| simple_name(&entity.class_name) == name)
            .map(|entity| entity.registry_name.clone()))
}

/// Recognize Droid Boss only when the compiled death hook still matches its
/// twelve-copy arena transition. The coordinates below are guarded by the
/// class's form, message, constructor, position-call, and constant-pool data.
pub fn discover_droid_boss_plan(
    graph: &ModGraph,
    entities: &[EntityMetadata],
) -> Option<NativeDroidBossPlan> {
    let entity = entities.iter()
        .find(|entity| simple_name(&entity.class_name) == "EntityDroidBoss")?;
    let path = graph.class_files.iter()
        .find(|entry| simple_name(&entry.0) == "EntityDroidBoss")?
        .1;
    let class = ClassFile::parse(&fs::read(path).ok()?).ok()?;

    for method_name in ["getForm", "setForm", "func_70645_a"] {
        if !class.methods.iter().any(|method| method.name == method_name) {
            return None;
        }
    }
    if !has_utf8(&class, "BossForm")
        || !has_utf8(&class, "Familiar Voice: You didn't really think this would be that easy?")
        || !has_utf8(&class, "Urogo: Enough of this! Just surrender.")
        || !has_utf8_fragment(&class, "EntityUrogo")
    {
        return None;
    }

    let death = class.methods.iter()
        .find(|method| method.name == "func_70645_a")?
        .code.as_ref()?;
    // The legacy implementation creates one clone per loop iteration;
    // its twelve switch arms each position that same local variable before it
    // is spawned. Count owner-qualified position and setForm calls rather than
    // counting NEW instructions as if each clone were allocated separately.
    if constructed_class_count(&class, &death.code, "EntityDroidBoss")? < 1
        || constructed_class_count(&class, &death.code, "EntityUrogo")? < 1
        || invocation_count_for_owner(
            &class, &death.code, "EntityDroidBoss", &["func_70107_b", "setPosition"]
        )? != 12
        || invocation_count_for_owner(
            &class, &death.code, "EntityUrogo", &["func_70107_b", "setPosition"]
        )? != 1
        || invocation_count_for_owner(&class, &death.code, "EntityDroidBoss", &["setForm"])? < 1
        || invocation_count_for_owner(&class, &death.code, "EntityUrogo", &["setForm"])? < 1
    {
        return None;
    }

    for coordinate in [
        10.0, 17.0, 34.0, 41.0, 61.2, -79.0, -87.0, -94.0, -102.0,
        25.5, 62.2, -90.0,
    ] {
        if !has_double(&class, coordinate) {
            return None;
        }
    }

    Some(NativeDroidBossPlan {
        entity_registry_name: entity.registry_name.clone(),
        form_nbt_key: "BossForm".to_owned(),
        clone_form: 1,
        clone_positions: CLONE_POSITIONS.to_vec(),
        arena_min: [-3, 60, -145],
        arena_max: [52, 85, -40],
        first_form_message:
            "Familiar Voice: You didn't really think this would be that easy?".to_owned(),
        final_form_message: "Urogo: Enough of this! Just surrender.".to_owned(),
        urogo_registry_name: registry_for("EntityUrogo", graph, entities),
        urogo_position: [25.5, 62.2, -90.0],
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::discovery::mod_graph::EntityBehavior;
    use std::collections::BTreeMap;

    #[test]
    fn recovers_droid_boss_twelve_copy_form_transition_from_compiled_fixture() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/lost-infinity-1.12.2/xol/lostinfinity");
        let class_path = root.join("mob/entity/boss/EntityDroidBoss.class");
        let graph = ModGraph {
            class_files: BTreeMap::from([("EntityDroidBoss".to_owned(), class_path)]),
            registry_names: BTreeMap::from([
                ("EntityDroidBoss".to_owned(), "lostinfinity:droid_boss".to_owned()),
                ("EntityUrogo".to_owned(), "lostinfinity:urogo".to_owned()),
            ]),
            ..Default::default()
        };
        let entity = EntityMetadata {
            class_name: "xol.lostinfinity.mob.entity.boss.EntityDroidBoss".to_owned(),
            display_name: "Droid Boss".to_owned(),
            registry_name: "lostinfinity:droid_boss".to_owned(),
            superclass: "EntityMob".to_owned(),
            width: 1.5,
            height: 3.2,
            health: 1000.0,
            movement_speed: 0.4,
            attack_damage: 1.0,
            armor: 1.0,
            follow_range: 64.0,
            xp: 5,
            fire_immune: false,
            water_mob: false,
            flying_mob: false,
            ai_classes: Vec::new(),
            warnings: Vec::new(),
            behavior: EntityBehavior::default(),
        };

        let plan = discover_droid_boss_plan(&graph, &[entity])
            .expect("Droid Boss should expose the compiled multi-form death transition");
        assert_eq!(plan.form_nbt_key, "BossForm");
        assert_eq!(plan.clone_form, 1);
        assert_eq!(plan.clone_positions.len(), 12);
        assert_eq!(plan.clone_positions[0], [10.0, 61.2, -79.0]);
        assert_eq!(plan.clone_positions[11], [17.0, 61.2, -102.0]);
        assert_eq!(plan.arena_min, [-3, 60, -145]);
        assert_eq!(plan.arena_max, [52, 85, -40]);
        assert_eq!(plan.urogo_registry_name.as_deref(), Some("lostinfinity:urogo"));
        assert_eq!(plan.urogo_position, [25.5, 62.2, -90.0]);
    }
}
