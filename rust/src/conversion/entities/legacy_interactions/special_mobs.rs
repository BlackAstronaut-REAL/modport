//! Source and compiled recovery for mutation-capable and special legacy mobs.
//!
//! This family recognizes deviator/analyzer items, mutation attack scaling,
//! supermutation AI, sound cues, and inherited behavior contracts.

use super::*;

pub(super) fn resolve_deviator_transforms(classes: &BTreeMap<String, JavaClassSource>) -> Vec<LegacyEntityTransform> {
    let Some(source) = classes.values().find(|class| {
        class.source.contains("deviateCreature")
            && class.source.contains("getDeviant")
            && class.source.contains("superMutateCreature")
    }) else {
        return Vec::new();
    };
    let Some(body) = first_method_body(&source.source, &["getDeviant"]) else {
        return Vec::new();
    };
    let expression = crate::parsing::regex_cache::cached_regex(
        r"instanceof\s+([A-Za-z_$][A-Za-z0-9_$.]*)[\s\S]{0,260}?\bnew\s+([A-Za-z_$][A-Za-z0-9_$.]*)\s*\("
    ).expect("deviant transform regex");
    let mut transforms = Vec::new();
    for capture in expression.captures_iter(&body) {
        let Some(from) = capture.get(1).map(|value| value.as_str().rsplit('.').next().unwrap_or(value.as_str())) else { continue };
        let Some(to) = capture.get(2).map(|value| value.as_str().rsplit('.').next().unwrap_or(value.as_str())) else { continue };
        if from == "Entity" || to == "Entity" || !from.starts_with("Entity") || !to.starts_with("Entity") {
            continue;
        }
        transforms.push(LegacyEntityTransform {
            source_entity_class: from.to_owned(),
            replacement_entity_class: to.to_owned(),
        });
    }
    transforms.sort_by(|a, b| a.source_entity_class.cmp(&b.source_entity_class));
    transforms.dedup_by(|a, b| {
        a.source_entity_class == b.source_entity_class
            && a.replacement_entity_class == b.replacement_entity_class
    });
    transforms
}

pub(super) fn parse_linear_mutation_expression(expression: &str) -> Option<(f64, f64)> {
    let linear = crate::parsing::regex_cache::cached_regex(
        r"(?is)^\s*(-?(?:\d+(?:\.\d+)?|\.\d+))[fFdD]?\s*([+-])\s*((?:\d+(?:\.\d+)?|\.\d+))?[fFdD]?\s*\*?\s*(?:\(\s*(?:double|int|float)\s*\)\s*)?(?:this\s*\.\s*)?getMutation\s*\(\s*\)\s*$"
    ).ok()?;
    let capture = linear.captures(expression.trim())?;
    let base = capture.get(1)?.as_str().parse::<f64>().ok()?;
    let scale = capture.get(3).and_then(|value| value.as_str().parse::<f64>().ok()).unwrap_or(1.0);
    let scale = if capture.get(2)?.as_str() == "-" { -scale } else { scale };
    (base.is_finite() && scale.is_finite()).then_some((base, scale))
}

pub(super) fn legacy_float_attack_factory(source: &str) -> Option<LegacyRangedProjectileFactory> {
    let constructor = crate::parsing::regex_cache::cached_regex(
        r"(?is)\bnew\s+([A-Za-z_$][A-Za-z0-9_$.]*)\s*\("
    ).ok()?;
    for body in method_bodies(source, "createShootAI") {
        for capture in constructor.captures_iter(&body) {
            let class_name = capture.get(1)?.as_str().rsplit('.').next()?.to_owned();
            if class_name == "EntityAIFloatAttack" {
                continue;
            }
            let call = capture.get(0)?;
            let open = call.end().checked_sub(1)?;
            let (arguments, _) = crate::source::java::extract_balanced(&body, open, '(', ')').ok()?;
            let arguments = crate::source::java::split_top_level(&arguments, ',')
                .into_iter().map(|argument| argument.trim().to_owned()).collect::<Vec<_>>();
            let numeric_tail = arguments.iter().skip(5).filter_map(|argument| {
                let value = argument.trim()
                    .trim_end_matches(|ch: char| matches!(ch, 'f' | 'F' | 'd' | 'D'));
                value.parse::<f64>().ok()
                    .filter(|value| value.is_finite() && (0.0..=1024.0).contains(value))
                    .map(|value| value.round() as i32)
            }).collect::<Vec<_>>();
            let damage_divisor = (numeric_tail.len() >= 2)
                .then(|| numeric_tail[numeric_tail.len() - 2])
                .filter(|value| *value > 0);
            let explosion_power = numeric_tail.last().copied()
                .filter(|value| (0..=16).contains(value));
            return Some(LegacyRangedProjectileFactory {
                class_name, explosion_power, damage_divisor, arguments,
            });
        }
    }
    None
}

