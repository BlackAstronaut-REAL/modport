//! Bytecode-driven recovery for stationary area-effect entities summoned by items.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;

use crate::bytecode::{decode_instructions, ClassFile, ConstantValue};
use crate::conversion::combat::plan::NativeHeldItemReductionInput;

#[derive(Debug, Clone, serde::Serialize, PartialEq)]
pub struct NativeWorldSplitterRule {
    pub item_registry_name: String,
    pub entity_registry_name: String,
    pub source_entity_class: String,
    pub block_trace_range: u32,
    pub cooldown_ticks: u32,
    pub aura_radius: f64,
    pub aura_interval_ticks: u32,
    pub effect_duration_ticks: u32,
    pub ultraheavy_amplifier: u32,
    pub ultraheavy_effect: String,
    pub intangible_effect: String,
    pub phased_effect: String,
    pub lifetime_ticks: u32,
    pub sound_registry_name: Option<String>,
    pub sound_interval_ticks: Option<u32>,
    pub sound_category: String,
    pub sound_volume: f32,
    pub sound_pitch_base: f32,
    pub sound_pitch_random_range: f32,
}

fn member_reference(
    class: &ClassFile,
    instruction: &crate::bytecode::Instruction,
) -> Option<(String, String, String)> {
    if !matches!(instruction.opcode, 0xb2 | 0xb3 | 0xb4 | 0xb5 | 0xb6 | 0xb7 | 0xb8 | 0xb9)
        || instruction.operands.len() < 2
    {
        return None;
    }
    let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
    class.member_reference(index)
}

fn constant_index(instruction: &crate::bytecode::Instruction) -> Option<u16> {
    match instruction.opcode {
        0x12 => instruction.operands.first().map(|value| *value as u16),
        0x13 | 0x14 if instruction.operands.len() >= 2 =>
            Some(u16::from_be_bytes([instruction.operands[0], instruction.operands[1]])),
        _ => None,
    }
}

fn integer_constant(
    class: &ClassFile,
    instruction: &crate::bytecode::Instruction,
) -> Option<i32> {
    match instruction.opcode {
        0x02 => Some(-1),
        0x03..=0x08 => Some((instruction.opcode - 0x03) as i32),
        0x10 => instruction.operands.first().map(|value| *value as i8 as i32),
        0x11 if instruction.operands.len() >= 2 =>
            Some(i16::from_be_bytes([instruction.operands[0], instruction.operands[1]]) as i32),
        0x12 | 0x13 => match class.constant(constant_index(instruction)?)? {
            ConstantValue::Integer(value) => Some(value),
            _ => None,
        },
        _ => None,
    }
}

fn double_constant(
    class: &ClassFile,
    instruction: &crate::bytecode::Instruction,
) -> Option<f64> {
    match instruction.opcode {
        0x14 => match class.constant(constant_index(instruction)?)? {
            ConstantValue::Double(value) => Some(value),
            _ => None,
        },
        _ => None,
    }
}

fn float_constant(
    class: &ClassFile,
    instruction: &crate::bytecode::Instruction,
) -> Option<f32> {
    let value = match instruction.opcode {
        0x0b => 0.0,
        0x0c => 1.0,
        0x0d => 2.0,
        0x12 | 0x13 => match class.constant(constant_index(instruction)?)? {
            ConstantValue::Float(value) => value,
            _ => return None,
        },
        _ => return None,
    };
    value.is_finite().then_some(value)
}
fn numeric_argument_constant(
    class: &ClassFile,
    instructions: &[crate::bytecode::Instruction],
    index: usize,
) -> Option<f64> {
    let instruction = instructions.get(index)?;
    if let Some(value) = double_constant(class, instruction) { return Some(value); }
    if let Some(value) = float_constant(class, instruction) { return Some(value as f64); }
    if let Some(value) = integer_constant(class, instruction) { return Some(value as f64); }
    match instruction.opcode {
        0x87 => index.checked_sub(1).and_then(|previous| instructions.get(previous))
            .and_then(|previous| integer_constant(class, previous)).map(|value| value as f64),
        0x8d => index.checked_sub(1).and_then(|previous| instructions.get(previous))
            .and_then(|previous| float_constant(class, previous)).map(|value| value as f64),
        _ => None,
    }
}


fn string_constant(
    class: &ClassFile,
    instruction: &crate::bytecode::Instruction,
) -> Option<String> {
    if !matches!(instruction.opcode, 0x12 | 0x13) { return None; }
    match class.constant(constant_index(instruction)?)? {
        ConstantValue::String(value) => Some(value),
        _ => None,
    }
}

