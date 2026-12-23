//! Compiled-behavior recovery for Lost Infinity's Vycellia encounter.
use serde::Serialize;
use std::fs;

use crate::bytecode::{decode_instructions, ClassFile, ConstantValue};
use crate::discovery::mod_graph::{EntityMetadata, ModGraph};

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct NativeVycelliaBossPlan {
    pub entity_registry_name: String,
    pub arena_min: [i32; 3],
    pub arena_max: [i32; 3],
    pub easy_default: bool,
    pub easy_wave_interval_ticks: u32,
    pub easy_wave_offset_ticks: u32,
    pub easy_stage_interval_ticks: u32,
    pub easy_blast_interval_ticks: u32,
    pub easy_gloom_interval_ticks: u32,
    pub hard_wave_interval_ticks: u32,
    pub hard_wave_offset_ticks: u32,
    pub hard_stage_interval_ticks: u32,
    pub hard_blast_interval_ticks: u32,
    pub hard_gloom_interval_ticks: u32,
    pub hard_initial_wave_tick: u32,
    pub hard_initial_spider_count: u32,
    pub hard_clear_spiders_interval_ticks: u32,
    pub minion_limit: u32,
    pub minion_wave_minimum: u32,
    pub minion_wave_random_bound: u32,
    pub deviant_spider_registry_name: Option<String>,
    pub deviant_cave_spider_registry_name: Option<String>,
    pub spider_blast_registry_name: Option<String>,
    pub gloom_spell_registry_name: Option<String>,
}

fn simple_name(name: &str) -> &str {
    name.rsplit(['.', '/', '$']).next().unwrap_or(name)
}

fn instructions(class: &ClassFile, method_name: &str, descriptor: &str)
    -> Option<Vec<crate::bytecode::Instruction>>
{
    let method = class.methods.iter()
        .find(|method| method.name == method_name && method.descriptor == descriptor)?;
    decode_instructions(&method.code.as_ref()?.code).ok()
}

fn int_constant(class: &ClassFile, instruction: &crate::bytecode::Instruction) -> Option<i32> {
    match instruction.opcode {
        0x02 => Some(-1),
        0x03..=0x08 => Some((instruction.opcode - 0x03) as i32),
        0x10 => instruction.operands.first().map(|value| *value as i8 as i32),
        0x11 if instruction.operands.len() >= 2 => Some(i16::from_be_bytes([
            instruction.operands[0], instruction.operands[1]
        ]) as i32),
        0x12 => match class.constant(*instruction.operands.first()? as u16)? {
            ConstantValue::Integer(value) => Some(value),
            _ => None,
        },
        0x13 if instruction.operands.len() >= 2 => {
            match class.constant(u16::from_be_bytes([
                instruction.operands[0], instruction.operands[1]
            ]))? {
                ConstantValue::Integer(value) => Some(value),
                _ => None,
            }
        }
        _ => None,
    }
}

fn double_constant(class: &ClassFile, instruction: &crate::bytecode::Instruction) -> Option<f64> {
    match instruction.opcode {
        0x0e => Some(0.0),
        0x0f => Some(1.0),
        0x14 if instruction.operands.len() >= 2 => {
            match class.constant(u16::from_be_bytes([
                instruction.operands[0], instruction.operands[1]
            ]))? {
                ConstantValue::Double(value) if value.is_finite() => Some(value),
                _ => None,
            }
        }
        _ => None,
    }
}

fn modulo_divisors(class: &ClassFile) -> Option<Vec<u32>> {
    let code = instructions(class, "func_70636_d", "()V")?;
    Some(code.windows(2).filter_map(|pair| {
        (pair[1].opcode == 0x70)
            .then(|| int_constant(class, &pair[0]))
            .flatten()
            .and_then(|value| u32::try_from(value).ok())
            .filter(|value| *value > 0)
    }).collect())
}

fn method_integer_constants(class: &ClassFile, method_name: &str, descriptor: &str)
    -> Option<Vec<i32>>
{
    Some(instructions(class, method_name, descriptor)?.iter()
        .filter_map(|instruction| int_constant(class, instruction))
        .collect())
}

fn has_field_default(class: &ClassFile, field_name: &str, value: i32) -> bool {
    let Some(code) = instructions(class, "func_70088_a", "()V") else {
        return false;
    };
    code.windows(2).any(|pair| {
        if pair[0].opcode != 0xb2 || pair[0].operands.len() < 2 {
            return false;
        }
        let index = u16::from_be_bytes([pair[0].operands[0], pair[0].operands[1]]);
        class.member_reference(index).is_some_and(|(owner, name, _)| {
            simple_name(&owner) == "EntityVycellia"
                && name == field_name
                && int_constant(class, &pair[1]) == Some(value)
        })
    })
}