pub(super) fn legacy_float_attack_sound_profile(source: &str) -> (Option<String>, Option<String>) {
    let constructor = crate::parsing::regex_cache::cached_regex(
        r"(?is)\bnew\s+(?:[A-Za-z_$][A-Za-z0-9_$.]*\.)?EntityAIFloatAttack\s*\("
    ).ok();
    let Some(constructor) = constructor else { return (None, None); };
    for body in method_bodies(source, "createShootAI") {
        let Some(call) = constructor.find(&body) else { continue; };
        let Some(open) = call.end().checked_sub(1) else { continue; };
        let Ok((arguments, _)) = crate::source::java::extract_balanced(&body, open, '(', ')') else { continue; };
        let arguments = crate::source::java::split_top_level(&arguments, ',');
        let sound = |index: usize| -> Option<String> {
            let value = arguments.get(index)?.trim();
            (value.contains("SoundEvents.") || value.contains("SoundInit."))
                .then(|| value.to_owned())
        };
        // The six-argument overload is (mob, factory, delay, distance, pre-shot, shot).
        // The common four-argument overload is (mob, factory, shot, delay).
        return match arguments.len() {
            6.. => (sound(4), sound(5)),
            5 => (None, sound(4)),
            4 | 3 => (None, sound(2)),
            2 => (
                Some("SoundEvents.field_187559_bL".to_owned()),
                Some("SoundEvents.field_187557_bK".to_owned())
            ),
            _ => (None, None),
        };
    }
    (None, None)
}

pub(super) fn legacy_float_attack_delay_default(source: &str) -> Option<f64> {
    let constructor = crate::parsing::regex_cache::cached_regex(
        r"(?is)\bnew\s+(?:[A-Za-z_$][A-Za-z0-9_$.]*\.)?EntityAIFloatAttack\s*\("
    ).ok()?;
    for body in method_bodies(source, "createShootAI") {
        let Some(call) = constructor.find(&body) else { continue };
        let open = call.end().checked_sub(1)?;
        let (arguments, _) = crate::source::java::extract_balanced(&body, open, '(', ')').ok()?;
        let arguments = crate::source::java::split_top_level(&arguments, ',');
        let delay = match arguments.len() {
            0..=3 => "20",
            4 => arguments.get(3)?.trim(),
            _ => arguments.get(2)?.trim(),
        };
        let value = delay.trim_end_matches(|ch: char| matches!(ch, 'f' | 'F' | 'd' | 'D'))
            .trim().parse::<f64>().ok()?;
        if value.is_finite() && (1.0..=1200.0).contains(&value) {
            return Some(value);
        }
    }
    None
}

pub(super) fn supermutation_ai_behavior(
    entity_class: &str,
    source: &str,
) -> Option<LegacySupermutationAiBehavior> {
    let body = first_method_body(source, &["updateSupermutationAI"])?;
    let speed_setter = crate::parsing::regex_cache::cached_regex(
        r"(?is)(?:field_111263_d|MOVEMENT_SPEED)[^;{}]*?(?:func_111128_a|setBaseValue)\s*\(\s*([^;]+?)\s*\)\s*;"
    ).ok()?;
    let movement_speed = speed_setter.captures(&body)
        .and_then(|capture| capture.get(1))
        .and_then(|expression| parse_linear_mutation_expression(expression.as_str()));
    let attack_delay = crate::parsing::regex_cache::cached_regex(r"(?is)\bupdateDelay\s*\(\s*([^;]+?)\s*\)\s*;").ok()?
        .captures(&body)
        .and_then(|capture| capture.get(1))
        .and_then(|expression| parse_linear_mutation_expression(expression.as_str()));
    if movement_speed.is_none() && attack_delay.is_none() {
        return None;
    }
    let ranged_projectile_factory = legacy_float_attack_factory(source);
    let (ranged_before_shoot_sound, ranged_attack_sound) =
        legacy_float_attack_sound_profile(source);
    Some(LegacySupermutationAiBehavior {
        entity_class: entity_class.to_owned(),
        movement_speed_base: movement_speed.map(|value| value.0),
        movement_speed_per_mutation: movement_speed.map(|value| value.1),
        ranged_attack_delay_base: attack_delay.map(|value| value.0),
        ranged_attack_delay_per_mutation: attack_delay.map(|value| value.1),
        ranged_attack_delay_default: attack_delay.and_then(|_| legacy_float_attack_delay_default(source)),
        ranged_projectile_class: ranged_projectile_factory.as_ref().map(|factory| factory.class_name.clone()),
        ranged_projectile_explosion_power: ranged_projectile_factory.as_ref().and_then(|factory| factory.explosion_power),
        ranged_projectile_damage_divisor: ranged_projectile_factory.as_ref().and_then(|factory| factory.damage_divisor),
        ranged_projectile_factory_arguments: ranged_projectile_factory.map(|factory| factory.arguments).unwrap_or_default(),
        ranged_attack_sound,
        ranged_before_shoot_sound,
    })
}

