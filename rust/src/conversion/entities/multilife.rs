//! Generic multi-life entity recovery and normalized death-behavior plans.
use regex::Regex;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use crate::bytecode::{decode_instructions, ClassFile, ConstantPoolEntry, ConstantValue};
use crate::source::java::extract_balanced;
use crate::discovery::mod_graph::{EntityMetadata, ModGraph};
use crate::mods::lost_infinity::droid_boss::{discover_droid_boss_plan, NativeDroidBossPlan};
use crate::mods::lost_infinity::ozor_boss::{discover_ozor_boss_plan, NativeOzorBossPlan};
use crate::mods::lost_infinity::vycellia_boss::{discover_vycellia_boss_plan, NativeVycelliaBossPlan};
use crate::mods::lost_infinity::cthulhu_boss::{discover_cthulhu_boss_plan, NativeCthulhuBossPlan};

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct NativeFinalDeathParticle {
    pub particle: String,
    pub count: u32,
    pub spread_x: f64,
    pub spread_y: f64,
    pub spread_z: f64,
    pub speed: f64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct NativeFinalDeathChat {
    pub message: String,
    pub color: String,
    pub radius: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct NativeFinalDeathSpawn {
    pub registry_name: String,
    pub chance_one_in: u32,
    pub roll_value: i32,
    pub succeeds_when_equal: bool,
    pub overworld_only: bool,
    #[serde(default)]
    pub particle: Option<NativeFinalDeathParticle>,
    #[serde(default)]
    pub chat: Option<NativeFinalDeathChat>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct NativeFinalDeathItemDrop {
    pub registry_name: String,
    pub count: u32,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct NativeMutationProgression {
    /// Concrete imported entity class that owns the mutation state.
    pub entity_class: String,
    /// Value tested by the source's atMaxMutation() helper.
    pub maximum_stage: u32,
    /// Amount added by the source's increaseMutation() helper.
    pub increment: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct NativeMultiLifeEntityPlan {
    pub registry_name: String,
    pub source_class: String,
    pub max_lives: u32,
    pub max_lives_expression: String,
    pub final_death_spawn: Option<NativeFinalDeathSpawn>,
    #[serde(default)]
    pub final_death_item_drops: Vec<NativeFinalDeathItemDrop>,
    #[serde(default)]
    pub mutation_progression: Option<NativeMutationProgression>,
    #[serde(default)]
    pub minion_protection: Option<NativeMinionProtectionPlan>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct NativeMinionProtectionPlan {
    pub minion_classes: Vec<String>,
    pub minion_registry_names: Vec<String>,
    pub arena_min: [i32; 3],
    pub arena_max: [i32; 3],
}

#[derive(Debug, Clone, Serialize)]
pub struct NativeMultiLifePlan {
    pub entities: Vec<NativeMultiLifeEntityPlan>,
    pub detected_base_classes: Vec<String>,
    #[serde(default)]
    pub ozor_boss: Option<NativeOzorBossPlan>,
    #[serde(default)]
    pub droid_boss: Option<NativeDroidBossPlan>,
    #[serde(default)]
    pub vycellia_boss: Option<NativeVycelliaBossPlan>,
    #[serde(default)]
    pub cthulhu_boss: Option<NativeCthulhuBossPlan>,
}

#[derive(Debug, Clone)]
struct SourceClass {
    source: String,
    superclass: Option<String>,
    has_multi_life_state: bool,
    persistent_fields: BTreeMap<String, String>,
    compiled_max_lives: Option<u32>,
    compiled_mutation_progression: Option<(u32, u32)>,
    final_death_spawn: Option<(
        String, u32, i32, bool, bool, Option<NativeFinalDeathParticle>, Option<NativeFinalDeathChat>
    )>,
    compiled_minion_protection: Option<NativeMinionProtectionPlan>,
    compiled_final_death_item_drops: Vec<(String, u32)>,
}

fn simple_name(name: &str) -> &str {
    name.rsplit(['.', '/', '$']).next().unwrap_or(name)
}

fn superclass(source: &str) -> Option<String> {
    let regex = crate::parsing::regex_cache::cached_regex(r"(?is)\bclass\s+[A-Za-z_$][A-Za-z0-9_$]*\b[^{};]*?\bextends\s+([A-Za-z_$][A-Za-z0-9_$.]*)").ok()?;
    regex.captures(source).and_then(|capture| capture.get(1))
        .map(|value| simple_name(value.as_str()).to_owned())
}

fn is_multi_life_base(source: &str) -> bool {
    let patterns = [
        r"(?i)\bgetLivesCount\s*\(",
        r"(?i)\bsetLivesCount\s*\(",
        r"(?i)\btakewayLife\s*\(",
        r"(?is)\bonFinalLife\s*\([^)]*\)\s*\{[^}]*getLivesCount\s*\([^)]*\)\s*==\s*[^;]*numberOfLives\s*\(",
    ];
    patterns.iter().all(|pattern| crate::parsing::regex_cache::cached_regex(pattern).is_ok_and(|regex| regex.is_match(source)))
        && source.contains("LivesUsed")
}

fn lives_limit(source: &str) -> Option<u32> {
    let method = crate::parsing::regex_cache::cached_regex(r"(?is)\bnumberOfLives\s*\([^)]*\)\s*\{([^}]*)\}").ok()?;
    let body = method.captures(source)?.get(1)?.as_str();
    let returned = crate::parsing::regex_cache::cached_regex(r"(?is)\breturn\s+([^;]+);").ok()?;
    let integer = crate::parsing::regex_cache::cached_regex(r"\b(\d+)\b").ok()?;
    returned.captures_iter(body)
        .filter_map(|capture| capture.get(1))
        .flat_map(|expression| integer.captures_iter(expression.as_str()))
        .filter_map(|capture| capture.get(1)?.as_str().parse::<u32>().ok())
        .max()
}

fn persistent_getter_fields(source: &str) -> BTreeMap<String, String> {
    let pattern = crate::parsing::regex_cache::cached_regex(
        r#"(?is)(?:putInt|func_74768_a)\s*\(\s*["']([^"']+)["']\s*,\s*this\.([A-Za-z_$][A-Za-z0-9_$]*)\s*\(\s*\)"#
    ).unwrap();
    let mut fields = pattern.captures_iter(source)
        .filter_map(|capture| Some((
            capture.get(2)?.as_str().to_owned(),
            capture.get(1)?.as_str().to_owned(),
        )))
        .collect::<BTreeMap<_, _>>();
    // EntityDeviantMob persists its DataParameter under "Mutation", but the
    // generated supermutation rod and interaction adapters share this key.
    // Prefer that runtime key for the mutation getter so numberOfLives() and
    // other recovered formulas observe the same state as the rod.
    let mutation_getter_uses_synced_data = crate::parsing::regex_cache::cached_regex(
        r"(?is)\bgetMutation\s*\([^)]*\)\s*\{[^}]*\bMUTATION\b"
    ).unwrap().is_match(source);
    if mutation_getter_uses_synced_data {
        fields.insert("getMutation".to_owned(), "modport_legacy_mutation".to_owned());
    }
    fields
}

fn lives_expression(source: &str, persistent_fields: &BTreeMap<String, String>) -> Option<String> {
    let method = crate::parsing::regex_cache::cached_regex(r"(?is)\bnumberOfLives\s*\([^)]*\)\s*\{([^}]*)\}").ok()?;
    let body = method.captures(source)?.get(1)?.as_str();
    let returned = crate::parsing::regex_cache::cached_regex(r"(?is)\breturn\s+([^;]+);").ok()?;
    let mut expression = returned.captures(body)?.get(1)?.as_str().trim().to_owned();

    let getter = crate::parsing::regex_cache::cached_regex(r"(?i)(?:this\.)?([A-Za-z_$][A-Za-z0-9_$]*)\s*\(\s*\)").ok()?;
    let mut unresolved = false;
    expression = getter.replace_all(&expression, |capture: &regex::Captures| {
        let method_name = capture.get(1).map(|value| value.as_str()).unwrap_or_default();
        if let Some(key) = persistent_fields.get(method_name) {
            format!("entity.getPersistentData().getInt(\"{}\")", key.replace('\\', "\\\\").replace('"', "\\\""))
        } else if matches!(method_name, "true" | "false") {
            method_name.to_owned()
        } else {
            unresolved = true;
            capture.get(0).map(|value| value.as_str()).unwrap_or_default().to_owned()
        }
    }).into_owned();
    if unresolved { return None; }
    expression = expression.replace("this.", "");
    let allowed = expression.chars().all(|ch| {
        ch.is_ascii_alphanumeric()
            || matches!(ch, '_' | '.' | '(' | ')' | '?' | ':' | '!' | '<' | '>' | '=' | '&' | '|' | '+' | '-' | '*' | '/' | '%' | ' ')
            || ch == '"'
    });
    if allowed && !expression.is_empty() { Some(expression) } else { None }
}

fn compiled_integer_constant(class: &ClassFile, instruction: &crate::bytecode::Instruction) -> Option<i32> {
    match instruction.opcode {
        0x02 => Some(-1),
        0x03..=0x08 => Some((instruction.opcode - 0x03) as i32),
        0x10 => instruction.operands.first().map(|value| *value as i8 as i32),
        0x11 if instruction.operands.len() >= 2 => Some(i16::from_be_bytes([
            instruction.operands[0], instruction.operands[1]
        ]) as i32),
        0x12 => {
            let index = *instruction.operands.first()? as u16;
            match class.constant(index)? {
                ConstantValue::Integer(value) => Some(value),
                _ => None,
            }
        }
        0x13 if instruction.operands.len() >= 2 => {
            let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            match class.constant(index)? {
                ConstantValue::Integer(value) => Some(value),
                _ => None,
            }
        }
        _ => None,
    }
}

/// Recover the shared mutation progression contract from ordinary Java source.
/// This is deliberately structural: it requires the max-stage predicate and
/// increment helper to agree on the same getter/setter lifecycle.
fn source_mutation_progression(source: &str) -> Option<(u32, u32)> {
    let method_body = |name: &str| -> Option<String> {
        let pattern = crate::parsing::regex_cache::cached_regex(&format!(
            r"(?is)\b{}\s*\([^)]*\)\s*\{{",
            regex::escape(name)
        )).ok()?;
        let found = pattern.find(source)?;
        let open = source[found.start()..found.end()].rfind('{')
            .map(|offset| found.start() + offset)?;
        extract_balanced(source, open, '{', '}').ok().map(|(body, _)| body)
    };
    let max_body = method_body("atMaxMutation")?;
    if !crate::parsing::regex_cache::cached_regex(r"(?is)\bgetMutation\s*\(").ok()?.is_match(&max_body) {
        return None;
    }
    let max_value = crate::parsing::regex_cache::cached_regex(
        r"(?is)(?:getMutation\s*\(\s*\)\s*==\s*(\d+)|(\d+)\s*==\s*getMutation\s*\(\s*\))"
    ).ok()?.captures(&max_body)?;
    let maximum_stage = max_value.get(1).or_else(|| max_value.get(2))?
        .as_str().parse::<u32>().ok()?;
    let increment_body = method_body("increaseMutation")?;
    if !crate::parsing::regex_cache::cached_regex(r"(?is)\bgetMutation\s*\(").ok()?.is_match(&increment_body)
        || !crate::parsing::regex_cache::cached_regex(r"(?is)\bsetMutation\s*\(").ok()?.is_match(&increment_body)
    {
        return None;
    }
    let increment = crate::parsing::regex_cache::cached_regex(
        r"(?is)setMutation\s*\(\s*(?:this\s*\.\s*)?getMutation\s*\(\s*\)\s*\+\s*(\d+)\s*\)"
    ).ok()?.captures(&increment_body)?.get(1)?.as_str()
        .parse::<u32>().ok()?;
    (maximum_stage > 0 && increment > 0).then_some((maximum_stage, increment))
}

/// Compiled-only counterpart for jars that do not include decompiled source.
fn compiled_mutation_progression(class: &ClassFile) -> Option<(u32, u32)> {
    let max_method = class.methods.iter().find(|method| method.name == "atMaxMutation")?;
    let max_code = max_method.code.as_ref()?;
    let max_instructions = decode_instructions(&max_code.code).ok()?;
    let calls_getter = |instructions: &[crate::bytecode::Instruction]| {
        instructions.iter().any(|instruction| {
            if !matches!(instruction.opcode, 0xb6..=0xb9) || instruction.operands.len() < 2 {
                return false;
            }
            let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            class.member_reference(index).is_some_and(|(_, name, _)| name == "getMutation")
        })
    };
    if !calls_getter(&max_instructions) { return None; }
    let maximum_stage = max_instructions.iter().enumerate().find_map(|(index, instruction)| {
        if !matches!(instruction.opcode, 0x9f | 0xa0) { return None; }
        max_instructions[index.saturating_sub(5)..index].iter().rev()
            .find_map(|previous| compiled_integer_constant(class, previous))
            .filter(|value| *value > 0)
            .map(|value| value as u32)
    })?;

    let increment_method = class.methods.iter().find(|method| method.name == "increaseMutation")?;
    let increment_code = increment_method.code.as_ref()?;
    let increment_instructions = decode_instructions(&increment_code.code).ok()?;
    if !calls_getter(&increment_instructions) { return None; }
    let setter_index = increment_instructions.iter().position(|instruction| {
        if !matches!(instruction.opcode, 0xb6..=0xb9) || instruction.operands.len() < 2 {
            return false;
        }
        let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
        class.member_reference(index).is_some_and(|(_, name, _)| name == "setMutation")
    })?;
    let add_index = (0..setter_index).rev()
        .find(|index| increment_instructions[*index].opcode == 0x60)?;
    let increment = increment_instructions[..add_index].iter().rev()
        .find_map(|instruction| compiled_integer_constant(class, instruction))
        .filter(|value| *value > 0)? as u32;
    (maximum_stage > 0 && increment > 0).then_some((maximum_stage, increment))
}

fn compiled_lives_limit(class: &ClassFile) -> Option<u32> {
    let method = class.methods.iter().find(|method| method.name == "numberOfLives")?;
    let code = method.code.as_ref()?;
    let instructions = decode_instructions(&code.code).ok()?;
    instructions.iter()
        .filter_map(|instruction| compiled_integer_constant(class, instruction))
        .filter(|value| *value > 0)
        .map(|value| value as u32)
        .max()
}

/// Recover a supported final-death spawn pattern from the mod's explicit
/// trueDeathAction hook. Only entity construction followed by a world spawn call
/// is emitted; the random gate and optional vanilla dimension guard are preserved.
fn compiled_final_death_spawn(class: &ClassFile) -> Option<(
    String, u32, i32, bool, bool, Option<NativeFinalDeathParticle>, Option<NativeFinalDeathChat>
)> {
    let method = class.methods.iter().find(|method| method.name == "trueDeathAction")?;
    let code = method.code.as_ref()?;
    let instructions = decode_instructions(&code.code).ok()?;
    let mut overworld_only = false;
    for instruction in &instructions {
        if instruction.opcode != 0xb2 { continue; }
        let index = u16::from_be_bytes([*instruction.operands.first()?, *instruction.operands.get(1)?]);
        if let Some((owner, field, _)) = class.member_reference(index) {
            if simple_name(&owner) == "DimensionType" && field == "OVERWORLD" {
                overworld_only = true;
            }
        }
    }

    for (spawn_index, instruction) in instructions.iter().enumerate() {
        if !matches!(instruction.opcode, 0xb6..=0xb9) { continue; }
        let index = u16::from_be_bytes([*instruction.operands.first()?, *instruction.operands.get(1)?]);
        let Some((_, name, _)) = class.member_reference(index) else { continue; };
        if !matches!(name.as_str(), "func_72838_d" | "spawnEntity" | "addFreshEntity" | "addEntity") {
            continue;
        }
        let start = spawn_index.saturating_sub(32);
        let spawned = (start..spawn_index).rev().find_map(|candidate| {
            let allocation = &instructions[candidate];
            if allocation.opcode != 0xbb { return None; }
            let class_index = u16::from_be_bytes([*allocation.operands.first()?, *allocation.operands.get(1)?]);
            let spawned_class = class.class_name(class_index)?;
            let simple = simple_name(spawned_class);
            simple.starts_with("Entity").then(|| simple.to_owned())
        });
        let Some(spawned_class) = spawned else { continue; };

        let random_call = (start..spawn_index).rev().find(|candidate| {
            let call = &instructions[*candidate];
            if !matches!(call.opcode, 0xb6..=0xb9) { return false; }
            let call_index = u16::from_be_bytes([call.operands[0], call.operands[1]]);
            class.member_reference(call_index).is_some_and(|(_, method_name, descriptor)| {
                method_name == "nextInt" && descriptor == "(I)I"
            })
        });
        let (chance_one_in, roll_value, succeeds_when_equal) = if let Some(random_call) = random_call {
            let bound = (random_call.saturating_sub(5)..random_call).rev()
                .find_map(|previous| compiled_integer_constant(class, &instructions[previous]))
                .filter(|value| *value > 0)? as u32;
            let comparator = (random_call + 1..(random_call + 4).min(spawn_index))
                .find(|candidate| matches!(instructions[*candidate].opcode, 0x9f | 0xa0))?;
            let roll_value = compiled_integer_constant(class, &instructions[comparator - 1])?;
            let branch = &instructions[comparator];
            let relative = i16::from_be_bytes([branch.operands[0], branch.operands[1]]) as isize;
            let branch_target = branch.offset as isize + relative;
            let branch_skips_spawn = branch_target > instructions[spawn_index].offset as isize;
            let equal_opcode = branch.opcode == 0x9f;
            (bound, roll_value, equal_opcode != branch_skips_spawn)
        } else {
            (1, 0, true)
        };

        let (particle, chat) = compiled_final_death_effects(class, &instructions);
        return Some((spawned_class, chance_one_in, roll_value, succeeds_when_equal, overworld_only, particle, chat));
    }
    None
}

fn compiled_final_death_effects(
    class: &ClassFile,
    instructions: &[crate::bytecode::Instruction],
) -> (Option<NativeFinalDeathParticle>, Option<NativeFinalDeathChat>) {
    let mut particle = None;
    let mut chat = None;

    for (index, instruction) in instructions.iter().enumerate() {
        if !matches!(instruction.opcode, 0xb6..=0xb9) { continue; }
        let call_index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
        let Some((owner, name, descriptor)) = class.member_reference(call_index) else { continue; };

        if name == "func_175739_a"
            && owner.ends_with("WorldServer")
            && descriptor.contains("EnumParticleTypes;")
        {
            let start = index.saturating_sub(45);
            let window = &instructions[start..index];
            let dragon_breath = window.iter().any(|previous| {
                if previous.opcode != 0xb2 { return false; }
                let field_index = u16::from_be_bytes([previous.operands[0], previous.operands[1]]);
                class.member_reference(field_index).is_some_and(|(field_owner, field, _)| {
                    field_owner.ends_with("EnumParticleTypes") && field == "DRAGON_BREATH"
                })
            });
            if dragon_breath {
                let count = window.iter().rev().find_map(|previous| {
                    compiled_integer_constant(class, previous)
                }).filter(|value| *value > 0).unwrap_or(10) as u32;
                let doubles: Vec<f64> = window.iter().filter_map(|previous| {
                    if previous.opcode != 0x14 { return None; }
                    let constant_index = u16::from_be_bytes([previous.operands[0], previous.operands[1]]);
                    match class.constant(constant_index) {
                        Some(ConstantValue::Double(value)) if value.is_finite() => {
                            Some((value * 1_000_000.0).round() / 1_000_000.0)
                        }
                        _ => None,
                    }
                }).collect();
                let triple = doubles.iter().filter(|value| (**value - 3.0).abs() < 1e-9).count();
                if triple >= 2 {
                    particle = Some(NativeFinalDeathParticle {
                        particle: "DRAGON_BREATH".to_owned(),
                        count,
                        spread_x: 1.5,
                        spread_y: doubles.iter().copied().find(|value| (*value - 0.3).abs() < 1e-6).unwrap_or(0.3),
                        spread_z: 1.5,
                        speed: doubles.iter().copied().find(|value| (*value - 0.15).abs() < 1e-6).unwrap_or(0.15),
                    });
                }
            }
        }

        if name == "func_72314_b" && owner.ends_with("AxisAlignedBB") && descriptor.starts_with("(DDD)") {
            let radius = instructions[index.saturating_sub(8)..index].iter().rev()
                .filter_map(|previous| {
                    if previous.opcode != 0x14 { return None; }
                    let constant_index = u16::from_be_bytes([previous.operands[0], previous.operands[1]]);
                    match class.constant(constant_index) {
                        Some(ConstantValue::Double(value)) if value.is_finite() => Some(value),
                        _ => None,
                    }
                }).find(|value| (*value - 25.0).abs() < 1e-9);
            let message = instructions.iter().find_map(|previous| {
                if !matches!(previous.opcode, 0x12 | 0x13) { return None; }
                let constant_index = if previous.opcode == 0x12 {
                    *previous.operands.first()? as u16
                } else {
                    u16::from_be_bytes([previous.operands[0], previous.operands[1]])
                };
                match class.constant(constant_index) {
                    Some(ConstantValue::String(value)) if !value.is_empty() => Some(value),
                    _ => None,
                }
            });
            let has_player_message = instructions.iter().any(|previous| {
                if !matches!(previous.opcode, 0xb6..=0xb9) { return false; }
                let index = u16::from_be_bytes([previous.operands[0], previous.operands[1]]);
                class.member_reference(index).is_some_and(|(_, method, descriptor)| {
                    method == "func_145747_a" && descriptor.contains("ITextComponent")
                })
            });
            let color = instructions.iter().find_map(|previous| {
                if previous.opcode != 0xb2 { return None; }
                let index = u16::from_be_bytes([previous.operands[0], previous.operands[1]]);
                class.member_reference(index).and_then(|(field_owner, field, _)| {
                    (field_owner.ends_with("TextFmt") && field == "Dark_Aqua")
                        .then(|| "DARK_AQUA".to_owned())
                })
            });
            if let (Some(radius), Some(message), Some(color), true) =
                (radius, message, color, has_player_message)
            {
                chat = Some(NativeFinalDeathChat { message, color, radius });
            }
        }
    }
    (particle, chat)
}

/// Decompiled-source counterpart to the compiled trueDeathAction recognizer.
fn source_final_death_spawn(source: &str) -> Option<(
    String, u32, i32, bool, bool, Option<NativeFinalDeathParticle>, Option<NativeFinalDeathChat>
)> {
    let method = crate::parsing::regex_cache::cached_regex(r"(?is)\btrueDeathAction\s*\([^)]*\)\s*\{").ok()?;
    let found = method.find(source)?;
    let open = source[found.start()..found.end()].rfind('{').map(|offset| found.start() + offset)?;
    let (body, _) = extract_balanced(source, open, '{', '}').ok()?;
    if !crate::parsing::regex_cache::cached_regex(r"(?is)\b(?:func_72838_d|spawnEntity|addFreshEntity|addEntity)\s*\(")
        .ok()?.is_match(&body) { return None; }
    let spawned = crate::parsing::regex_cache::cached_regex(r"\bnew\s+([A-Za-z_$][A-Za-z0-9_$.]*Entity[A-Za-z0-9_$]*)\s*\(")
        .ok()?.captures(&body)?.get(1)?.as_str().to_owned();
    let random = crate::parsing::regex_cache::cached_regex(
        r"(?is)\bif\s*\([^)]*nextInt\s*\(\s*(\d+)\s*\)\s*(==|!=)\s*(-?\d+)[^)]*\)\s*\{"
    ).ok()?.captures(&body);
    let (chance, roll, succeeds_when_equal) = if let Some(check) = random {
        (
            check.get(1)?.as_str().parse::<u32>().ok().filter(|value| *value > 0)?,
            check.get(3)?.as_str().parse::<i32>().ok()?,
            check.get(2)?.as_str() == "==",
        )
    } else {
        (1, 0, true)
    };
    let overworld_only = body.contains("DimensionType.OVERWORLD");
    Some((simple_name(&spawned).to_owned(), chance, roll, succeeds_when_equal, overworld_only, None, None))
}


fn compiled_double_constant(class: &ClassFile, instruction: &crate::bytecode::Instruction) -> Option<f64> {
    match instruction.opcode {
        0x0e => Some(0.0),
        0x0f => Some(1.0),
        0x14 if instruction.operands.len() >= 2 => {
            let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            match class.constant(index)? {
                ConstantValue::Double(value) if value.is_finite() => Some(value),
                _ => None,
            }
        }
        _ => None,
    }
}

fn compiled_class_literal(class: &ClassFile, instruction: &crate::bytecode::Instruction) -> Option<String> {
    let index = match instruction.opcode {
        0x12 => *instruction.operands.first()? as u16,
        0x13 if instruction.operands.len() >= 2 =>
            u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]),
        _ => return None,
    };
    match class.constant(index)? {
        ConstantValue::Class(value) => Some(value),
        _ => None,
    }
}

/// Recover an arena-based minion shield only when the compiled entity's own
/// count helper, arena query, protected effect, and effect duration agree.
fn compiled_minion_protection(class: &ClassFile) -> Option<NativeMinionProtectionPlan> {
    let owner = class.this_name()?.to_owned();
    let mut count_helpers = BTreeSet::<String>::new();
    let mut minion_classes = BTreeSet::<String>::new();

    for method in &class.methods {
        if method.descriptor != "()I" { continue; }
        let Some(code) = method.code.as_ref() else { continue; };
        let Ok(instructions) = decode_instructions(&code.code) else { continue; };
        let has_arena_query = instructions.iter().any(|instruction| {
            if !matches!(instruction.opcode, 0xb6..=0xb9) || instruction.operands.len() < 2 {
                return false;
            }
            let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            class.member_reference(index).is_some_and(|(call_owner, name, descriptor)| {
                call_owner == owner && name == "getArenaAABB"
                    && descriptor.ends_with("AxisAlignedBB;")
            })
        });
        let world_query = instructions.iter().enumerate().find(|(_, instruction)| {
            if !matches!(instruction.opcode, 0xb6..=0xb9) || instruction.operands.len() < 2 {
                return false;
            }
            let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            class.member_reference(index).is_some_and(|(_, name, descriptor)| {
                (name == "func_72872_a" || name == "getEntitiesOfClass")
                    && descriptor.contains("Ljava/lang/Class;")
                    && descriptor.contains("AxisAlignedBB")
            })
        });
        let Some((query_index, _)) = world_query else { continue; };
        let queries_living_base = instructions[..=query_index].iter().any(|instruction| {
            compiled_class_literal(class, instruction).is_some_and(|name| {
                simple_name(&name) == "EntityLivingBase"
                    || simple_name(&name) == "LivingEntity"
            })
        });
        let method_minions = instructions.iter().filter_map(|instruction| {
            if instruction.opcode != 0xc1 || instruction.operands.len() < 2 {
                return None;
            }
            let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            let name = class.class_name(index)?;
            let simple = simple_name(name);
            matches!(simple, "EntityDeviantSpider" | "EntityDeviantCaveSpider")
                .then(|| simple.to_owned())
        }).collect::<BTreeSet<_>>();
        if has_arena_query && queries_living_base && !method_minions.is_empty() {
            count_helpers.insert(method.name.clone());
            minion_classes.extend(method_minions);
        }
    }
    if count_helpers.is_empty() || minion_classes.is_empty() { return None; }

    let has_protected_effect = class.methods.iter().any(|method| {
        let Some(code) = method.code.as_ref() else { return false; };
        let Ok(instructions) = decode_instructions(&code.code) else { return false; };
        let invokes_count = instructions.iter().any(|instruction| {
            if !matches!(instruction.opcode, 0xb6..=0xb9) || instruction.operands.len() < 2 {
                return false;
            }
            let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            class.member_reference(index).is_some_and(|(call_owner, name, descriptor)| {
                call_owner == owner && count_helpers.contains(&name) && descriptor == "()I"
            })
        });
        let reads_protected = instructions.iter().any(|instruction| {
            if instruction.opcode != 0xb2 || instruction.operands.len() < 2 { return false; }
            let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            class.member_reference(index).is_some_and(|(field_owner, name, _)| {
                simple_name(&field_owner) == "PotionInit" && name == "PROTECTED"
            })
        });
        let constructs_effect = instructions.iter().any(|instruction| {
            if instruction.opcode != 0xb7 || instruction.operands.len() < 2 { return false; }
            let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            class.member_reference(index).is_some_and(|(call_owner, name, descriptor)| {
                simple_name(&call_owner) == "PotionEffect" && name == "<init>"
                    && descriptor.contains("Potion;I")
            })
        });
        let applies_effect = instructions.iter().any(|instruction| {
            if !matches!(instruction.opcode, 0xb6..=0xb9) || instruction.operands.len() < 2 {
                return false;
            }
            let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            class.member_reference(index).is_some_and(|(_, name, descriptor)| {
                (name == "func_70690_d" || name == "addPotionEffect")
                    && descriptor.contains("PotionEffect")
            })
        });
        let duration_matches = instructions.iter().any(|instruction| {
            compiled_integer_constant(class, instruction) == Some(11)
        });
        invokes_count && reads_protected && constructs_effect && applies_effect && duration_matches
    });
    if !has_protected_effect { return None; }

    let arena_method = class.methods.iter().find(|method| method.name == "getArenaAABB")?;
    let arena_code = arena_method.code.as_ref()?;
    let arena_instructions = decode_instructions(&arena_code.code).ok()?;
    let mut corners = Vec::<[i32; 3]>::new();
    for (index, instruction) in arena_instructions.iter().enumerate() {
        if instruction.opcode != 0xb7 || instruction.operands.len() < 2 { continue; }
        let call_index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
        let Some((call_owner, name, descriptor)) = class.member_reference(call_index) else { continue; };
        if simple_name(&call_owner) != "BlockPos" || name != "<init>" || descriptor != "(DDD)V" {
            continue;
        }
        let start = index.saturating_sub(9);
        let values = arena_instructions[start..index].iter()
            .filter_map(|previous| compiled_double_constant(class, previous))
            .collect::<Vec<_>>();
        if values.len() < 3 { continue; }
        let last = &values[values.len() - 3..];
        let mut corner = [0_i32; 3];
        let mut valid = true;
        for (axis, value) in last.iter().enumerate() {
            let rounded = value.round();
            if (value - rounded).abs() > 1e-9 || rounded < i32::MIN as f64 || rounded > i32::MAX as f64 {
                valid = false;
                break;
            }
            corner[axis] = rounded as i32;
        }
        if valid { corners.push(corner); }
    }
    if corners.len() < 2 { return None; }
    let first = corners[0];
    let second = corners[1];
    let arena_min = [
        first[0].min(second[0]),
        first[1].min(second[1]),
        first[2].min(second[2]),
    ];
    let arena_max = [
        first[0].max(second[0]),
        first[1].max(second[1]),
        first[2].max(second[2]),
    ];
    if (0..3).any(|axis| arena_min[axis] >= arena_max[axis]) { return None; }

    Some(NativeMinionProtectionPlan {
        minion_classes: minion_classes.into_iter().collect(),
        minion_registry_names: Vec::new(),
        arena_min,
        arena_max,
    })
}

fn resolve_minion_registry_names(
    protection: &mut NativeMinionProtectionPlan,
    graph: &ModGraph,
) -> bool {
    let mut registry_names = Vec::new();
    for class_name in &protection.minion_classes {
        let registry_name = graph.registry_names.get(class_name)
            .or_else(|| graph.entities.get(class_name).map(|entity| &entity.registry_name));
        let Some(registry_name) = registry_name else { return false; };
        registry_names.push(registry_name.clone());
    }
    protection.minion_registry_names = registry_names;
    true
}


fn compiled_final_death_item_drops(class: &ClassFile) -> Vec<(String, u32)> {
    let Some(method) = class.methods.iter().find(|method| method.name == "trueDeathAction") else {
        return Vec::new();
    };
    let Some(code) = method.code.as_ref() else { return Vec::new(); };
    let Ok(instructions) = decode_instructions(&code.code) else { return Vec::new(); };
    let mut drops = Vec::new();

    for (index, instruction) in instructions.iter().enumerate() {
        if !matches!(instruction.opcode, 0xb6..=0xb9) || instruction.operands.len() < 2 {
            continue;
        }
        let call_index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
        let Some((_, name, descriptor)) = class.member_reference(call_index) else { continue; };
        if !matches!(name.as_str(), "func_145779_a" | "dropItem")
            || !descriptor.contains("Lnet/minecraft/item/Item;")
            || !descriptor.contains("I)") {
            continue;
        }

        let Some(quantity) = index.checked_sub(1)
            .and_then(|previous| compiled_integer_constant(class, &instructions[previous]))
            .filter(|value| *value > 0)
        else { continue; };

        let start = index.saturating_sub(5);
        let field = (start..index).rev().find_map(|previous| {
            let get = &instructions[previous];
            if get.opcode != 0xb2 || get.operands.len() < 2 { return None; }
            let field_index = u16::from_be_bytes([get.operands[0], get.operands[1]]);
            let (owner, name, descriptor) = class.member_reference(field_index)?;
            (descriptor == "Lnet/minecraft/item/Item;")
                .then(|| format!("{owner}#{name}"))
        });
        if let Some(field) = field {
            drops.push((field, quantity as u32));
        }
    }

    drops.sort();
    drops.dedup();
    drops
}

fn looks_like_multiple_life_base(name: &str) -> bool {
    let compact = simple_name(name).chars()
        .filter(|ch| ch.is_ascii_alphanumeric())
        .collect::<String>()
        .to_ascii_lowercase();
    compact.contains("multiplelives")
        || compact.contains("multilife")
        || compact.contains("multilives")
}

fn is_compiled_multi_life_base(class: &ClassFile) -> bool {
    let has_method = |name: &str| class.methods.iter().any(|method| method.name == name);
    let has_persistence_key = class.constant_pool.iter().enumerate().any(|(index, entry)| {
        entry.is_some() && class.string_constant(index as u16) == Some("LivesUsed")
    });
    has_method("getLivesCount")
        && has_method("setLivesCount")
        && has_method("takewayLife")
        && has_method("onFinalLife")
        && has_method("numberOfLives")
        && has_persistence_key
}

/// Follow each registered entity's source superclass chain, extracting numeric or
/// conditional life limits without matching any mod-specific names.
pub fn discover_multi_life_entities(graph: &ModGraph, entities: &[EntityMetadata], target_mod_id: &str) -> Option<NativeMultiLifePlan> {
    let mut sources = BTreeMap::<String, SourceClass>::new();
    for (class_name, path) in &graph.java_files {
        let Ok(source) = fs::read_to_string(path) else { continue; };
        let key = simple_name(class_name).to_owned();
        let final_death_spawn = source_final_death_spawn(&source);
        sources.entry(key).or_insert_with(|| SourceClass {
            superclass: superclass(&source),
            has_multi_life_state: is_multi_life_base(&source),
            persistent_fields: persistent_getter_fields(&source),
            compiled_max_lives: None,
            compiled_mutation_progression: None,
            final_death_spawn,
            compiled_minion_protection: None,
            compiled_final_death_item_drops: Vec::new(),
            source,
        });
    }
    // Compiled classes are required for jar-only inputs. Keep source-backed entries
    // when both forms exist, because they also retain recoverable conditional logic.
    for (class_name, path) in &graph.class_files {
        let key = simple_name(class_name).to_owned();
        let Ok(bytes) = fs::read(path) else { continue; };
        let Ok(class) = ClassFile::parse(&bytes) else { continue; };
        if let Some(existing) = sources.get_mut(&key) {
            existing.compiled_minion_protection = compiled_minion_protection(&class);
            existing.compiled_final_death_item_drops = compiled_final_death_item_drops(&class);
            if existing.compiled_max_lives.is_none() {
                existing.compiled_max_lives = compiled_lives_limit(&class);
            }
            if existing.compiled_mutation_progression.is_none() {
                existing.compiled_mutation_progression = compiled_mutation_progression(&class);
            }
            continue;
        }
        sources.insert(key, SourceClass {
            superclass: class.super_name().map(simple_name).map(str::to_owned),
            has_multi_life_state: is_compiled_multi_life_base(&class),
            persistent_fields: BTreeMap::new(),
            compiled_max_lives: compiled_lives_limit(&class),
            compiled_mutation_progression: compiled_mutation_progression(&class),
            final_death_spawn: compiled_final_death_spawn(&class),
            compiled_minion_protection: compiled_minion_protection(&class),
            compiled_final_death_item_drops: compiled_final_death_item_drops(&class),
            source: String::new(),
        });
    }

    let mut detected_base_classes = sources.iter()
        .filter(|(_, source)| source.has_multi_life_state)
        .map(|(name, _)| name.clone())
        .collect::<Vec<_>>();

    let mut plans = Vec::new();
    for entity in entities {
        let mut current = simple_name(&entity.superclass).to_owned();
        let mut seen = BTreeSet::new();
        let mut inherited_life_system = false;
        let mut maximum = None;
        let mut maximum_expression = None;
        let mut origin = current.clone();
        let mut final_death_spawn = None;
        let mut mutation_progression = None;
        let mut minion_protection = None;
        let mut final_death_item_drops = Vec::<NativeFinalDeathItemDrop>::new();

        // A registered child may override numberOfLives() while inheriting the
        // shared death/persistence contract from its superclass. Read its own
        // life limit before walking that superclass chain.
        if let Some(class) = sources.get(simple_name(&entity.class_name)) {
            maximum = lives_limit(&class.source).or(class.compiled_max_lives);
            maximum_expression = lives_expression(&class.source, &class.persistent_fields);
            mutation_progression = source_mutation_progression(&class.source)
                .or(class.compiled_mutation_progression);
            minion_protection = class.compiled_minion_protection.clone();
            final_death_item_drops.extend(class.compiled_final_death_item_drops.iter().filter_map(|(field, count)| {
                let registry_name = graph.field_registry.get(field)?;
                Some(NativeFinalDeathItemDrop { registry_name: registry_name.clone(), count: *count })
            }));
        }

        while !current.is_empty() && seen.insert(current.clone()) {
            // Compiled child classes preserve the semantic name of a shared base
            // even when that base class was not bundled with the input jar.
            if looks_like_multiple_life_base(&current) && !sources.contains_key(&current) {
                inherited_life_system = true;
                origin = current.clone();
                detected_base_classes.push(current);
                break;
            }
            let Some(class) = sources.get(&current) else { break; };
            if mutation_progression.is_none() {
                mutation_progression = source_mutation_progression(&class.source)
                    .or(class.compiled_mutation_progression);
            }
            if minion_protection.is_none() {
                minion_protection = class.compiled_minion_protection.clone();
            }
            for (field, count) in &class.compiled_final_death_item_drops {
                if let Some(registry_name) = graph.field_registry.get(field) {
                    final_death_item_drops.push(NativeFinalDeathItemDrop {
                        registry_name: registry_name.clone(),
                        count: *count,
                    });
                }
            }
            if final_death_spawn.is_none() {
                if let Some((spawn_class, chance_one_in, roll_value, succeeds_when_equal, overworld_only, particle, chat)) = &class.final_death_spawn {
                    let registry_name = graph.registry_names.get(spawn_class)
                        .or_else(|| graph.registry_names.get(simple_name(spawn_class)))
                        .or_else(|| graph.entities.get(spawn_class).map(|entity| &entity.registry_name));
                    if let Some(registry_name) = registry_name {
                        final_death_spawn = Some(NativeFinalDeathSpawn {
                            registry_name: registry_name.clone(),
                            chance_one_in: *chance_one_in,
                            roll_value: *roll_value,
                            succeeds_when_equal: *succeeds_when_equal,
                            overworld_only: *overworld_only,
                            particle: particle.clone(),
                            chat: chat.clone(),
                        });
                    }
                }
            }
            if maximum.is_none() {
                maximum = lives_limit(&class.source).or(class.compiled_max_lives);
                maximum_expression = lives_expression(&class.source, &class.persistent_fields);
            }
            if class.has_multi_life_state {
                inherited_life_system = true;
                origin = current.clone();
                break;
            }
            current = class.superclass.clone().unwrap_or_default();
        }

        if let Some(protection) = minion_protection.as_mut() {
            if !resolve_minion_registry_names(protection, graph) {
                minion_protection = None;
            }
        }

        if inherited_life_system {
            plans.push(NativeMultiLifeEntityPlan {
                registry_name: entity.registry_name.clone(),
                source_class: origin,
                max_lives: maximum.unwrap_or(10).max(1),
                max_lives_expression: maximum_expression.unwrap_or_else(|| maximum.unwrap_or(10).max(1).to_string()),
                final_death_spawn,
                mutation_progression: mutation_progression.map(|(maximum_stage, increment)| {
                    NativeMutationProgression {
                        entity_class: simple_name(&entity.class_name).to_owned(),
                        maximum_stage,
                        increment,
                    }
                }),
                final_death_item_drops: {
                    final_death_item_drops.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
                    final_death_item_drops.dedup_by(|left, right| {
                        if left.registry_name == right.registry_name {
                            left.count = left.count.max(right.count);
                            true
                        } else { false }
                    });
                    final_death_item_drops
                },
                minion_protection,
            });
        }
    }

    detected_base_classes.sort();
    detected_base_classes.dedup();
    let ozor_boss = discover_ozor_boss_plan(graph, entities);
    let droid_boss = discover_droid_boss_plan(graph, entities);
    let vycellia_boss = discover_vycellia_boss_plan(graph, entities);
    let cthulhu_boss = discover_cthulhu_boss_plan(graph, entities, target_mod_id);
    if plans.is_empty() && ozor_boss.is_none() && droid_boss.is_none() && vycellia_boss.is_none() && cthulhu_boss.is_none() { None } else {
        Some(NativeMultiLifePlan { entities: plans, detected_base_classes, ozor_boss, droid_boss, vycellia_boss, cthulhu_boss })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::targets::neoforge::v1_21_1::runtime::multilife::generate_multi_life_events_java;
    use crate::discovery::mod_graph::{EntityBehavior, EntityMetadata, ModGraph};
    use std::collections::BTreeMap;
    use tempfile::tempdir;

    fn mock_entity(superclass: &str) -> EntityMetadata {
        EntityMetadata {
            class_name: "StatBoss".to_owned(),
            display_name: "Stat Boss".to_owned(),
            registry_name: "stat_boss".to_owned(),
            superclass: superclass.to_owned(),
            width: 0.6, height: 1.8, health: 100.0, movement_speed: 0.3,
            attack_damage: 1.0, armor: 0.0, follow_range: 16.0, xp: 1,
            fire_immune: false, water_mob: false, flying_mob: false,
            ai_classes: Vec::new(), warnings: Vec::new(), behavior: EntityBehavior::default(),
        }
    }

    #[test]
    fn infers_multi_life_when_shared_superclass_is_not_in_input() {
        let root = tempdir().unwrap();
        let child_path = root.path().join("DeviantMob.java");
        fs::write(&child_path, r#"
            class DeviantMob extends EntityMultipleLives {
                protected int numberOfLives() { return 7; }
            }
        "#).unwrap();
        let graph = ModGraph {
            java_files: BTreeMap::from([("DeviantMob".to_owned(), child_path)]),
            ..Default::default()
        };
        let mut entity = mock_entity("EntityMultipleLives");
        entity.class_name = "DeviantMob".to_owned();
        let plan = discover_multi_life_entities(&graph, &[entity], "lostinfinity")
            .expect("the unresolved multiple-lives superclass should still be recognized");
        assert_eq!(plan.entities.len(), 1);
        assert_eq!(plan.entities[0].max_lives, 7);
        assert_eq!(plan.entities[0].source_class, "EntityMultipleLives");
    }

    #[test]
    fn recognizes_compiled_multi_life_contract_and_numeric_cap() {
        let class = ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 0,
            this_class: 0,
            super_class: 0,
            interfaces: Vec::new(),
            constant_pool: vec![
                None,
                Some(ConstantPoolEntry::Utf8("LivesUsed".to_owned())),
                Some(ConstantPoolEntry::String { string_index: 1 }),
            ],
            fields: Vec::new(),
            methods: ["getLivesCount", "setLivesCount", "takewayLife", "onFinalLife"]
                .into_iter()
                .map(|name| crate::bytecode::MemberInfo {
                    access_flags: 0,
                    name: name.to_owned(),
                    descriptor: "()V".to_owned(),
                    attributes: Vec::new(),
                    code: None,
                })
                .chain(std::iter::once(crate::bytecode::MemberInfo {
                    access_flags: 0,
                    name: "numberOfLives".to_owned(),
                    descriptor: "()I".to_owned(),
                    attributes: Vec::new(),
                    code: Some(crate::bytecode::CodeAttribute {
                        max_stack: 1,
                        max_locals: 1,
                        code: vec![0x08, 0xac], // iconst_5; ireturn
                        exception_table: Vec::new(),
                        attributes: Vec::new(),
                        line_numbers: Vec::new(),
                    }),
                }))
                .collect(),
            attributes: Vec::new(),
            bootstrap_methods: Vec::new(),
        };
        assert!(is_compiled_multi_life_base(&class));
        assert_eq!(compiled_lives_limit(&class), Some(5));
    }

    #[test]
    fn detects_inherited_lives_and_a_subclass_override_without_names() {
        let dir = tempdir().unwrap();
        let base = dir.path().join("VitalBase.java");
        let child = dir.path().join("AscendedMob.java");
        fs::write(&base, r#"
            class VitalBase extends PathfinderMob {
                int getLivesCount() { return lives; }
                void setLivesCount(int value) { lives = value; }
                void takewayLife() { setLivesCount(getLivesCount() + 1); }
                boolean onFinalLife() { return getLivesCount() == numberOfLives(); }
                int numberOfLives() { return 10; }
                void save(CompoundTag tag) { tag.putInt("LivesUsed", lives); }
            }
        "#).unwrap();
        fs::write(&child, "class AscendedMob extends VitalBase { int numberOfLives() { return 25; } }").unwrap();
        let graph = ModGraph {
            root: dir.path().to_path_buf(), source_roots: vec![dir.path().to_path_buf()],
            class_files: BTreeMap::new(),
            java_files: BTreeMap::from([
                ("sample.VitalBase".to_owned(), base),
                ("sample.AscendedMob".to_owned(), child),
            ]),
            registrations: Vec::new(), entities: BTreeMap::new(), registry_names: BTreeMap::new(),
            field_registry: BTreeMap::new(),
            egg_colors: BTreeMap::new(),
            warnings: Vec::new(),
        };
        let plan = discover_multi_life_entities(&graph, &[mock_entity("AscendedMob")], "lostinfinity").unwrap();
        assert_eq!(plan.entities.len(), 1);
        assert_eq!(plan.entities[0].max_lives, 25);
        assert_eq!(plan.entities[0].source_class, "VitalBase");
    }

    #[test]
    fn recovers_dynamic_life_caps_from_persisted_entity_state() {
        let dir = tempdir().unwrap();
        let base = dir.path().join("LifeBase.java");
        let staged = dir.path().join("StagedMob.java");
        fs::write(&base, r#"
            class LifeBase extends PathfinderMob {
                int getLivesCount() { return lives; }
                void setLivesCount(int value) { lives = value; }
                void takewayLife() { setLivesCount(getLivesCount() + 1); }
                boolean onFinalLife() { return getLivesCount() == numberOfLives(); }
                int numberOfLives() { return 10; }
                void save(CompoundTag tag) { tag.putInt("LivesUsed", lives); }
            }
        "#).unwrap();
        fs::write(&staged, r#"
            class StagedMob extends LifeBase {
                int getStage() { return stage; }
                int numberOfLives() { return this.getStage() == 0 ? 2 : 5; }
                void save(CompoundTag tag) { tag.putInt("Stage", this.getStage()); }
            }
        "#).unwrap();
        let graph = ModGraph {
            root: dir.path().to_path_buf(),
            source_roots: vec![dir.path().to_path_buf()],
            class_files: BTreeMap::new(),
            java_files: BTreeMap::from([
                ("sample.LifeBase".to_owned(), base),
                ("sample.StagedMob".to_owned(), staged),
            ]),
            registrations: Vec::new(),
            entities: BTreeMap::new(),
            registry_names: BTreeMap::new(),
            field_registry: BTreeMap::new(),
            egg_colors: BTreeMap::new(),
            warnings: Vec::new(),
        };
        let plan = discover_multi_life_entities(&graph, &[mock_entity("StagedMob")], "lostinfinity").unwrap();
        assert_eq!(plan.entities[0].max_lives, 5);
        assert_eq!(
            plan.entities[0].max_lives_expression,
            "entity.getPersistentData().getInt(\"Stage\") == 0 ? 2 : 5"
        );
    }

    #[test]
    fn mutation_deviants_use_the_supermutation_runtime_key_for_dynamic_lives() {
        let source = r#"
            class EntityDeviantMob {
                private static final DataParameter<Integer> MUTATION;
                public int getMutation() {
                    return (Integer)this.dataManager.get(MUTATION);
                }
                public int numberOfLives() {
                    return this.getMutation() == 0 ? 2 : 5;
                }
                public void writeToNBT(NBTTagCompound tag) {
                    tag.setInteger("Mutation", this.getMutation());
                }
            }
        "#;
        let fields = persistent_getter_fields(source);
        assert_eq!(fields.get("getMutation").map(String::as_str), Some("modport_legacy_mutation"));
        assert_eq!(
            lives_expression(source, &fields).as_deref(),
            Some("entity.getPersistentData().getInt(\"modport_legacy_mutation\") == 0 ? 2 : 5")
        );
    }

    #[test]
    fn recovers_mutation_stage_limit_and_increment_from_source_helpers() {
        let source = r#"
            class GenericMutationBase {
                boolean atMaxMutation() { return this.getMutation() == 3; }
                void increaseMutation() { this.setMutation(this.getMutation() + 1); }
                int getMutation() { return mutation; }
                void setMutation(int value) { mutation = value; }
            }
        "#;
        assert_eq!(source_mutation_progression(source), Some((3, 1)));
        assert_eq!(source_mutation_progression(
            "class NotADev { boolean atMaxMutation(){return false;} void increaseMutation(){} }"
        ), None);
    }

    #[test]
    fn recovers_compiled_mutation_stage_limit_and_increment() {
        let class = ClassFile::parse(include_bytes!(
            "../../../tests/fixtures/lost-infinity-1.12.2/xol/lostinfinity/mob/entity/base/EntityDeviantMob.class"
        )).unwrap();
        assert_eq!(compiled_mutation_progression(&class), Some((3, 1)));
    }

    #[test]
    fn recovers_deviant_true_death_spawn_from_compiled_base_class() {
        let class = ClassFile::parse(include_bytes!(
            "../../../tests/fixtures/lost-infinity-1.12.2/xol/lostinfinity/mob/entity/base/EntityDeviantMob.class"
        )).unwrap();
        assert_eq!(
            compiled_final_death_spawn(&class),
            Some((
                "EntityAzross".to_owned(), 20, 10, true, true,
                Some(NativeFinalDeathParticle {
                    particle: "DRAGON_BREATH".to_owned(),
                    count: 10,
                    spread_x: 1.5,
                    spread_y: 0.3,
                    spread_z: 1.5,
                    speed: 0.15,
                }),
                Some(NativeFinalDeathChat {
                    message: "Prime Deviant Azross: Stop killing my kind!".to_owned(),
                    color: "DARK_AQUA".to_owned(),
                    radius: 25.0,
                }),
            ))
        );
    }

    #[test]
    fn attaches_compiled_deviant_true_death_spawn_to_registered_child_entities() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/lost-infinity-1.12.2/xol/lostinfinity");
        let base = root.join("mob/entity/base/EntityDeviantMob.class");
        let child = root.join("mob/entity/deviant/EntityDeviantPiglin.class");
        let graph = ModGraph {
            class_files: BTreeMap::from([
                ("EntityDeviantMob".to_owned(), base),
                ("EntityDeviantPiglin".to_owned(), child),
            ]),
            registry_names: BTreeMap::from([
                ("EntityAzross".to_owned(), "azross".to_owned()),
            ]),
            ..Default::default()
        };
        let mut entity = mock_entity("EntityDeviantMob");
        entity.class_name = "EntityDeviantPiglin".to_owned();
        entity.registry_name = "deviant_piglin".to_owned();

        let plan = discover_multi_life_entities(&graph, &[entity], "lostinfinity")
            .expect("compiled DeviantMob base inherits the multiple-lives contract");
        assert_eq!(plan.entities.len(), 1);
        let final_spawn = plan.entities[0].final_death_spawn.as_ref().unwrap();
        assert_eq!(plan.entities[0].mutation_progression, Some(NativeMutationProgression {
            entity_class: "EntityDeviantPiglin".to_owned(),
            maximum_stage: 3,
            increment: 1,
        }));
        let mutation_java = generate_multi_life_events_java("com.example", &plan);
        // The original EntityMultipleLives.updateLifeAction() is empty.
        // Stage changes belong to IDeviator.superMutateCreature, not final-life loss.
        assert!(!mutation_java.contains("mutation > 0 && mutation < 3"));
        assert!(!mutation_java.contains("setLegacyMutation(Math.min("));
        assert_eq!(final_spawn.registry_name, "azross");
        assert_eq!(final_spawn.chance_one_in, 20);
        assert_eq!(final_spawn.roll_value, 10);
        assert!(final_spawn.succeeds_when_equal);
        assert!(final_spawn.overworld_only);
        let particle = final_spawn.particle.as_ref().unwrap();
        assert_eq!(particle.particle, "DRAGON_BREATH");
        assert_eq!(particle.count, 10);
        assert_eq!(particle.spread_x, 1.5);
        assert_eq!(particle.spread_y, 0.3);
        assert_eq!(particle.spread_z, 1.5);
        assert_eq!(particle.speed, 0.15);
        let chat = final_spawn.chat.as_ref().unwrap();
        assert_eq!(chat.message, "Prime Deviant Azross: Stop killing my kind!");
        assert_eq!(chat.color, "DARK_AQUA");
        assert_eq!(chat.radius, 25.0);
    }

    #[test]
    fn recognizes_compiled_multi_lives_tameable_base_and_extra_life_runtime() {
        let class = ClassFile::parse(include_bytes!(
            "../../../tests/fixtures/lost-infinity-1.12.2/xol/lostinfinity/mob/entity/base/EntityMultiLivesTameable.class"
        )).unwrap();
        assert!(is_compiled_multi_life_base(&class));
        assert!(looks_like_multiple_life_base("EntityMultiLivesTameable"));
        let plan = NativeMultiLifePlan {
            entities: vec![NativeMultiLifeEntityPlan {
                registry_name: "pickle_man".to_owned(),
                source_class: "EntityMultiLivesTameable".to_owned(),
                max_lives: 1,
                max_lives_expression: "1".to_owned(),
                final_death_spawn: None,
                final_death_item_drops: Vec::new(),
                mutation_progression: None,
                minion_protection: None,
            }],
            detected_base_classes: vec!["EntityMultiLivesTameable".to_owned()],
            ozor_boss: None,
            droid_boss: None,
            vycellia_boss: None,
            cthulhu_boss: None,
        };
        let java = generate_multi_life_events_java("com.example", &plan);
        assert!(java.contains("EXTRA_LIVES_KEY"));
        assert!(java.contains("Math.max(0, entity.getPersistentData().getInt(EXTRA_LIVES_KEY))"));
    }


    #[test]
    fn discovers_vycellia_arena_spider_shield_and_limits_it_to_true_damage() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/lost-infinity-1.12.2/xol/lostinfinity");
        let child = root.join("mob/entity/boss/EntityVycellia.class");
        let graph = ModGraph {
            class_files: BTreeMap::from([("EntityVycellia".to_owned(), child)]),
            registry_names: BTreeMap::from([
                ("EntityDeviantSpider".to_owned(), "deviant_spider".to_owned()),
                ("EntityDeviantCaveSpider".to_owned(), "deviant_cave_spider".to_owned()),
            ]),
            ..Default::default()
        };
        let mut entity = mock_entity("EntityMultipleLives");
        entity.class_name = "EntityVycellia".to_owned();
        entity.registry_name = "vycellia".to_owned();

        let plan = discover_multi_life_entities(&graph, &[entity], "lostinfinity")
            .expect("compiled Vycellia inherits the multiple-lives contract");
        assert_eq!(plan.entities.len(), 1);
        assert_eq!(plan.entities[0].max_lives, 100);
        let shield = plan.entities[0].minion_protection.as_ref()
            .expect("the compiled arena spider shield should be recovered");
        assert_eq!(shield.minion_classes, ["EntityDeviantCaveSpider", "EntityDeviantSpider"]);
        assert_eq!(shield.minion_registry_names, ["deviant_cave_spider", "deviant_spider"]);
        assert_eq!(shield.arena_min, [-3, 60, -149]);
        assert_eq!(shield.arena_max, [52, 85, -36]);

        let java = generate_multi_life_events_java("com.example", &plan);
        assert!(java.contains("onIncomingDamage(LivingIncomingDamageEvent event)"));
        assert!(java.contains("event.getSource().getMsgId()"));
        assert!(java.contains("endsWith(\".true_damage\")"));
        assert!(java.contains("new AABB(-3D, 60D, -149D, 53D, 86D, -35D)"));
        assert!(java.contains("getEntitiesOfClass(LivingEntity.class, arena)"));
        assert!(java.contains("ModEntities.ENTITY_DEVIANT_CAVE_SPIDER.get()"));
        assert!(java.contains("ModEntities.ENTITY_DEVIANT_SPIDER.get()"));
        assert!(java.contains("event.setCanceled(true)"));
        let handler_doc = java.find("    /**\n     * Arena minion shields").unwrap();
        assert!(java[..handler_doc].trim_end().ends_with("\n    }"));
    }


    #[test]
    fn preserves_compiled_ozor_150_life_cap_in_generated_multi_life_runtime() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/lost-infinity-1.12.2/xol/lostinfinity");
        let class_path = root.join("mob/entity/boss/EntityOzor.class");
        let graph = ModGraph {
            class_files: BTreeMap::from([("EntityOzor".to_owned(), class_path)]),
            egg_colors: BTreeMap::new(),
            field_registry: BTreeMap::from([
                ("xol/lostinfinity/init/ItemInit#arenaCard".to_owned(), "arena_card".to_owned()),
            ]),
            ..Default::default()
        };
        let mut entity = mock_entity("EntityMultipleLives");
        entity.class_name = "EntityOzor".to_owned();
        entity.registry_name = "ozor".to_owned();

        let plan = discover_multi_life_entities(&graph, &[entity], "lostinfinity")
            .expect("Ozor should inherit the compiled multiple-lives contract");
        assert_eq!(plan.entities.len(), 1);
        assert_eq!(plan.entities[0].max_lives, 150);
        assert_eq!(plan.entities[0].max_lives_expression, "150");
        assert_eq!(plan.entities[0].final_death_item_drops, vec![
            NativeFinalDeathItemDrop { registry_name: "arena_card".to_owned(), count: 1 }
        ]);
        let ozor = plan.ozor_boss.as_ref().expect("compiled Ozor encounter should be recovered");
        assert_eq!(ozor.arena_min, [-3, 60, -149]);
        assert_eq!(ozor.arena_max, [52, 85, -36]);
        assert_eq!(ozor.max_fly_height, 10);
        assert_eq!(ozor.movement_retarget_ticks, 70);
        assert_eq!(ozor.movement_margin, 6);
        assert!((ozor.horizontal_acceleration - 0.03).abs() < 1e-9);
        assert!((ozor.vertical_acceleration - 0.02).abs() < 1e-9);
        assert_eq!(ozor.laser_intervals, [30, 50, 2]);
        assert_eq!(ozor.initial_fire_timer_ticks, 200);
        assert_eq!(ozor.fire_mode_durations, [300, 120, 200]);
        assert_eq!(ozor.mode_announcement_lead_ticks, 20);
        assert_eq!(ozor.illusion_start_cooldown_ticks, 100);
        assert_eq!(ozor.illusion_phase_ticks, 100);
        assert_eq!(ozor.illusion_reset_cooldown_ticks, 500);
        assert_eq!(ozor.protected_effect_ticks, 10);
        assert_eq!(ozor.illusion_decoy_count, 12);
        assert_eq!(ozor.illusion_margin, 16);


        let java = generate_multi_life_events_java("com.example", &plan);
        assert!(java.contains("int maxLives = 150"));
        assert!(java.contains("if (nextUsed >= maxLives && entity.level() instanceof ServerLevel)"));
        assert!(java.contains("entity.spawnAtLocation(new ItemStack(ModItems.ITEM_ARENA_CARD.get(), 1))"));
        assert!(java.contains("ModEntities.ENTITY_OZOR.get()"));
    }

    #[test]
    fn event_handler_runs_recovered_final_death_spawn_only_on_last_life() {
        let plan = NativeMultiLifePlan {
            entities: vec![NativeMultiLifeEntityPlan {
                registry_name: "deviant_piglin".to_owned(),
                source_class: "EntityMultipleLives".to_owned(),
                max_lives: 10,
                max_lives_expression: "10".to_owned(),
                final_death_spawn: Some(NativeFinalDeathSpawn {
                    registry_name: "azross".to_owned(),
                    chance_one_in: 20,
                    roll_value: 10,
                    succeeds_when_equal: true,
                    overworld_only: true,
                    particle: Some(NativeFinalDeathParticle {
                        particle: "DRAGON_BREATH".to_owned(),
                        count: 10, spread_x: 1.5, spread_y: 0.3, spread_z: 1.5, speed: 0.15,
                    }),
                    chat: Some(NativeFinalDeathChat {
                        message: "Prime Deviant Azross: Stop killing my kind!".to_owned(),
                        color: "DARK_AQUA".to_owned(),
                        radius: 25.0,
                    }),
                }),
                final_death_item_drops: Vec::new(),
                mutation_progression: None,
                minion_protection: None,
            }],
            detected_base_classes: vec!["EntityMultipleLives".to_owned()],
            ozor_boss: None,
            droid_boss: None,
            vycellia_boss: None,
            cthulhu_boss: None,
        };
        let java = generate_multi_life_events_java("com.example", &plan);
        assert!(java.contains("nextUsed >= maxLives"));
        assert!(java.contains("serverLevel.dimension() == Level.OVERWORLD"));
        assert!(java.contains("serverLevel.getRandom().nextInt(20) == 10"));
        assert!(java.contains("ModEntities.ENTITY_AZROSS.get().create(serverLevel)"));
        assert!(java.contains("serverLevel.addFreshEntity(finalDeathSpawn)"));
        assert!(java.contains("ParticleTypes.DRAGON_BREATH"));
        assert!(java.contains("sendParticles(ParticleTypes.DRAGON_BREATH"));
        assert!(java.contains("getBoundingBox().inflate(25D)"));
        assert!(java.contains("Prime Deviant Azross: Stop killing my kind!"));
        assert!(java.contains("ChatFormatting.DARK_AQUA"));
    }

    #[test]
    fn event_handler_binds_detected_entity_types_and_life_caps() {
        let plan = NativeMultiLifePlan {
            entities: vec![NativeMultiLifeEntityPlan {
                registry_name: "ancient_guardian".to_owned(),
                source_class: "VitalBase".to_owned(),
                max_lives: 7,
                max_lives_expression: "entity.getPersistentData().getInt(\"Stage\") == 0 ? 2 : 7".to_owned(),
                final_death_spawn: None,
                final_death_item_drops: Vec::new(),
                mutation_progression: None,
                minion_protection: None,
            }],
            detected_base_classes: vec!["VitalBase".to_owned()],
            ozor_boss: None,
            droid_boss: None,
            vycellia_boss: None,
            cthulhu_boss: None,
        };
        let java = generate_multi_life_events_java("com.example.ported", &plan);
        assert!(java.contains("ModEntities.ENTITY_ANCIENT_GUARDIAN.get()"));
        assert!(java.contains("int maxLives = entity.getPersistentData().getInt(\"Stage\") == 0 ? 2 : 7"));
        assert!(java.contains("Math.max(0, entity.getPersistentData().getInt(EXTRA_LIVES_KEY))"));
        assert!(java.contains("public static final String EXTRA_LIVES_KEY = \"modport_extra_lives\";"));
        assert!(java.contains("int nextUsed = used + 1;"));
        assert!(java.contains("putInt(LIVES_USED_KEY, nextUsed)"));
        assert!(java.contains("if (nextUsed < maxLives)"));
        assert!(!java.contains("if (used < maxLives)"));
        assert!(java.contains("event.setCanceled(true)"));
        assert!(java.contains("@EventBusSubscriber(modid = NeoForgeMod.MOD_ID, bus = EventBusSubscriber.Bus.GAME)"));
        assert!(java.contains("import net.neoforged.bus.api.SubscribeEvent;"));
        assert!(java.contains("@SubscribeEvent"));
        assert!(java.contains("public static void onLivingDeath(LivingDeathEvent event)"));
        assert!(java.contains("public static void removeLives(LivingEntity entity, int count)"));
        assert!(java.contains("entity.setHealth(0.0F);"));
        assert!(java.contains("entity.die(source);"));
        assert!(java.contains("if (entity.level().isClientSide) return;"));
    }
}
