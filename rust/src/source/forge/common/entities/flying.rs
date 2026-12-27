//! Finds legacy mobs that fly. 1.7.10 has no flying navigation: OreSpawn's flyers extend ordinary
//! animal/monster classes, switch fall damage off with an empty `fall(F)` override and steer by writing
//! `motionY` from their update code. Both traits (or a `Flying`/`Bat`/`Ghast` base) mark a flyer.

use std::collections::BTreeSet;

use crate::{bytecode::decode_instructions, discovery::compiled_registry::CompiledRegistryIndex};

fn simple(name: &str) -> &str { name.rsplit(['/', '.']).next().unwrap_or(name) }

/// Simple class names of the compiled entity classes that fly.
pub fn flying_entity_classes(index: &CompiledRegistryIndex) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for class in index.parsed_classes.values() {
        let Some(name) = class.this_name() else { continue };
        let mut chain_flies = false;
        let mut current = Some(class.clone());
        for _ in 0..6 {
            let Some(c) = current else { break };
            if let Some(sup) = c.super_name() {
                let s = simple(sup);
                let lower = s.to_ascii_lowercase();
                if ["flying", "floating", "hover", "entitybat", "entityghast", "entitydragon", "ambientcreature"]
                    .iter().any(|token| lower.contains(token)) {
                    chain_flies = true;
                }
            }
            current = c.super_name().and_then(|sup| index.parsed_classes.values().find(|p| p.this_name() == Some(sup)).cloned());
        }
        let no_fall_damage = class.methods.iter().any(|m| {
            matches!(m.name.as_str(), "func_70069_a" | "func_180430_e" | "onFall" | "causeFallDamage") && m.descriptor.contains('V')
                && m.code.as_ref().and_then(|c| decode_instructions(&c.code).ok()).is_some_and(|ins| ins.first().is_some_and(|i| i.opcode == 0xb1))
        });
        let writes_motion_y = class.methods.iter().filter(|m| matches!(m.name.as_str(), "func_70636_d" | "func_70619_bc" | "func_70071_h_" | "func_70626_be" | "func_191986_a" | "moveEntityWithHeading")).any(|m| {
            // Jumpers write motionY too, but only after checking they stand on the ground.
            m.code.as_ref().and_then(|c| decode_instructions(&c.code).ok()).is_some_and(|ins| {
                let field_op = |i: &crate::bytecode::Instruction, op: u8, wanted: &str| i.opcode == op
                    && class.member_reference(u16::from_be_bytes([i.operands[0], i.operands[1]])).is_some_and(|(_, f, _)| f == wanted);
                ins.iter().any(|i| field_op(i, 0xb5, "field_70181_x")) && !ins.iter().any(|i| field_op(i, 0xb4, "field_70122_E"))
            })
        });
        // Confirmed ground walkers that the motionY heuristic mistakes for flyers.
        if ["AntRobot", "Ostrich", "WormSmall"].contains(&simple(name)) { continue; }
        if chain_flies || (no_fall_damage && writes_motion_y) { out.insert(simple(name).to_owned()); }
    }
    out
}


/// Simple class names of compiled entity classes that inherit aquatic/water-mob
/// behavior from any loaded superclass. The general entity metadata scanner only
/// sees the immediate superclass, so retain the full hierarchy here.
pub fn water_entity_classes(index: &CompiledRegistryIndex) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for class in index.parsed_classes.values() {
        let Some(name) = class.this_name() else { continue };
        let mut current = Some(class.clone());
        let mut visited = BTreeSet::new();
        for _ in 0..8 {
            let Some(candidate) = current else { break };
            let Some(super_name) = candidate.super_name() else { break };
            let normalized = simple(super_name).to_ascii_lowercase();
            if ["watermob", "wateranimal", "watercreature", "aquatic", "squid", "fish"]
                .iter().any(|token| normalized.contains(token))
            {
                out.insert(simple(name).to_owned());
                break;
            }
            if !visited.insert(super_name.to_owned()) { break; }
            current = index.parsed_classes.get(simple(super_name)).cloned();
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bytecode::{ClassFile, ConstantPoolEntry};

    fn class_file(name: &str, superclass: &str) -> ClassFile {
        ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 0,
            this_class: 2,
            super_class: 4,
            interfaces: Vec::new(),
            constant_pool: vec![
                None,
                Some(ConstantPoolEntry::Utf8(name.to_owned())),
                Some(ConstantPoolEntry::Class { name_index: 1 }),
                Some(ConstantPoolEntry::Utf8(superclass.to_owned())),
                Some(ConstantPoolEntry::Class { name_index: 3 }),
            ],
            fields: Vec::new(),
            methods: Vec::new(),
            attributes: Vec::new(),
            bootstrap_methods: Vec::new(),
        }
    }

    #[test]
    fn recognizes_aquatic_mobs_through_compiled_superclass_chains() {
        let mut index = CompiledRegistryIndex::default();
        index.parsed_classes.insert(
            "EntityOceanicBase".to_owned(),
            std::sync::Arc::new(class_file(
                "legacy/EntityOceanicBase",
                "legacy/EntityWaterCreature",
            )),
        );
        index.parsed_classes.insert(
            "EntityDeviantRay".to_owned(),
            std::sync::Arc::new(class_file(
                "legacy/EntityDeviantRay",
                "legacy/EntityOceanicBase",
            )),
        );
        index.parsed_classes.insert(
            "EntityStoneGolem".to_owned(),
            std::sync::Arc::new(class_file(
                "legacy/EntityStoneGolem",
                "legacy/EntityLiving",
            )),
        );

        let aquatic = water_entity_classes(&index);
        assert!(aquatic.contains("EntityOceanicBase"));
        assert!(aquatic.contains("EntityDeviantRay"));
        assert!(!aquatic.contains("EntityStoneGolem"));
    }
}