pub(super) fn parse_target_max_health_fraction(expression: &str) -> Option<(f64, f64)> {
    let fraction = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(?:getMaxHealth|func_110138_aP)\s*\(\s*\)\s*\*\s*\((.*)\)\s*$"
    ).ok()?;
    let inner = fraction.captures(expression)?.get(1)?.as_str();
    parse_linear_mutation_expression(inner)
}

pub(super) fn source_mutation_attack_behavior(entity_class: &str, source: &str) -> Option<LegacyMutationAttackBehavior> {
    let max_health_call = crate::parsing::regex_cache::cached_regex(r"(?is)\bdealMaxHealth\s*\(").ok()?;
    let true_damage_call = crate::parsing::regex_cache::cached_regex(r"(?is)\bdealTrueDamage\s*\(").ok()?;
    for name in ["func_70652_k", "attackEntityAsMob", "doHurtTarget", "hitEntity", "hit"] {
        for body in method_bodies(source, name) {
            let mut calls = max_health_call.find_iter(&body)
                .map(|matched| (matched.start(), matched.end(), false))
                .chain(true_damage_call.find_iter(&body)
                    .map(|matched| (matched.start(), matched.end(), true)))
                .collect::<Vec<_>>();
            calls.sort_by_key(|call| call.0);
            for (_, end, deals_true_damage) in calls {
                let open = end.checked_sub(1)?;
                let (arguments, _) = crate::source::java::extract_balanced(&body, open, '(', ')').ok()?;
                let arguments = crate::source::java::split_top_level(&arguments, ',');
                let expression = arguments.get(2)?.trim();
                let parsed = if deals_true_damage {
                    parse_target_max_health_fraction(expression)
                } else {
                    parse_linear_mutation_expression(expression).or_else(|| {
                        expression.trim_end_matches(|ch: char| matches!(ch, 'f' | 'F' | 'd' | 'D'))
                            .trim().parse::<f64>().ok().map(|base| (base, 0.0))
                    })
                };
                let Some((base, per_mutation)) = parsed else { continue; };
                return Some(LegacyMutationAttackBehavior {
                    entity_class: entity_class.to_owned(),
                    divisor_base: base,
                    divisor_per_mutation: per_mutation,
                    deals_true_damage,
                });
            }
        }
    }
    None
}

pub(super) fn compiled_numeric_constant(class: &ClassFile, instruction: &crate::bytecode::Instruction) -> Option<f64> {
    match instruction.opcode {
        0x02..=0x08 => Some((instruction.opcode as i32 - 0x03) as f64),
        0x0b..=0x0d => Some((instruction.opcode as i32 - 0x0b) as f64),
        0x10 => instruction.operands.first().map(|value| *value as i8 as f64),
        0x11 => Some(i16::from_be_bytes([
            *instruction.operands.first()?, *instruction.operands.get(1)?
        ]) as f64),
        0x12 | 0x13 | 0x14 => {
            let index = if instruction.opcode == 0x12 {
                *instruction.operands.first()? as u16
            } else {
                u16::from_be_bytes([*instruction.operands.first()?, *instruction.operands.get(1)?])
            };
            match class.constant(index)? {
                ConstantValue::Integer(value) => Some(value as f64),
                ConstantValue::Float(value) => Some(value as f64),
                ConstantValue::Long(value) => Some(value as f64),
                ConstantValue::Double(value) => Some(value),
                _ => None,
            }
        }
        _ => None,
    }
}

pub(super) fn compiled_integer_constant(class: &ClassFile, instruction: &crate::bytecode::Instruction) -> Option<i32> {
    match instruction.opcode {
        0x02..=0x08 => Some(instruction.opcode as i32 - 0x03),
        0x10 => instruction.operands.first().map(|value| *value as i8 as i32),
        0x11 => Some(i16::from_be_bytes([
            *instruction.operands.first()?, *instruction.operands.get(1)?
        ]) as i32),
        0x12 | 0x13 => {
            let index = if instruction.opcode == 0x12 {
                *instruction.operands.first()? as u16
            } else {
                u16::from_be_bytes([*instruction.operands.first()?, *instruction.operands.get(1)?])
            };
            match class.constant(index)? {
                ConstantValue::Integer(value) => Some(value),
                _ => None,
            }
        }
        _ => None,
    }
}