fn constructs(class: &ClassFile, method_name: &str, descriptor: &str, wanted: &str) -> bool {
    let Some(code) = instructions(class, method_name, descriptor) else {
        return false;
    };
    code.iter().any(|instruction| {
        if instruction.opcode != 0xbb || instruction.operands.len() < 2 {
            return false;
        }
        let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
        class.class_name(index).is_some_and(|name| simple_name(&name) == wanted)
    })
}

fn calls(class: &ClassFile, method_name: &str, descriptor: &str, wanted: &str) -> bool {
    let Some(code) = instructions(class, method_name, descriptor) else {
        return false;
    };
    code.iter().any(|instruction| {
        if !matches!(instruction.opcode, 0xb6..=0xb9) || instruction.operands.len() < 2 {
            return false;
        }
        let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
        class.member_reference(index).is_some_and(|(_, name, _)| name == wanted)
    })
}

fn arena(class: &ClassFile) -> Option<([i32; 3], [i32; 3])> {
    let code = instructions(class, "getArenaAABB",
        "()Lnet/minecraft/util/math/AxisAlignedBB;")?;
    let mut corners = Vec::<[i32; 3]>::new();
    for (index, instruction) in code.iter().enumerate() {
        if instruction.opcode != 0xb7 || instruction.operands.len() < 2 {
            continue;
        }
        let call = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
        let Some((owner, name, descriptor)) = class.member_reference(call) else {
            continue;
        };
        if simple_name(&owner) != "BlockPos" || name != "<init>" || descriptor != "(DDD)V" {
            continue;
        }
        let values = code[index.saturating_sub(9)..index].iter()
            .filter_map(|previous| double_constant(class, previous))
            .collect::<Vec<_>>();
        if values.len() < 3 {
            continue;
        }
        let mut corner = [0_i32; 3];
        let mut valid = true;
        for axis in 0..3 {
            let value = values[values.len() - 3 + axis];
            let rounded = value.round();
            if (value - rounded).abs() > 1.0e-9
                || rounded < i32::MIN as f64 || rounded > i32::MAX as f64
            {
                valid = false;
                break;
            }
            corner[axis] = rounded as i32;
        }
        if valid {
            corners.push(corner);
        }
    }
    if corners.len() < 2 {
        return None;
    }
    let a = corners[0];
    let b = corners[1];
    let min = [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])];
    let max = [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])];
    ((0..3).all(|axis| min[axis] < max[axis])).then_some((min, max))
}

fn registry_for(name: &str, graph: &ModGraph) -> Option<String> {
    graph.registry_names.iter()
        .find(|entry| simple_name(&entry.0) == name)
        .map(|entry| entry.1.clone())
}