/// Resolve a SoundEvent's registry path from its static field initializer when that class
/// is present. Compiled-only fixture inputs may omit the registry class, so callers
/// provide a stable field-name fallback in that case.
fn sound_event_registry_name(
    class_files: &BTreeMap<String, PathBuf>,
    owner: &str,
    field: &str,
) -> Option<String> {
    let path = class_files.get(simple_class_name(owner))?;
    let bytes = fs::read(path).ok()?;
    let class = ClassFile::parse(&bytes).ok()?;
    let instructions = method_instructions(&class, &["<clinit>"])?;
    let owner_simple = simple_class_name(owner);
    let mut last_string = None;

    for instruction in &instructions {
        if let Some(value) = string_constant(&class, instruction) {
            last_string = Some(value);
        } else if instruction.opcode == 0xb3 {
            let Some((field_owner, field_name, descriptor)) = member_reference(&class, instruction) else {
                continue;
            };
            if simple_class_name(&field_owner) == owner_simple
                && field_name == field
                && descriptor.contains("SoundEvent")
            {
                if let Some(value) = last_string.take() {
                    let value = value.trim().trim_matches('/').to_owned();
                    if !value.is_empty() { return Some(value); }
                }
            }
        }
    }
    None
}

/// Recover the periodic sound played by a compiled stationary entity. The event field
/// comes from the entity's SoundEvent reference; interval and volume/pitch are read
/// from the guarded playSound call rather than inferred from an item name.
fn sound_profile(
    class: &ClassFile,
    instructions: &[crate::bytecode::Instruction],
    class_files: &BTreeMap<String, PathBuf>,
) -> (Option<String>, Option<u32>, String, f32, f32, f32) {
    let Some(sound_call_index) = instructions.iter().position(|instruction| {
        member_reference(class, instruction).is_some_and(|(_, name, descriptor)| {
            matches!(name.as_str(), "func_184133_a" | "playSound")
                && descriptor.contains("SoundEvent")
        })
    }) else {
        return (None, None, "BLOCKS".to_owned(), 1.0, 1.0, 0.0);
    };

    let sound_field = instructions[..sound_call_index].iter().enumerate().rev().find_map(
        |(index, instruction)| {
            if instruction.opcode != 0xb2 { return None; }
            let (owner, field, descriptor) = member_reference(class, instruction)?;
            descriptor.contains("SoundEvent").then_some((index, owner, field))
        },
    );
    let Some((_, owner, field)) = sound_field else {
        return (None, None, "BLOCKS".to_owned(), 1.0, 1.0, 0.0);
    };

    let registry_name = sound_event_registry_name(class_files, &owner, &field)
        .unwrap_or_else(|| field.to_ascii_lowercase());
    let sound_category = instructions[..sound_call_index].iter().rev().find_map(|instruction| {
        if instruction.opcode != 0xb2 { return None; }
        let (category_owner, category_field, descriptor) = member_reference(class, instruction)?;
        (descriptor.contains("SoundCategory")
            && simple_class_name(&category_owner) == "SoundCategory")
            .then_some(category_field)
    }).unwrap_or_else(|| "BLOCKS".to_owned());

    let sound_interval_ticks = instructions[..sound_call_index].iter().rposition(
        |instruction| instruction.opcode == 0x70, // irem
    ).and_then(|modulo_index| {
        instructions[..modulo_index].iter().rev().take(4)
            .find_map(|instruction| integer_constant(class, instruction))
    }).and_then(|value| u32::try_from(value).ok())
        .filter(|value| (1..=20_000).contains(value));

    let random_index = instructions[..sound_call_index].iter().rposition(|instruction| {
        member_reference(class, instruction)
            .is_some_and(|(_, name, _)| name == "nextFloat")
    });
    let constants = instructions[..sound_call_index].iter().enumerate()
        .filter_map(|(index, instruction)| {
            float_constant(class, instruction).map(|value| (index, value))
        }).collect::<Vec<_>>();

    let (sound_volume, sound_pitch_base) = if let Some(random_index) = random_index {
        let pitch = constants.iter().rev().find(|(index, _)| *index < random_index);
        let volume = pitch.and_then(|(pitch_index, _)| {
            constants.iter().rev().find(|(index, _)| *index < *pitch_index)
        });
        (
            volume.map(|(_, value)| *value).unwrap_or(1.0),
            pitch.map(|(_, value)| *value).unwrap_or(1.0),
        )
    } else {
        (
            constants.get(constants.len().saturating_sub(2)).map(|(_, value)| *value).unwrap_or(1.0),
            constants.last().map(|(_, value)| *value).unwrap_or(1.0),
        )
    };
    let sound_pitch_random_range = if random_index.is_some()
        && instructions[random_index.unwrap() + 1..sound_call_index].iter()
            .any(|instruction| instruction.opcode == 0x62) // fadd
    {
        1.0
    } else {
        0.0
    };

    (
        Some(registry_name),
        sound_interval_ticks,
        sound_category,
        sound_volume,
        sound_pitch_base,
        sound_pitch_random_range,
    )
}