pub(super) fn compiled_mutation_attack_behavior(
    entity_class: &str,
    class: &ClassFile,
) -> Option<LegacyMutationAttackBehavior> {
    for method in &class.methods {
        if !matches!(
            method.name.as_str(),
            "func_70652_k" | "attackEntityAsMob" | "doHurtTarget" | "hitEntity" | "hit"
        ) {
            continue;
        }
        let Some(code) = method.code.as_ref() else { continue; };
        let Ok(instructions) = decode_instructions(&code.code) else { continue; };

        let true_damage_index = instructions.iter().enumerate().find_map(|(index, instruction)| {
            if !matches!(instruction.opcode, 0xb6..=0xb9) { return None; }
            let reference = u16::from_be_bytes([
                *instruction.operands.first()?, *instruction.operands.get(1)?
            ]);
            class.member_reference(reference)
                .is_some_and(|(_, name, _)| name == "dealTrueDamage")
                .then_some(index)
        });
        if let Some(damage_index) = true_damage_index {
            let reads_max_health = instructions[..damage_index].iter().any(|instruction| {
                if !matches!(instruction.opcode, 0xb6..=0xb9) { return false; }
                let Some(bytes) = instruction.operands.get(0..2) else { return false; };
                class.member_reference(u16::from_be_bytes([bytes[0], bytes[1]]))
                    .is_some_and(|(_, name, _)| name == "getMaxHealth" || name == "func_110138_aP")
            });
            if reads_max_health {
                if let Some((base, per_mutation)) =
                    compiled_linear_mutation_expression(class, &instructions, damage_index)
                {
                    return Some(LegacyMutationAttackBehavior {
                        entity_class: entity_class.to_owned(),
                        divisor_base: base,
                        divisor_per_mutation: per_mutation,
                        deals_true_damage: true,
                    });
                }
            }
        }

        let has_mutation_state = instructions.iter().any(|instruction| {
            if !matches!(instruction.opcode, 0xb6..=0xb9) { return false; }
            let Some(bytes) = instruction.operands.get(0..2) else { return false; };
            class.member_reference(u16::from_be_bytes([bytes[0], bytes[1]]))
                .is_some_and(|(_, name, _)| name == "getMutation")
        });
        if !has_mutation_state {
            let fixed_damage_index = instructions.iter().enumerate().find_map(|(index, instruction)| {
                if !matches!(instruction.opcode, 0xb6..=0xb9) { return None; }
                let bytes = instruction.operands.get(0..2)?;
                let (_, name, descriptor) =
                    class.member_reference(u16::from_be_bytes([bytes[0], bytes[1]]))?;
                (name == "dealMaxHealth" && descriptor.split(')').next().is_some_and(|args| args.ends_with('I')))
                    .then_some(index)
            });
            if let Some(damage_index) = fixed_damage_index {
                let divisor = instructions[..damage_index].iter().rev().take(10)
                    .find_map(|instruction| compiled_integer_constant(class, instruction))
                    .filter(|value| (1..=4096).contains(value));
                if let Some(divisor) = divisor {
                    return Some(LegacyMutationAttackBehavior {
                        entity_class: entity_class.to_owned(),
                        divisor_base: divisor as f64,
                        divisor_per_mutation: 0.0,
                        deals_true_damage: false,
                    });
                }
            }
        }

        let mutation_index = instructions.iter().position(|instruction| {
            matches!(instruction.opcode, 0xb6..=0xb9)
                && u16::from_be_bytes([
                    *instruction.operands.first().unwrap_or(&0),
                    *instruction.operands.get(1).unwrap_or(&0)
                ])
                .checked_sub(0)
                .and_then(|index| class.member_reference(index))
                .is_some_and(|(_, name, _)| name == "getMutation")
        });
        let Some(mutation_index) = mutation_index else { continue; };
        let Some(damage_index) = instructions.iter().enumerate().skip(mutation_index + 1)
            .find_map(|(index, instruction)| {
                if !matches!(instruction.opcode, 0xb6..=0xb9) { return None; }
                let reference = u16::from_be_bytes([
                    *instruction.operands.first()?, *instruction.operands.get(1)?
                ]);
                class.member_reference(reference)
                    .is_some_and(|(_, name, _)| name == "dealMaxHealth")
                    .then_some(index)
            }) else { continue; };
        let Some(base) = instructions[..mutation_index].iter().rev().take(8)
            .find_map(|instruction| compiled_integer_constant(class, instruction)) else { continue; };
        let operator = instructions[mutation_index + 1..damage_index].iter()
            .find(|instruction| matches!(instruction.opcode, 0x60 | 0x64))
            .map(|instruction| instruction.opcode);
        let per_mutation = match operator {
            Some(0x64) => -1.0,
            Some(0x60) => 1.0,
            _ => continue,
        };
        return Some(LegacyMutationAttackBehavior {
            entity_class: entity_class.to_owned(),
            divisor_base: base as f64,
            divisor_per_mutation: per_mutation,
            deals_true_damage: false,
        });
    }
    None
}