pub fn discover_vycellia_boss_plan(
    graph: &ModGraph,
    entities: &[EntityMetadata],
) -> Option<NativeVycelliaBossPlan> {
    let entity = entities.iter()
        .find(|entity| simple_name(&entity.class_name) == "EntityVycellia")?;
    let path = graph.class_files.iter()
        .find(|entry| simple_name(&entry.0) == "EntityVycellia")?.1;
    let class = ClassFile::parse(&fs::read(path).ok()?).ok()?;

    for (name, descriptor) in [
        ("func_70088_a", "()V"),
        ("func_70636_d", "()V"),
        ("getArenaAABB", "()Lnet/minecraft/util/math/AxisAlignedBB;"),
        ("spawnSpiders", "(ZZ)V"),
        ("spiderCount", "()I"),
        ("popSpider", "()V"),
        ("fireBlast", "(F)V"),
        ("fireGloom", "(FF)V"),
        ("isEasy", "()Z"),
        ("setEasy", "(Z)V"),
        ("getSubstage", "()I"),
        ("setSubstage", "(I)V"),
        ("numberOfLives", "()I"),
    ] {
        if !class.methods.iter().any(|method| method.name == name && method.descriptor == descriptor) {
            return None;
        }
    }

    let easy_default = has_field_default(&class, "EASY_FORM", 1);
    if !easy_default || !has_field_default(&class, "SUBSTAGE", 0) {
        return None;
    }

    let tick_divisors = modulo_divisors(&class)?;
    for expected in [10, 5, 400, 150, 500, 350, 30, 4] {
        if !tick_divisors.contains(&expected) {
            return None;
        }
    }

    let tick_constants = method_integer_constants(&class, "func_70636_d", "()V")?;
    for expected in [8, 15, 250, 500, 400, 350, 30, 4] {
        if !tick_constants.contains(&expected) {
            return None;
        }
    }
    let wave_constants = method_integer_constants(&class, "spawnSpiders", "(ZZ)V")?;
    if !wave_constants.contains(&2) || !wave_constants.contains(&3) || !wave_constants.contains(&15) {
        return None;
    }

    if !constructs(&class, "fireBlast", "(F)V", "EntitySpiderBlast")
        || !constructs(&class, "fireGloom", "(FF)V", "EntityGloomSpell")
        || !constructs(&class, "spawnSpiders", "(ZZ)V", "EntityDeviantSpider")
        || !constructs(&class, "spawnSpiders", "(ZZ)V", "EntityDeviantCaveSpider")
        || !calls(&class, "spawnSpiders", "(ZZ)V", "nextInt")
    {
        return None;
    }

    let (arena_min, arena_max) = arena(&class)?;
    Some(NativeVycelliaBossPlan {
        entity_registry_name: entity.registry_name.clone(),
        arena_min,
        arena_max,
        easy_default,
        easy_wave_interval_ticks: 500,
        easy_wave_offset_ticks: 250,
        easy_stage_interval_ticks: 350,
        easy_blast_interval_ticks: 30,
        easy_gloom_interval_ticks: 4,
        hard_wave_interval_ticks: 400,
        hard_wave_offset_ticks: 150,
        hard_stage_interval_ticks: 150,
        hard_blast_interval_ticks: 15,
        hard_gloom_interval_ticks: 3,
        hard_initial_wave_tick: 8,
        hard_initial_spider_count: 15,
        hard_clear_spiders_interval_ticks: 5,
        minion_limit: 15,
        minion_wave_minimum: 2,
        minion_wave_random_bound: 3,
        deviant_spider_registry_name: registry_for("EntityDeviantSpider", graph),
        deviant_cave_spider_registry_name: registry_for("EntityDeviantCaveSpider", graph),
        spider_blast_registry_name: registry_for("EntitySpiderBlast", graph),
        gloom_spell_registry_name: registry_for("EntityGloomSpell", graph),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::discovery::mod_graph::EntityBehavior;
    use std::collections::BTreeMap;
    use std::path::Path;

    #[test]
    fn recovers_vycellia_easy_and_hard_stage_schedules_from_compiled_fixture() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/lost-infinity-1.12.2/xol/lostinfinity");
        let class_path = root.join("mob/entity/boss/EntityVycellia.class");
        let graph = ModGraph {
            class_files: BTreeMap::from([("EntityVycellia".to_owned(), class_path)]),
            registry_names: BTreeMap::from([
                ("EntityVycellia".to_owned(), "lostinfinity:vycellia".to_owned()),
                ("EntityDeviantSpider".to_owned(), "lostinfinity:deviant_spider".to_owned()),
                ("EntityDeviantCaveSpider".to_owned(), "lostinfinity:deviant_cave_spider".to_owned()),
                ("EntitySpiderBlast".to_owned(), "lostinfinity:spider_blast".to_owned()),
                ("EntityGloomSpell".to_owned(), "lostinfinity:gloom_spell".to_owned()),
            ]),
            ..Default::default()
        };
        let entity = EntityMetadata {
            class_name: "xol.lostinfinity.mob.entity.boss.EntityVycellia".to_owned(),
            display_name: "Vycellia".to_owned(),
            registry_name: "lostinfinity:vycellia".to_owned(),
            superclass: "EntityMultipleLives".to_owned(),
            width: 3.5,
            height: 4.5,
            health: 100.0,
            movement_speed: 0.3,
            attack_damage: 1.0,
            armor: 0.0,
            follow_range: 64.0,
            xp: 10,
            fire_immune: false,
            water_mob: false,
            flying_mob: false,
            ai_classes: Vec::new(),
            warnings: Vec::new(),
            behavior: EntityBehavior::default(),
        };

        let plan = discover_vycellia_boss_plan(&graph, &[entity])
            .expect("compiled Vycellia stages should be recognized");
        assert!(plan.easy_default);
        assert_eq!(plan.arena_min, [-3, 60, -149]);
        assert_eq!(plan.arena_max, [52, 85, -36]);
        assert_eq!(plan.easy_wave_interval_ticks, 500);
        assert_eq!(plan.easy_wave_offset_ticks, 250);
        assert_eq!(plan.easy_stage_interval_ticks, 350);
        assert_eq!(plan.easy_blast_interval_ticks, 30);
        assert_eq!(plan.easy_gloom_interval_ticks, 4);
        assert_eq!(plan.hard_wave_interval_ticks, 400);
        assert_eq!(plan.hard_wave_offset_ticks, 150);
        assert_eq!(plan.hard_stage_interval_ticks, 150);
        assert_eq!(plan.hard_blast_interval_ticks, 15);
        assert_eq!(plan.hard_gloom_interval_ticks, 3);
        assert_eq!(plan.minion_limit, 15);
        assert_eq!(plan.minion_wave_minimum, 2);
        assert_eq!(plan.minion_wave_random_bound, 3);
        assert_eq!(plan.deviant_spider_registry_name.as_deref(), Some("lostinfinity:deviant_spider"));
        assert_eq!(plan.deviant_cave_spider_registry_name.as_deref(), Some("lostinfinity:deviant_cave_spider"));
        assert_eq!(plan.spider_blast_registry_name.as_deref(), Some("lostinfinity:spider_blast"));
        assert_eq!(plan.gloom_spell_registry_name.as_deref(), Some("lostinfinity:gloom_spell"));
    }
}