fn simple_class_name(value: &str) -> &str {
    value.rsplit(|ch| ch == '/' || ch == '.' || ch == '$').next().unwrap_or(value)
}

fn method_instructions<'a>(
    class: &'a ClassFile,
    names: &[&str],
) -> Option<Vec<crate::bytecode::Instruction>> {
    let method = class.methods.iter().find(|method| names.contains(&method.name.as_str()))?;
    let code = method.code.as_ref()?;
    decode_instructions(&code.code).ok()
}

fn cooldown_ticks(class: &ClassFile) -> Option<u32> {
    let method = class.methods.iter().find(|method| {
        method.name == "getCooldown" && method.descriptor == "()I"
    })?;
    let code = method.code.as_ref()?;
    decode_instructions(&code.code).ok()?.iter().rev()
        .find_map(|instruction| integer_constant(class, instruction))
        .filter(|value| (50..=3_600_000).contains(value))
        .map(|millis| ((millis + 49) / 50) as u32)
}

fn trace_target_class(
    class: &ClassFile,
    instructions: &[crate::bytecode::Instruction],
) -> Option<(usize, String, u32)> {
    let trace_index = instructions.iter().position(|instruction| {
        member_reference(class, instruction).is_some_and(|(_, name, descriptor)| {
            name == "simpleBlockTrace"
                && descriptor.contains("EntityLivingBase")
                && descriptor.ends_with("CustomRayTraceResult;")
        })
    })?;
    let range = instructions[..trace_index].iter().rev().take(8)
        .filter_map(|instruction| integer_constant(class, instruction))
        .find(|value| (1..=200).contains(value))? as u32;
    let entity_class = instructions.iter().skip(trace_index + 1).find_map(|instruction| {
        if instruction.opcode != 0xbb { return None; }
        let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
        class.class_name(index).map(str::to_owned)
    })?;
    Some((trace_index, entity_class, range))
}

fn aura_radius(
    class: &ClassFile,
    instructions: &[crate::bytecode::Instruction],
) -> Option<f64> {
    for (index, instruction) in instructions.iter().enumerate() {
        let Some((_, name, descriptor)) = member_reference(class, instruction) else { continue; };
        if !matches!(name.as_str(), "func_186662_g" | "grow" | "inflate")
            || !descriptor.starts_with("(D)")
        {
            continue;
        }
        if let Some(value) = instructions[..index].iter().enumerate().rev().take(8)
            .find_map(|(argument_index, _)| {
                numeric_argument_constant(class, instructions, argument_index)
                    .filter(|value| value.is_finite() && *value > 0.0 && *value <= 64.0)
            })
        {
            return Some(value);
        }
    }
    None
}

fn modulo_intervals(
    class: &ClassFile,
    instructions: &[crate::bytecode::Instruction],
) -> BTreeSet<u32> {
    instructions.iter().enumerate().filter_map(|(index, instruction)| {
        if instruction.opcode != 0x70 { return None; } // irem
        instructions[..index].iter().rev().take(8)
            .filter_map(|candidate| integer_constant(class, candidate))
            .find(|value| (1..=200).contains(value))
            .and_then(|value| u32::try_from(value).ok())
    }).collect()
}

fn effects_and_amplifier(
    class: &ClassFile,
    instructions: &[crate::bytecode::Instruction],
    effect_registry_names: &BTreeMap<String, String>,
) -> Option<(String, String, String, u32, u32)> {
    let mut effect_fields = BTreeSet::<String>::new();
    for instruction in instructions.iter().filter(|instruction| instruction.opcode == 0xb2) {
        if let Some((_, field, descriptor)) = member_reference(class, instruction) {
            if descriptor == "Lnet/minecraft/potion/Potion;" {
                effect_fields.insert(field);
            }
        }
    }
    let ultraheavy = effect_fields.iter().find(|field| field.eq_ignore_ascii_case("ULTRAHEAVY"))?.clone();
    let intangible = effect_fields.iter().find(|field| field.eq_ignore_ascii_case("INTANGIBLE"))?.clone();
    let phased = effect_fields.iter().find(|field| field.eq_ignore_ascii_case("PHASED"))?.clone();

    let ultraheavy_effect = effect_registry_names.get(&ultraheavy)?.clone();
    let intangible_effect = effect_registry_names.get(&intangible)?.clone();
    let phased_effect = effect_registry_names.get(&phased)?.clone();

    let constructor = instructions.iter().enumerate().find(|(_, instruction)| {
        member_reference(class, instruction).is_some_and(|(_, name, descriptor)| {
            name == "<init>" && descriptor == "(Lnet/minecraft/potion/Potion;II)V"
        })
    })?.0;
    let values = instructions[..constructor].iter().rev().take(8)
        .filter_map(|instruction| integer_constant(class, instruction))
        .take(2).collect::<Vec<_>>();
    if values.len() != 2 { return None; }
    let amplifier = u32::try_from(values[0]).ok()?;
    let duration = u32::try_from(values[1]).ok()?;
    if duration == 0 || duration > 12_000 || amplifier > 255 { return None; }
    Some((ultraheavy_effect, intangible_effect, phased_effect, duration, amplifier))
}