pub(super) fn compiled_class_with_method<'a>(
    class: &'a ClassFile,
    method_name: &str,
    compiled: &'a HashMap<String, ClassFile>,
) -> Option<&'a ClassFile> {
    let mut current = class;
    let mut visited = BTreeSet::new();
    for _ in 0..32 {
        if current.methods.iter().any(|method| method.name == method_name) {
            return Some(current);
        }
        let parent = current.super_name().map(simple_class_name)?.to_owned();
        if !visited.insert(parent.clone()) {
            return None;
        }
        current = compiled.get(&parent)?;
    }
    None
}

pub(super) fn compiled_class_is_a(
    class_name: &str,
    ancestor: &str,
    compiled: &HashMap<String, ClassFile>,
) -> bool {
    let mut cursor = simple_class_name(class_name).to_owned();
    let mut visited = BTreeSet::new();
    for _ in 0..32 {
        if !visited.insert(cursor.clone()) { return false; }
        let Some(class) = compiled.get(&cursor) else { return false; };
        let Some(parent) = class.super_name().map(simple_class_name) else { return false; };
        if parent == ancestor { return true; }
        cursor = parent.to_owned();
    }
    false
}

pub(super) fn compiled_method_calls(class: &ClassFile, method_name: &str, wanted: &str) -> bool {
    class.methods.iter()
        .filter(|method| method.name == method_name)
        .filter_map(|method| method.code.as_ref())
        .filter_map(|code| decode_instructions(&code.code).ok())
        .flatten()
        .any(|instruction| {
            matches!(instruction.opcode, 0xb6..=0xb9)
                && u16::from_be_bytes([
                    *instruction.operands.first().unwrap_or(&0),
                    *instruction.operands.get(1).unwrap_or(&0)
                ])
                .checked_sub(0)
                .and_then(|index| class.member_reference(index))
                .is_some_and(|(_, name, _)| name == wanted)
        })
}

pub(super) fn compiled_class_calls(class: &ClassFile, wanted: &str) -> bool {
    class.methods.iter().filter_map(|method| method.code.as_ref())
        .filter_map(|code| decode_instructions(&code.code).ok())
        .flatten()
        .any(|instruction| {
            matches!(instruction.opcode, 0xb6..=0xb9)
                && u16::from_be_bytes([
                    *instruction.operands.first().unwrap_or(&0),
                    *instruction.operands.get(1).unwrap_or(&0)
                ])
                .checked_sub(0)
                .and_then(|index| class.member_reference(index))
                .is_some_and(|(_, name, _)| name == wanted)
        })
}

pub(super) fn compiled_linear_mutation_expression(
    class: &ClassFile,
    instructions: &[crate::bytecode::Instruction],
    call_index: usize,
) -> Option<(f64, f64)> {
    let mutation_index = instructions[..call_index].iter().rposition(|instruction| {
        matches!(instruction.opcode, 0xb6..=0xb9)
            && instruction.operands.get(0..2).and_then(|bytes| {
                class.member_reference(u16::from_be_bytes([bytes[0], bytes[1]]))
            }).is_some_and(|(_, name, _)| name == "getMutation")
    })?;

    let operator_index = (mutation_index + 1..call_index).rev().find(|index| {
        matches!(instructions[*index].opcode, 0x60 | 0x62 | 0x63 | 0x64 | 0x66 | 0x67)
    })?;
    let operator = instructions[operator_index].opcode;
    let multiplier_index = (mutation_index + 1..operator_index).rev().find(|index| {
        matches!(instructions[*index].opcode, 0x68 | 0x6a | 0x6b)
    });

    let base = if let Some(multiplier_index) = multiplier_index {
        let after_product = instructions[multiplier_index + 1..operator_index].iter().rev()
            .find_map(|instruction| compiled_numeric_constant(class, instruction));
        after_product.or_else(|| {
            let before_mutation = instructions[..mutation_index].iter()
                .rev().take(14)
                .filter_map(|instruction| compiled_numeric_constant(class, instruction))
                .collect::<Vec<_>>();
            (before_mutation.len() >= 2).then(|| before_mutation[1])
        })?
    } else {
        instructions[..mutation_index].iter().rev().take(14)
            .find_map(|instruction| compiled_numeric_constant(class, instruction))?
    };

    let magnitude = if let Some(multiplier_index) = multiplier_index {
        instructions[..multiplier_index].iter().rev().take(14)
            .find_map(|instruction| compiled_numeric_constant(class, instruction))?
    } else {
        1.0
    };
    let sign = if matches!(operator, 0x64 | 0x66 | 0x67) { -1.0 } else { 1.0 };
    (base.is_finite() && magnitude.is_finite()).then_some((base, sign * magnitude))
}

pub(super) fn compiled_string_constant(class: &ClassFile, instruction: &crate::bytecode::Instruction) -> Option<String> {
    let index = match instruction.opcode {
        0x12 => *instruction.operands.first()? as u16,
        0x13 => u16::from_be_bytes([
            *instruction.operands.first()?, *instruction.operands.get(1)?
        ]),
        _ => return None,
    };
    class.string_constant(index).map(str::to_owned)
}

pub(super) fn compiled_sound_field_names(compiled: &HashMap<String, ClassFile>) -> HashMap<String, String> {
    let mut names = HashMap::new();
    for class in compiled.values() {
        for method in class.methods.iter().filter(|method| method.name == "<clinit>") {
            let Some(code) = method.code.as_ref() else { continue; };
            let Ok(instructions) = decode_instructions(&code.code) else { continue; };
            for (index, instruction) in instructions.iter().enumerate() {
                if instruction.opcode != 0xb3 { continue; }
                let Some(bytes) = instruction.operands.get(0..2) else { continue; };
                let Some((owner, field, descriptor)) =
                    class.member_reference(u16::from_be_bytes([bytes[0], bytes[1]]))
                else { continue; };
                if !descriptor.contains("SoundEvent") { continue; }
                let Some(sound_name) = instructions[..index].iter().rev().take(16)
                    .find_map(|candidate| compiled_string_constant(class, candidate))
                else { continue; };
                if sound_name.trim().is_empty() || sound_name.len() > 160 { continue; }
                names.insert(format!("{}.{}", simple_class_name(&owner), field), sound_name);
            }
        }
    }
    names
}

pub(super) fn source_sound_field_names(classes: &BTreeMap<String, JavaClassSource>) -> HashMap<String, String> {
    let pattern = crate::parsing::regex_cache::cached_regex(
        r#"(?is)\b(?:SoundEvent|var)\s+([A-Za-z_][A-Za-z0-9_]*)\s*=\s*(?:registerCustomSound|registerSound)\s*\(\s*"([^"]+)"\s*\)"#
    ).unwrap();
    let mut names = HashMap::new();
    for class in classes.values() {
        for capture in pattern.captures_iter(&class.source) {
            if let (Some(field), Some(sound)) = (capture.get(1), capture.get(2)) {
                names.insert(format!("SoundInit.{}", field.as_str()), sound.as_str().to_owned());
            }
        }
    }
    names
}

pub(super) fn normalize_recovered_sound(
    value: Option<String>,
    custom_sound_names: &HashMap<String, String>,
) -> Option<String> {
    let value = value?;
    let field = value.trim().trim_start_matches('@');
    if let Some(name) = custom_sound_names.get(field) {
        return Some(name.clone());
    }
    if field.starts_with("SoundInit.") {
        return None;
    }
    Some(value)
}

pub(super) fn descriptor_parameter_count(descriptor: &str) -> Option<usize> {
    let bytes = descriptor.as_bytes();
    if bytes.first() != Some(&b'(') { return None; }
    let mut index = 1;
    let mut count = 0;
    while index < bytes.len() && bytes[index] != b')' {
        while bytes.get(index) == Some(&b'[') { index += 1; }
        match *bytes.get(index)? {
            b'L' => {
                index = bytes[index..].iter().position(|byte| *byte == b';')? + index + 1;
            }
            b'B' | b'C' | b'D' | b'F' | b'I' | b'J' | b'S' | b'Z' => index += 1,
            _ => return None,
        }
        count += 1;
    }
    (bytes.get(index) == Some(&b')')).then_some(count)
}

pub(super) fn compiled_float_attack_sounds(
    class: &ClassFile,
    custom_sound_names: &HashMap<String, String>,
) -> (Option<String>, Option<String>) {
    for method in &class.methods {
        let Some(code) = method.code.as_ref() else { continue; };
        let Ok(instructions) = decode_instructions(&code.code) else { continue; };
        for (index, instruction) in instructions.iter().enumerate() {
            if instruction.opcode != 0xb7 { continue; }
            let Some(bytes) = instruction.operands.get(0..2) else { continue; };
            let Some((owner, name, descriptor)) =
                class.member_reference(u16::from_be_bytes([bytes[0], bytes[1]]))
            else { continue; };
            if simple_class_name(&owner) != "EntityAIFloatAttack" || name != "<init>" {
                continue;
            }
            let count = descriptor_parameter_count(&descriptor).unwrap_or(0);
            let mut fields = instructions[..index].iter().rev().take(24).filter_map(|candidate| {
                if candidate.opcode != 0xb2 { return None; }
                let bytes = candidate.operands.get(0..2)?;
                let (owner, field, descriptor) =
                    class.member_reference(u16::from_be_bytes([bytes[0], bytes[1]]))?;
                descriptor.contains("SoundEvent").then_some(format!("{}.{}", simple_class_name(&owner), field))
            }).collect::<Vec<_>>();
            fields.reverse();
            let sound = |field: Option<&String>| -> Option<String> {
                let field = field?;
                if field.starts_with("SoundEvents.") {
                    Some(field.clone())
                } else {
                    custom_sound_names.get(field).cloned()
                }
            };
            return match count {
                6.. => (
                    sound(fields.get(fields.len().saturating_sub(2))),
                    sound(fields.last()),
                ),
                5 => (None, sound(fields.last())),
                4 | 3 => (None, sound(fields.last())),
                2 => (
                    Some("SoundEvents.field_187559_bL".to_owned()),
                    Some("SoundEvents.field_187557_bK".to_owned()),
                ),
                _ => (None, None),
            };
        }
    }
    (None, None)
}