/// Recover the item->stationary-entity summon and the entity's potion aura.
/// Registry IDs and potion IDs come from the ordinary discovery maps.
pub fn discover_compiled_world_splitters(
    items: &[NativeHeldItemReductionInput],
    class_files: &BTreeMap<String, PathBuf>,
    entity_registry_names: &BTreeMap<String, String>,
    effect_registry_names: &BTreeMap<String, String>,
) -> Vec<NativeWorldSplitterRule> {
    let mut recovered = Vec::new();
    for item in items {
        let item_class_name = simple_class_name(&item.class_name);
        let Some(item_path) = class_files.get(item_class_name) else { continue; };
        let Ok(item_bytes) = fs::read(item_path) else { continue; };
        let Ok(item_class) = ClassFile::parse(&item_bytes) else { continue; };
        let Some(use_instructions) = method_instructions(
            &item_class, &["func_77659_a", "use"]
        ) else { continue; };
        let Some((trace_index, target_class, block_trace_range)) =
            trace_target_class(&item_class, &use_instructions)
        else { continue; };
        let _ = trace_index;
        let target_simple = simple_class_name(&target_class);
        let Some(target_registry_name) = entity_registry_names.get(target_simple) else { continue; };
        let Some(target_path) = class_files.get(target_simple) else { continue; };
        let Ok(target_bytes) = fs::read(target_path) else { continue; };
        let Ok(target_class) = ClassFile::parse(&target_bytes) else { continue; };
        let Some(tick_instructions) = method_instructions(
            &target_class, &["func_70636_d", "aiStep", "tick"]
        ) else { continue; };

        let radius = aura_radius(&target_class, &tick_instructions);
        let intervals = modulo_intervals(&target_class, &tick_instructions);
        let Some(aura_interval_ticks) = intervals.iter().copied()
            .find(|value| (1..=20).contains(value)) else { continue; };
        let Some(aura_radius) = radius else { continue; };
        let Some(lifetime_ticks) = tick_instructions.iter()
            .filter_map(|instruction| integer_constant(&target_class, instruction))
            .filter(|value| *value >= 200 && *value <= 1_200)
            .max()
            .and_then(|value| u32::try_from(value).ok())
        else { continue; };
        let Some((ultraheavy_effect, intangible_effect, phased_effect,
            effect_duration_ticks, ultraheavy_amplifier)) =
            effects_and_amplifier(&target_class, &tick_instructions, effect_registry_names)
        else { continue; };
        let Some(cooldown_ticks) = cooldown_ticks(&item_class) else { continue; };
        let (
            sound_registry_name,
            sound_interval_ticks,
            sound_category,
            sound_volume,
            sound_pitch_base,
            sound_pitch_random_range,
        ) = sound_profile(&target_class, &tick_instructions, class_files);

        recovered.push(NativeWorldSplitterRule {
            item_registry_name: item.registry_name.rsplit(':').next()
                .unwrap_or(&item.registry_name).to_owned(),
            entity_registry_name: target_registry_name.rsplit(':').next()
                .unwrap_or(target_registry_name).to_owned(),
            source_entity_class: target_simple.to_owned(),
            block_trace_range,
            cooldown_ticks,
            aura_radius,
            aura_interval_ticks,
            effect_duration_ticks,
            ultraheavy_amplifier,
            ultraheavy_effect,
            intangible_effect,
            phased_effect,
            lifetime_ticks,
            sound_registry_name,
            sound_interval_ticks,
            sound_category,
            sound_volume,
            sound_pitch_base,
            sound_pitch_random_range,
        });
    }
    recovered.sort_by(|left, right| left.item_registry_name.cmp(&right.item_registry_name));
    recovered.dedup_by(|left, right| left.item_registry_name == right.item_registry_name);
    recovered
}