pub(super) fn compiled_float_attack_delay_default(class: &ClassFile) -> Option<f64> {
    for method in &class.methods {
        let Some(code) = method.code.as_ref() else { continue; };
        let Ok(instructions) = decode_instructions(&code.code) else { continue; };
        for (index, instruction) in instructions.iter().enumerate() {
            if instruction.opcode != 0xb7 { continue; }
            let Some(bytes) = instruction.operands.get(0..2) else { continue; };
            let Some((owner, name, descriptor)) =
                class.member_reference(u16::from_be_bytes([bytes[0], bytes[1]]))
            else { continue; };
            if simple_class_name(&owner) != "EntityAIFloatAttack" || name != "<init>" {
                continue;
            }
            let Some(parameter_count) = descriptor_parameter_count(&descriptor) else { continue; };
            let delay = match parameter_count {
                0..=3 => Some(20.0),
                4 => instructions[..index].iter().rev().take(24)
                    .find_map(|candidate| compiled_numeric_constant(class, candidate)),
                _ => {
                    let mut constants = instructions[..index].iter().rev().take(24)
                        .filter_map(|candidate| compiled_numeric_constant(class, candidate))
                        .collect::<Vec<_>>();
                    constants.reverse();
                    constants.get(constants.len().checked_sub(2)?).copied()
                }
            };
            if let Some(delay) = delay.filter(|value| value.is_finite() && (1.0..=1200.0).contains(value)) {
                return Some(delay);
            }
        }
    }
    None
}

pub(super) fn compiled_supermutation_ai_behavior(
    entity_class: &str,
    class: &ClassFile,
    compiled: &HashMap<String, ClassFile>,
    custom_sound_names: &HashMap<String, String>,
) -> Option<LegacySupermutationAiBehavior> {
    let mut lineage = Vec::<&ClassFile>::new();
    let mut current = class;
    for _ in 0..16 {
        lineage.push(current);
        let Some(parent) = current.super_name().map(simple_class_name) else { break; };
        let Some(parent_class) = compiled.get(parent) else { break; };
        current = parent_class;
    }
    let (update_class, method) = lineage.iter().find_map(|candidate| {
        candidate.methods.iter().find(|method| method.name == "updateSupermutationAI")
            .map(|method| (*candidate, method))
    })?;
    let code = method.code.as_ref()?;
    let instructions = decode_instructions(&code.code).ok()?;
    let mut movement_speed = None;
    let mut attack_delay = None;
    for (index, instruction) in instructions.iter().enumerate() {
        if !matches!(instruction.opcode, 0xb6..=0xb9) { continue; }
        let Some(reference) = instruction.operands.get(0..2) else { continue; };
        let reference = u16::from_be_bytes([reference[0], reference[1]]);
        let Some((_, name, _)) = update_class.member_reference(reference) else { continue; };
        if name != "setBaseValue" && name != "func_111128_a" && name != "updateDelay" { continue; }
        let Some(expression) = compiled_linear_mutation_expression(update_class, &instructions, index) else { continue; };
        if name == "updateDelay" {
            attack_delay = Some(expression);
        } else {
            movement_speed = Some(expression);
        }
    }
    if movement_speed.is_none() && attack_delay.is_none() { return None; }
    let (ranged_before_shoot_sound, ranged_attack_sound) = lineage.iter()
        .find_map(|candidate| {
            let sounds = compiled_float_attack_sounds(candidate, custom_sound_names);
            (sounds.0.is_some() || sounds.1.is_some()).then_some(sounds)
        }).unwrap_or((None, None));
    Some(LegacySupermutationAiBehavior {
        entity_class: entity_class.to_owned(),
        movement_speed_base: movement_speed.map(|value| value.0),
        movement_speed_per_mutation: movement_speed.map(|value| value.1),
        ranged_attack_delay_base: attack_delay.map(|value| value.0),
        ranged_attack_delay_per_mutation: attack_delay.map(|value| value.1),
        ranged_attack_delay_default: lineage.iter()
            .find_map(|candidate| compiled_float_attack_delay_default(candidate)),
        ranged_projectile_class: None,
        ranged_projectile_explosion_power: None,
        ranged_projectile_damage_divisor: None,
        ranged_projectile_factory_arguments: Vec::new(),
        ranged_attack_sound,
        ranged_before_shoot_sound,
    })
}

pub(super) fn entity_metadata_map(entities: &[EntityMetadata]) -> BTreeMap<String, EntityMetadata> {
    entities.iter().map(|entity| (entity.class_name.clone(), entity.clone())).collect()
}

pub(super) fn scan_analyzer(
    item: &EquipmentSource,
    source: &str,
    fields: &RegistryFields,
) -> Option<LegacyMobAnalyzerAction> {
    let body = first_method_body(source, &[
        "func_77659_a", "onItemRightClick", "use", "useItem",
    ])?;
    if !body.contains("ItemStack") || !(body.contains("getEntities") || body.contains("func_72872_a")) {
        return None;
    }
    let charged_field = crate::parsing::regex_cache::cached_regex(
        r"new\s+ItemStack\s*\(\s*ItemInit\.([A-Za-z_$][A-Za-z0-9_$]*)"
    ).expect("analyzer output item regex")
        .captures(&body)?
        .get(1)?.as_str().to_owned();
    let charged_item = registry_id(fields, &charged_field)?;

    let radius = crate::parsing::regex_cache::cached_regex(
        r"(?:func_72314_b\s*\(\s*\(double\)|inflate\s*\()\s*([0-9]+(?:\.[0-9]+)?)"
    ).expect("analyzer radius regex")
        .captures(&body)
        .and_then(|capture| capture.get(1))
        .and_then(|value| value.as_str().parse::<f32>().ok())
        .unwrap_or(8.0)
        .clamp(1.0, 64.0);

    let entity_test = crate::parsing::regex_cache::cached_regex(r"\binstanceof\s+([A-Za-z_$][A-Za-z0-9_$]*)")
        .expect("analyzer entity requirement regex");
    let mut required = BTreeSet::new();
    for capture in entity_test.captures_iter(&body) {
        let class_name = capture.get(1)?.as_str();
        if class_name.starts_with("Entity")
            && !matches!(class_name, "Entity" | "EntityLiving" | "EntityLivingBase" | "EntityDeviantMob")
        {
            required.insert(class_name.to_owned());
        }
    }
    if required.is_empty() {
        return None;
    }

    let entity_constructor = crate::parsing::regex_cache::cached_regex(r"\bnew\s+(Entity[A-Za-z0-9_$]+)\s*\(")
        .expect("analyzer spawned entity regex");
    let mut spawned = entity_constructor.captures_iter(&body)
        .filter_map(|capture| capture.get(1).map(|value| value.as_str().to_owned()))
        .collect::<Vec<_>>();
    spawned.sort();
    spawned.dedup();

    let position_var = crate::parsing::regex_cache::cached_regex(r"(?:func_70107_b\s*\(\s*(?:\(double\)\s*)?[A-Za-z_$][A-Za-z0-9_$]*\.field_70165_t|setPos\s*\(\s*[A-Za-z_$][A-Za-z0-9_$]*\.getX\s*\()")
        .expect("analyzer replacement position regex");
    let replaces_each = position_var.is_match(&body);
    let replace_each_entity = replaces_each.then(|| spawned.first().cloned()).flatten();
    let spawn_entity = if replaces_each { None } else { spawned.first().cloned() };
    let spawn_y_offset = if crate::parsing::regex_cache::cached_regex(r"field_70163_u\s*\+\s*\(double\)\s*([0-9]+(?:\.[0-9]+)?)")
        .expect("legacy analyzer y offset regex")
        .captures(&body)
        .and_then(|capture| capture.get(1))
        .is_some()
    {
        crate::parsing::regex_cache::cached_regex(r"field_70163_u\s*\+\s*\(double\)\s*([0-9]+(?:\.[0-9]+)?)")
            .expect("legacy analyzer y offset regex")
            .captures(&body)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<f32>().ok())
            .unwrap_or(0.0)
    } else {
        0.0
    };

    Some(LegacyMobAnalyzerAction {
        registry_name: item.registry_name.clone(),
        item_class: item.class_name.clone(),
        source_path: item.source_path.clone(),
        charged_item,
        scan_radius: radius,
        required_entity_classes: required.into_iter().collect(),
        requires_max_mutation: body.contains("atMaxMutation"),
        consumes_required_entities: body.contains("func_70106_y") || body.contains(".discard()"),
        replace_each_required_entity_with: replace_each_entity,
        spawn_entity,
        spawn_y_offset,
    })
}
