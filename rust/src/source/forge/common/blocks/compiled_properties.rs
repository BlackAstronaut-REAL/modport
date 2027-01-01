use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};
#[cfg(test)]
use std::path::PathBuf;

use crate::bytecode::{
    decode_instructions, parse_method_descriptor, ClassFile, ConstantValue, Instruction, JvmType,
    MemberInfo,
};
use crate::discovery::compiled_registry::CompiledRegistryIndex;

#[derive(Debug, Clone, PartialEq)]
enum ValueOnStack {
    Number(f64),
    Text(String),
    Enum(String),
    Field(String),
    This,
    Unknown,
}

fn literal(class: &ClassFile, instruction: &Instruction) -> Option<ValueOnStack> {
    let op = instruction.opcode;
    let number = match op {
        0x02..=0x08 => Some((op as i32 - 0x03) as f64),
        0x09..=0x0a => Some((op as i32 - 0x09) as f64),
        0x0b..=0x0d => Some((op as i32 - 0x0b) as f64),
        0x0e..=0x0f => Some((op as i32 - 0x0e) as f64),
        0x10 => instruction.operands.first().map(|value| *value as i8 as f64),
        0x11 => instruction.operands.get(..2)
            .map(|bytes| i16::from_be_bytes([bytes[0], bytes[1]]) as f64),
        _ => None,
    };
    if let Some(number) = number {
        return Some(ValueOnStack::Number(number));
    }
    if !matches!(op, 0x12 | 0x13 | 0x14) {
        return None;
    }
    let index = if op == 0x12 {
        *instruction.operands.first()? as u16
    } else {
        u16::from_be_bytes([*instruction.operands.first()?, *instruction.operands.get(1)?])
    };
    match class.constant(index)? {
        ConstantValue::Integer(value) => Some(ValueOnStack::Number(value as f64)),
        ConstantValue::Float(value) => Some(ValueOnStack::Number(value as f64)),
        ConstantValue::Long(value) => Some(ValueOnStack::Number(value as f64)),
        ConstantValue::Double(value) => Some(ValueOnStack::Number(value)),
        ConstantValue::String(value) => Some(ValueOnStack::Text(value)),
        ConstantValue::Class(value) => Some(ValueOnStack::Enum(value)),
    }
}

fn load_local(instruction: &Instruction) -> Option<usize> {
    let op = instruction.opcode;
    if (0x15..=0x19).contains(&op) {
        return instruction.operands.first().map(|value| *value as usize);
    }
    match op {
        0x1a..=0x1d => Some((op - 0x1a) as usize),
        0x1e..=0x21 => Some((op - 0x1e) as usize),
        0x22..=0x25 => Some((op - 0x22) as usize),
        0x26..=0x29 => Some((op - 0x26) as usize),
        0x2a..=0x2d => Some((op - 0x2a) as usize),
        _ => None,
    }
}

fn store_local(instruction: &Instruction) -> Option<usize> {
    let op = instruction.opcode;
    if (0x36..=0x3a).contains(&op) {
        return instruction.operands.first().map(|value| *value as usize);
    }
    match op {
        0x3b..=0x3e => Some((op - 0x3b) as usize),
        0x3f..=0x42 => Some((op - 0x3f) as usize),
        0x43..=0x46 => Some((op - 0x43) as usize),
        0x47..=0x4a => Some((op - 0x47) as usize),
        0x4b..=0x4e => Some((op - 0x4b) as usize),
        _ => None,
    }
}

fn pop(stack: &mut Vec<ValueOnStack>) -> ValueOnStack {
    stack.pop().unwrap_or(ValueOnStack::Unknown)
}

fn pop_arguments(stack: &mut Vec<ValueOnStack>, count: usize) -> Vec<ValueOnStack> {
    let split = stack.len().saturating_sub(count);
    let mut result = stack.split_off(split);
    if result.len() < count {
        let mut missing = vec![ValueOnStack::Unknown; count - result.len()];
        missing.append(&mut result);
        result = missing;
    }
    result
}

fn as_number(value: Option<&ValueOnStack>) -> Option<f64> {
    match value? {
        ValueOnStack::Number(number) if number.is_finite() => Some(*number),
        _ => None,
    }
}

fn as_bool(value: Option<&ValueOnStack>) -> Option<bool> {
    match value? {
        ValueOnStack::Number(number) if *number == 0.0 => Some(false),
        ValueOnStack::Number(number) if *number == 1.0 => Some(true),
        _ => None,
    }
}

fn as_text(value: Option<&ValueOnStack>) -> Option<String> {
    match value? {
        ValueOnStack::Text(text) | ValueOnStack::Enum(text) => Some(text.clone()),
        _ => None,
    }
}

fn class_for_name<'a>(index: &'a CompiledRegistryIndex, internal_name: &str) -> Option<&'a ClassFile> {
    let simple = internal_name.rsplit('/').next().unwrap_or(internal_name);
    if let Some(info) = index.classes.get(simple) {
        if let Some(class) = index.parsed_class_paths.get(&info.path) {
            return Some(class.as_ref());
        }
    }
    if let Some(class) = index.parsed_classes.get(internal_name) {
        return Some(class.as_ref());
    }
    // Every parsed class has a simple-name entry; library classes (net/minecraft/...) have none.
    if !index.classes.contains_key(simple) { return None; }
    index.parsed_classes.values()
        .find(|class| class.this_name() == Some(internal_name)
            || class.this_name().and_then(|name| name.rsplit('/').next()) == Some(simple))
        .map(|class| class.as_ref())
}

fn sound_type(value: &str) -> Option<&'static str> {
    // 1.12 SoundType constants as they appear in obfuscated bytecode.
    match value.rsplit('.').next().unwrap_or(value) {
        "field_185848_a" => return Some("WOOD"),
        "field_185849_b" => return Some("GRAVEL"),
        "field_185850_c" => return Some("GRASS"),
        "field_185851_d" => return Some("STONE"),
        "field_185852_e" => return Some("METAL"),
        "field_185853_f" => return Some("GLASS"),
        "field_185854_g" => return Some("WOOL"),
        "field_185855_h" => return Some("SAND"),
        "field_185856_i" => return Some("SNOW"),
        "field_185857_j" => return Some("LADDER"),
        "field_185858_k" => return Some("ANVIL"),
        "field_185859_l" => return Some("SLIME"),
        // 1.7.10 / 1.8 Block.soundType* constants.
        "field_149769_e" => return Some("STONE"),
        "field_149766_f" => return Some("WOOD"),
        "field_149767_g" => return Some("GRAVEL"),
        "field_149779_h" => return Some("GRASS"),
        "field_149780_i" => return Some("PISTON"),
        "field_149777_j" => return Some("METAL"),
        "field_149778_k" => return Some("GLASS"),
        "field_149775_l" => return Some("WOOL"),
        "field_149776_m" => return Some("SAND"),
        "field_149773_n" => return Some("SNOW"),
        "field_149774_o" => return Some("LADDER"),
        "field_149788_p" => return Some("ANVIL"),
        _ => {}
    }
    let lower = value.to_ascii_lowercase();
    if lower.contains("wood") { Some("WOOD") }
    else if lower.contains("gravel") { Some("GRAVEL") }
    else if lower.contains("metal") { Some("METAL") }
    else if lower.contains("glass") { Some("GLASS") }
    else if lower.contains("grass") { Some("GRASS") }
    else if lower.contains("sand") { Some("SAND") }
    else if lower.contains("snow") { Some("SNOW") }
    else if lower.contains("cloth") || lower.contains("wool") { Some("WOOL") }
    else if lower.contains("stone") { Some("STONE") }
    else if lower.contains("slime") { Some("SLIME") }
    else if lower.contains("piston") { Some("PISTON") }
    else if lower.contains("ladder") { Some("LADDER") }
    else if lower.contains("anvil") { Some("ANVIL") }
    else if lower.contains("netherrack") { Some("NETHERRACK") }
    else if lower.contains("netherbrick") { Some("NETHER_BRICKS") }
    else if lower.contains("honey") { Some("HONEY") }
    else { None }
}

fn record_call(
    name: &str,
    args: &[ValueOnStack],
    properties: &mut Map<String, Value>,
) {
    let first = args.first();
    match name {
        "setBlockUnbreakable" | "func_149722_s" => {
            properties.insert("hardness".into(), json!(-1.0));
            properties.insert("unbreakable".into(), json!(true));
        }
        "setHardness" | "func_149711_c" => {
            if let Some(value) = as_number(first) {
                properties.insert("hardness".into(), json!(value));
            }
        }
        "setResistance" | "func_149752_b" => {
            if let Some(value) = as_number(first) {
                // Legacy setResistance stores 3x its input and getExplosionResistance divides by 5,
                // so the effective blast resistance (what `strength()` takes now) is 0.6x.
                properties.insert("resistance".into(), json!(((value.max(0.0) * 0.6) * 1000.0).round() / 1000.0));
            }
        }
        "setLightLevel" | "func_149715_a" => {
            if let Some(value) = as_number(first) {
                properties.insert("light_level".into(), json!((value.clamp(0.0, 1.0) * 15.0).floor()));
            }
        }
        "setLightOpacity" | "func_149717_k" => {
            if let Some(value) = as_number(first) {
                properties.insert("light_opacity".into(), json!(value.round() as i64));
            }
        }
        "setHarvestLevel" | "func_149713_g" => {
            if let Some(value) = as_number(args.get(1)) {
                properties.insert("harvest_level".into(), json!(value.round() as u32));
            }
            if let Some(tool) = as_text(first) {
                let lower = tool.to_ascii_lowercase();
                let mapped = if lower.contains("pickaxe") { Some("Pickaxe") }
                    else if lower.contains("axe") { Some("Axe") }
                    else if lower.contains("shovel") { Some("Shovel") }
                    else if lower.contains("hoe") { Some("Hoe") }
                    else { None };
                if let Some(mapped) = mapped {
                    properties.insert("destroy_tool".into(), json!(mapped));
                }
            }
            properties.insert("requires_correct_tool".into(), json!(true));
        }
        "setBlockName" | "func_149663_c" => {
            if let Some(text) = as_text(first) {
                let name = text.rsplit(':').next().unwrap_or(&text).to_owned();
                properties.insert("unlocalized_name".into(), json!(name));
            }
        }
        "setRegistryName" => {
            if let Some(text) = as_text(first) {
                let name = text.rsplit(':').next().unwrap_or(&text).to_owned();
                properties.insert("registry_name".into(), json!(name));
            }
        }
        "setBlockBounds" | "func_149676_a" => {
            let numbers: Vec<f64> = args.iter().filter_map(|arg| as_number(Some(arg))).collect();
            if numbers.len() == 6 { insert_shape_box(properties, &numbers); }
        }
        "setTickRandomly" | "func_149675_a" => {
            if let Some(value) = as_bool(first) {
                properties.insert("random_ticks".into(), json!(value));
            }
        }
        "setStepSound" | "setSoundType" | "func_149672_a" => {
            if let Some(value) = as_text(first).and_then(|value| sound_type(&value)) {
                properties.insert("step_sound".into(), json!(value));
            }
        }
        _ => {}
    }
}

fn insert_shape_box(properties: &mut Map<String, Value>, b: &[f64]) {
    let full = b[0] <= 0.0 && b[1] <= 0.0 && b[2] <= 0.0 && b[3] >= 1.0 && b[4] >= 1.0 && b[5] >= 1.0;
    if full || b.iter().any(|v| !v.is_finite()) { return; }
    let r = |v: f64| (v.clamp(0.0, 1.0) * 10000.0).round() / 10000.0;
    properties.insert("shape_box".into(), json!([r(b[0]), r(b[1]), r(b[2]), r(b[3]), r(b[4]), r(b[5])]));
}

/// Last `new AxisAlignedBB(6 doubles)` built in `method`; `putstatic` targets are returned by field.
fn aabb_constructions(class: &ClassFile, method: &MemberInfo) -> (Vec<[f64; 6]>, BTreeMap<String, [f64; 6]>) {
    let mut all = Vec::new();
    let mut by_field = BTreeMap::new();
    let Some(code) = method.code.as_ref() else { return (all, by_field) };
    let Ok(instructions) = decode_instructions(&code.code) else { return (all, by_field) };
    let mut numbers: Vec<f64> = Vec::new();
    let mut last: Option<[f64; 6]> = None;
    for i in &instructions {
        if let Some(ValueOnStack::Number(n)) = literal(class, i) { numbers.push(n); continue; }
        match i.opcode {
            0xb7 if i.operands.len() >= 2 => {
                let idx = u16::from_be_bytes([i.operands[0], i.operands[1]]);
                if let Some((owner, name, descriptor)) = class.member_reference(idx) {
                    if name == "<init>" && descriptor == "(DDDDDD)V" && owner.ends_with("AxisAlignedBB") && numbers.len() >= 6 {
                        let n = numbers.len();
                        let b = [numbers[n-6], numbers[n-5], numbers[n-4], numbers[n-3], numbers[n-2], numbers[n-1]];
                        all.push(b);
                        last = Some(b);
                    }
                }
                numbers.clear();
            }
            0xb3 if i.operands.len() >= 2 => {
                let idx = u16::from_be_bytes([i.operands[0], i.operands[1]]);
                if let (Some((_, name, _)), Some(b)) = (class.member_reference(idx), last.take()) { by_field.insert(name, b); }
            }
            0xb6..=0xb9 | 0xbb | 0xb2 => numbers.clear(),
            _ => {}
        }
    }
    (all, by_field)
}

/// `getBoundingBox(state, world, pos)` returning a constant box (directly or via a static field).
fn bounding_box_from_getter(class: &ClassFile, properties: &mut Map<String, Value>) {
    let Some(getter) = class.methods.iter().find(|m| {
        (m.name == "func_185496_a" || m.name == "getBoundingBox") && m.descriptor.ends_with("Lnet/minecraft/util/math/AxisAlignedBB;")
    }) else { return };
    let Some(code) = getter.code.as_ref() else { return };
    let Ok(instructions) = decode_instructions(&code.code) else { return };
    // Variable boxes (switch/branches) can't be a single shape.
    if instructions.iter().any(|i| matches!(i.opcode, 0x99..=0xa8 | 0xaa | 0xab | 0xc6 | 0xc7)) { return; }
    let (direct, _) = aabb_constructions(class, getter);
    if let [b] = direct.as_slice() { insert_shape_box(properties, b); return; }
    for i in &instructions {
        if i.opcode == 0xb2 && i.operands.len() >= 2 {
            let idx = u16::from_be_bytes([i.operands[0], i.operands[1]]);
            let Some((_, field, _)) = class.member_reference(idx) else { continue };
            let Some(clinit) = class.methods.iter().find(|m| m.name == "<clinit>") else { return };
            let (_, fields) = aabb_constructions(class, clinit);
            if let Some(b) = fields.get(&field) { insert_shape_box(properties, b); }
            return;
        }
    }
}

/// Direct writes to Block's protected fields (`this.slipperiness = 0.98F;`).
fn record_field_write(field: &str, number: f64, properties: &mut Map<String, Value>) {
    match field {
        "slipperiness" | "field_149765_K" => {
            properties.insert("friction".into(), json!((number.clamp(0.0, 1.0) * 10000.0).round() / 10000.0));
        }
        "blockHardness" | "field_149782_v" => {
            properties.insert("hardness".into(), json!(number));
        }
        // Already stored in the legacy 3x form; blast resistance divides by 5.
        "blockResistance" | "field_149781_w" => {
            properties.insert("resistance".into(), json!(((number.max(0.0) * 0.2) * 1000.0).round() / 1000.0));
        }
        "lightValue" | "field_149784_t" => {
            properties.insert("light_level".into(), json!(number.clamp(0.0, 15.0).floor()));
        }
        "lightOpacity" | "field_149786_r" => {
            properties.insert("light_opacity".into(), json!(number.round() as i64));
        }
        _ => {}
    }
}

fn execute_constructor(
    index: &CompiledRegistryIndex,
    class: &ClassFile,
    method: &MemberInfo,
    arguments: &[ValueOnStack],
    properties: &mut Map<String, Value>,
    active: &mut BTreeSet<(String, String)>,
    depth: usize,
) {
    if depth > 12 { return; }
    let Some(internal_name) = class.this_name().map(str::to_owned) else { return };
    let key = (internal_name.clone(), method.descriptor.clone());
    if !active.insert(key.clone()) { return; }
    let Some(code) = method.code.as_ref() else {
        active.remove(&key);
        return;
    };
    let Ok(instructions) = decode_instructions(&code.code) else {
        active.remove(&key);
        return;
    };

    let parsed_descriptor = parse_method_descriptor(&method.descriptor).ok();
    let mut locals = vec![ValueOnStack::Unknown; code.max_locals as usize];
    if let Some(local) = locals.first_mut() { *local = ValueOnStack::This; }
    if let Some(descriptor) = parsed_descriptor {
        let mut slot = 1usize;
        for (parameter, value) in descriptor.parameters.iter().zip(arguments.iter()) {
            if let Some(local) = locals.get_mut(slot) { *local = value.clone(); }
            slot += parameter.slots();
        }
    }
    let mut stack = Vec::new();

    for instruction in &instructions {
        if let Some(value) = literal(class, instruction) {
            stack.push(value);
            continue;
        }
        if let Some(local) = load_local(instruction) {
            stack.push(locals.get(local).cloned().unwrap_or(ValueOnStack::Unknown));
            continue;
        }
        if let Some(local) = store_local(instruction) {
            let value = pop(&mut stack);
            if let Some(target) = locals.get_mut(local) { *target = value; }
            continue;
        }

        match instruction.opcode {
            0x00 | 0x84 | 0xc0 | 0xc1 | 0xc2 | 0xc3 => {}
            // Numeric widening/narrowing keeps the value; arithmetic folds constants.
            0x85..=0x93 => {}
            0x60..=0x6f => {
                let right = pop(&mut stack);
                let left = pop(&mut stack);
                stack.push(match (as_number(Some(&left)), as_number(Some(&right))) {
                    (Some(a), Some(b)) => {
                        let value = match (instruction.opcode - 0x60) / 4 {
                            0 => a + b,
                            1 => a - b,
                            2 => a * b,
                            _ => if b != 0.0 { a / b } else { f64::NAN },
                        };
                        if value.is_finite() { ValueOnStack::Number(value) } else { ValueOnStack::Unknown }
                    }
                    _ => ValueOnStack::Unknown,
                });
            }
            0x01 => stack.push(ValueOnStack::Unknown),
            0x57 => { let _ = pop(&mut stack); }
            0x58 => { let _ = pop(&mut stack); let _ = pop(&mut stack); }
            0x59 => {
                let value = stack.last().cloned().unwrap_or(ValueOnStack::Unknown);
                stack.push(value);
            }
            0xb2 => {
                let cp = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                if let Some((owner, field, _)) = class.member_reference(cp) {
                    let owner = owner.rsplit('/').next().unwrap_or(&owner);
                    stack.push(ValueOnStack::Enum(format!("{owner}.{field}")));
                } else {
                    stack.push(ValueOnStack::Unknown);
                }
            }
            0xb3 => { let _ = pop(&mut stack); }
            0xb4 => { let _ = pop(&mut stack); stack.push(ValueOnStack::Unknown); }
            0xb5 => {
                let value = pop(&mut stack);
                let receiver = pop(&mut stack);
                let cp = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                if matches!(receiver, ValueOnStack::This) {
                    if let (Some((_, field, _)), Some(number)) = (class.member_reference(cp), as_number(Some(&value))) {
                        record_field_write(&field, number, properties);
                    }
                }
            }
            0xb6..=0xb9 => {
                let cp = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                let Some((owner, name, descriptor)) = class.member_reference(cp) else { continue };
                let Some(parsed) = parse_method_descriptor(&descriptor).ok() else { continue };
                let args = pop_arguments(&mut stack, parsed.argument_value_count());
                let receiver = if instruction.opcode == 0xb8 { ValueOnStack::Unknown } else { pop(&mut stack) };

                if name == "<init>" {
                    if let Some(constructor_owner) = class_for_name(index, &owner) {
                        if let Some(target_constructor) = constructor_owner.methods.iter()
                            .find(|candidate| candidate.name == "<init>" && candidate.descriptor == descriptor)
                        {
                            // Follow both super(...) and this(...) delegation. This
                            // carries literal constructor arguments through custom
                            // BlockBase classes instead of losing them at the boundary.
                            execute_constructor(
                                index, constructor_owner, target_constructor, &args,
                                properties, active, depth + 1
                            );
                        }
                    }
                    continue;
                }

                record_call(&name, &args, properties);
                if !matches!(parsed.return_type, JvmType::Void) {
                    if parsed.return_type.is_reference() && matches!(receiver, ValueOnStack::This) {
                        stack.push(ValueOnStack::This);
                    } else {
                        stack.push(ValueOnStack::Unknown);
                    }
                }
            }
            0xbb => stack.push(ValueOnStack::Unknown),
            0xba => stack.push(ValueOnStack::Unknown),
            0xac..=0xb1 | 0xbf => break,
            _ => {}
        }
    }
    active.remove(&key);
}

fn getter_constant(class: &ClassFile, method: &MemberInfo) -> Option<f64> {
    let code = method.code.as_ref()?;
    let instructions = decode_instructions(&code.code).ok()?;
    let mut last = None;
    let mut returned = Vec::new();
    for instruction in &instructions {
        if let Some(value) = literal(class, instruction) {
            if let ValueOnStack::Number(number) = value { last = Some(number); }
        } else if matches!(instruction.opcode, 0xac..=0xb0) {
            if let Some(value) = last.take() { returned.push(value); }
        }
    }
    let first = *returned.first()?;
    returned.iter().all(|value| (*value - first).abs() < f64::EPSILON).then_some(first)
}

/// Constant-returning overrides (`getBoundingBox`, `getSlipperiness`) on the class and its ancestors.
fn apply_class_getters(index: &CompiledRegistryIndex, class: &ClassFile, properties: &mut Map<String, Value>) {
    let mut current = Some(class);
    for _ in 0..12 {
        let Some(class) = current else { break };
        if !properties.contains_key("shape_box") { bounding_box_from_getter(class, properties); }
        if !properties.contains_key("friction") {
            for method in class.methods.iter().filter(|m| m.name == "getSlipperiness" || m.name == "func_149712_f") {
                if let Some(value) = getter_constant(class, method) {
                    properties.insert("friction".into(), json!((value.clamp(0.0, 1.0) * 10000.0).round() / 10000.0));
                }
            }
        }
        current = class.super_name().and_then(|name| class_for_name(index, &name));
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum CompiledDropReference {
    Item(String),
    Block(String),
}

fn compiled_item_drop(index: &CompiledRegistryIndex, class: &ClassFile) -> Option<String> {
    let mut current = Some(class);
    let mut visited = BTreeSet::new();
    while let Some(candidate) = current {
        let class_name = candidate.this_name()?.to_owned();
        if !visited.insert(class_name) { break; }

        for method in candidate.methods.iter().filter(|method| {
            matches!(method.name.as_str(), "getItemDropped" | "func_180660_a")
                && method.descriptor.rsplit(')').next().is_some_and(|result| result.to_ascii_lowercase().contains("/item/item;"))
        }) {
            let Some(code) = method.code.as_ref() else { continue; };
            let Ok(instructions) = decode_instructions(&code.code) else { continue; };
            if instructions.iter().any(|instruction| matches!(
                instruction.opcode, 0x99..=0xa8 | 0xaa | 0xab | 0xc6 | 0xc7
            )) {
                continue;
            }

            // Handle both direct ItemInit.FIELD returns and the common legacy
            // Item.getItemFromBlock(BlockInit.FIELD) conversion. Keep the tiny
            // evaluator intentionally straight-line so dynamic drop logic isn't
            // mistaken for a static registry result.
            let mut stack = Vec::<Option<CompiledDropReference>>::new();
            let mut returned = BTreeSet::new();
            for instruction in &instructions {
                match instruction.opcode {
                    0x00 | 0xc0 => {}
                    0x57 => { let _ = stack.pop(); }
                    0x59 => {
                        stack.push(stack.last().cloned().unwrap_or(None));
                    }
                    0xb2 if instruction.operands.len() >= 2 => {
                        let reference = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                        let value = candidate.member_reference(reference).and_then(|(owner, field, descriptor)| {
                            let registry = index.field_registry.get(&field)?.clone();
                            let owner = owner.rsplit('/').next().unwrap_or(&owner);
                            let lower_descriptor = descriptor.to_ascii_lowercase();
                            if lower_descriptor.contains("/item/") && owner.to_ascii_lowercase().contains("item") {
                                Some(CompiledDropReference::Item(registry))
                            } else if lower_descriptor.contains("/block/")
                                || owner.eq_ignore_ascii_case("BlockInit")
                            {
                                Some(CompiledDropReference::Block(registry))
                            } else {
                                None
                            }
                        });
                        stack.push(value);
                    }
                    0xb8 if instruction.operands.len() >= 2 => {
                        let reference = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                        let Some((owner, name, descriptor)) = candidate.member_reference(reference) else {
                            stack.push(None);
                            continue;
                        };
                        let Some(parsed) = parse_method_descriptor(&descriptor).ok() else {
                            stack.push(None);
                            continue;
                        };
                        let count = parsed.argument_value_count();
                        let split = stack.len().saturating_sub(count);
                        let arguments = stack.split_off(split);
                        let returned_item = if matches!(name.as_str(), "getItemFromBlock" | "func_150898_a")
                            && owner.to_ascii_lowercase().contains("item")
                        {
                            arguments.last().and_then(|value| match value {
                                Some(CompiledDropReference::Block(registry)) => {
                                    Some(CompiledDropReference::Item(registry.clone()))
                                }
                                _ => None,
                            })
                        } else {
                            None
                        };
                        if !matches!(parsed.return_type, JvmType::Void) {
                            stack.push(returned_item);
                        }
                    }
                    0xb0 => {
                        if let Some(Some(CompiledDropReference::Item(registry))) = stack.pop() {
                            returned.insert(registry);
                        }
                    }
                    0xac..=0xaf | 0xb1 => break,
                    _ => {}
                }
            }

            if returned.len() == 1 {
                return returned.into_iter().next();
            }
        }

        current = candidate.super_name().and_then(|name| class_for_name(index, &name));
    }
    None
}

fn compiled_fixed_drop_quantity(index: &CompiledRegistryIndex, class: &ClassFile) -> Option<u32> {
    let mut current = Some(class);
    let mut visited = BTreeSet::new();
    while let Some(candidate) = current {
        let class_name = candidate.this_name()?.to_owned();
        if !visited.insert(class_name) { break; }

        for method in candidate.methods.iter().filter(|method| {
            matches!(method.name.as_str(), "quantityDropped" | "func_149745_a")
                && method.descriptor.ends_with(")I")
        }) {
            let Some(code) = method.code.as_ref() else { continue; };
            let Ok(instructions) = decode_instructions(&code.code) else { continue; };
            // Only accept a single unconditional integer return. Variable and
            // fortune-sensitive quantity logic must not be flattened to a guess.
            if instructions.len() != 2 || instructions[1].opcode != 0xac {
                continue;
            }
            let Some(ValueOnStack::Number(value)) = literal(candidate, &instructions[0]) else { continue; };
            if value.is_finite() && value > 0.0 && value.fract() == 0.0 && value <= 64.0 {
                return Some(value as u32);
            }
        }

        current = candidate.super_name().and_then(|name| class_for_name(index, &name));
    }
    None
}

pub fn extract_block_properties(index: &CompiledRegistryIndex, class_name: &str) -> Map<String, Value> {
    let mut properties = Map::new();
    let mut active = BTreeSet::new();
    let Some(class) = class_for_name(index, class_name) else { return properties };
    let constructors: Vec<_> = class.methods.iter()
        .filter(|method| method.name == "<init>")
        .collect();
    if let Some(default_constructor) = constructors.iter()
        .find(|method| method.descriptor == "()V")
    {
        execute_constructor(index, class, default_constructor, &[], &mut properties, &mut active, 0);
    } else {
        for constructor in constructors {
            execute_constructor(index, class, constructor, &[], &mut properties, &mut active, 0);
        }
    }
    apply_class_getters(index, class, &mut properties);
    if let Some(drop) = compiled_item_drop(index, class) {
        properties.insert("custom_drop".to_owned(), json!(drop));
    }
    if let Some(quantity) = compiled_fixed_drop_quantity(index, class) {
        properties.insert("drop_amount".to_owned(), json!(quantity));
    }
    properties
}

fn number_text(value: &Value) -> Option<String> {
    let number = value.as_f64()?;
    if !number.is_finite() { return None; }
    if number.fract().abs() < f64::EPSILON { Some(format!("{number:.0}")) }
    else { Some(number.to_string()) }
}

pub fn source_fragment(index: &CompiledRegistryIndex, class_name: &str) -> String {
    fragment_from_properties(&extract_block_properties(index, class_name))
}

/// Recover legacy BlockFire registration calls from compiled class initializers and helpers.
/// The first argument must resolve to a registered block static field; dynamic expressions
/// are intentionally skipped rather than guessed.
pub fn scan_legacy_fire_info(
    index: &CompiledRegistryIndex,
) -> std::collections::BTreeMap<String, (u32, u32)> {
    let mut output = std::collections::BTreeMap::new();

    for class in index.parsed_classes.values() {
        for method in &class.methods {
            let Some(code) = method.code.as_ref() else { continue };
            let Ok(instructions) = decode_instructions(&code.code) else { continue };
            let mut stack = Vec::<ValueOnStack>::new();
            let mut locals = vec![ValueOnStack::Unknown; code.max_locals as usize];

            for instruction in &instructions {
                if let Some(value) = literal(class, instruction) {
                    stack.push(value);
                    continue;
                }
                if let Some(local) = load_local(instruction) {
                    stack.push(locals.get(local).cloned().unwrap_or(ValueOnStack::Unknown));
                    continue;
                }
                if let Some(local) = store_local(instruction) {
                    let value = pop(&mut stack);
                    if let Some(target) = locals.get_mut(local) {
                        *target = value;
                    }
                    continue;
                }

                match instruction.opcode {
                    0x01 => stack.push(ValueOnStack::Unknown),
                    0x57 => { let _ = pop(&mut stack); }
                    0x58 => { let _ = pop(&mut stack); let _ = pop(&mut stack); }
                    0x59 => {
                        let value = stack.last().cloned().unwrap_or(ValueOnStack::Unknown);
                        stack.push(value);
                    }
                    0xb2 => {
                        let cp = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                        let value = class.member_reference(cp).map(|(owner, field, _)| {
                            index.field_registry.get(&field)
                                .map(|registry| ValueOnStack::Field(registry.clone()))
                                .unwrap_or_else(|| ValueOnStack::Enum(format!(
                                    "{}.{field}", owner.rsplit('/').next().unwrap_or(&owner)
                                )))
                        }).unwrap_or(ValueOnStack::Unknown);
                        stack.push(value);
                    }
                    0xb3 => { let _ = pop(&mut stack); }
                    0xb6..=0xb9 => {
                        let cp = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                        let Some((owner, name, descriptor)) = class.member_reference(cp) else { continue };
                        let Some(parsed) = parse_method_descriptor(&descriptor).ok() else { continue };
                        let arguments = pop_arguments(&mut stack, parsed.argument_value_count());
                        let receiver = if instruction.opcode == 0xb8 {
                            ValueOnStack::Unknown
                        } else {
                            pop(&mut stack)
                        };

                        let owner_name = owner.rsplit('/').next().unwrap_or(&owner);
                        let fire_setter = (owner_name == "BlockFire"
                            && matches!(name.as_str(), "setFireInfo" | "func_180686_a"))
                            || (owner_name == "aqq" && name == "a");
                        if fire_setter && arguments.len() == 3 {
                            let registered_block = match &arguments[0] {
                                ValueOnStack::Field(registry) => Some(registry.clone()),
                                _ => None,
                            };
                            let encouragement = as_number(arguments.get(1)).filter(|value| *value >= 0.0).map(|v| v as u32);
                            let flammability = as_number(arguments.get(2)).filter(|value| *value >= 0.0).map(|v| v as u32);
                            if let (Some(registry), Some(encouragement), Some(flammability)) =
                                (registered_block, encouragement, flammability)
                            {
                                output.insert(registry, (encouragement.min(300), flammability.min(300)));
                            }
                        }

                        if !matches!(parsed.return_type, JvmType::Void) {
                            stack.push(ValueOnStack::Unknown);
                        }
                        let _ = receiver;
                    }
                    _ => {}
                }
            }
        }
    }

    output
}

fn fragment_from_properties(properties: &Map<String, Value>) -> String {
    if properties.is_empty() { return String::new(); }
    let mut output = String::from("\n/* Recovered from compiled block constructor bytecode. */\n");
    let hardness = properties.get("hardness").and_then(number_text);
    let resistance = properties.get("resistance").and_then(number_text);
    match (hardness, resistance) {
        (Some(hardness), Some(resistance)) => output.push_str(&format!(".strength({hardness}F, {resistance}F);\n")),
        (Some(hardness), None) => output.push_str(&format!(".destroyTime({hardness}F);\n")),
        (None, Some(resistance)) => output.push_str(&format!(".explosionResistance({resistance}F);\n")),
        _ => {}
    }
    if let Some(value) = properties.get("light_level").and_then(number_text) {
        output.push_str(&format!(".lightLevel(() -> {value});\n"));
    }
    if let Some(values) = properties.get("shape_box").and_then(Value::as_array) {
        let numbers: Vec<String> = values.iter().filter_map(number_text).collect();
        if numbers.len() == 6 { output.push_str(&format!("legacyShapeBox({});\n", numbers.join(", "))); }
    }
    if let Some(value) = properties.get("friction").and_then(number_text) {
        output.push_str(&format!(".friction({value}F);\n"));
    }
    if let Some(value) = properties.get("light_opacity").and_then(Value::as_i64) {
        output.push_str(&format!("setLightOpacity({value});\n"));
    }
    if let Some(value) = properties.get("harvest_level").and_then(Value::as_i64) {
        if let Some(tool) = properties.get("destroy_tool").and_then(Value::as_str) {
            output.push_str(&format!("setHarvestLevel(\"{}\", {value});\n", tool.to_ascii_lowercase()));
        } else {
            output.push_str(&format!(".harvestLevel({value});\n"));
        }
    }
    if properties.get("requires_correct_tool").and_then(Value::as_bool).unwrap_or(false) {
        output.push_str(".requiresCorrectToolForDrops();\n");
    }
    if properties.get("random_ticks").and_then(Value::as_bool).unwrap_or(false) {
        output.push_str(".randomTicks();\n");
    }
    if let Some(value) = properties.get("step_sound").and_then(Value::as_str) {
        output.push_str(&format!(".sound(SoundType.{value});\n"));
    }
    if properties.get("unbreakable").and_then(Value::as_bool).unwrap_or(false) {
        output.push_str("setBlockUnbreakable();\n");
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bytecode::classfile::{AttributeInfo, CodeAttribute};
    use crate::bytecode::ConstantPoolEntry;

    #[test]
    fn compiled_harvest_tool_supports_hoe() {
        let mut properties = Map::new();
        record_call(
            "setHarvestLevel",
            &[ValueOnStack::Text("hoe".into()), ValueOnStack::Number(1.0)],
            &mut properties,
        );
        assert_eq!(properties["destroy_tool"], "Hoe");
        assert_eq!(properties["harvest_level"], 1);
        assert_eq!(properties["requires_correct_tool"], true);
    }

    #[test]
    fn recovers_compiled_static_blockfire_registration_values() {
        use crate::bytecode::ConstantPoolEntry;

        let mut cp = vec![None; 21];
        cp[1] = Some(ConstantPoolEntry::Utf8("demo/FireInit".into()));
        cp[2] = Some(ConstantPoolEntry::Class { name_index: 1 });
        cp[3] = Some(ConstantPoolEntry::Utf8("demo/BlockInit".into()));
        cp[4] = Some(ConstantPoolEntry::Class { name_index: 3 });
        cp[5] = Some(ConstantPoolEntry::Utf8("RUBY_ORE".into()));
        cp[6] = Some(ConstantPoolEntry::Utf8("Lnet/minecraft/block/Block;".into()));
        cp[7] = Some(ConstantPoolEntry::NameAndType { name_index: 5, descriptor_index: 6 });
        cp[8] = Some(ConstantPoolEntry::Fieldref { class_index: 4, name_and_type_index: 7 });
        cp[9] = Some(ConstantPoolEntry::Utf8("net/minecraft/init/Blocks".into()));
        cp[10] = Some(ConstantPoolEntry::Class { name_index: 9 });
        cp[11] = Some(ConstantPoolEntry::Utf8("FIRE".into()));
        cp[12] = Some(ConstantPoolEntry::Utf8("Lnet/minecraft/block/BlockFire;".into()));
        cp[13] = Some(ConstantPoolEntry::NameAndType { name_index: 11, descriptor_index: 12 });
        cp[14] = Some(ConstantPoolEntry::Fieldref { class_index: 10, name_and_type_index: 13 });
        cp[15] = Some(ConstantPoolEntry::Utf8("net/minecraft/block/BlockFire".into()));
        cp[16] = Some(ConstantPoolEntry::Class { name_index: 15 });
        cp[17] = Some(ConstantPoolEntry::Utf8("func_180686_a".into()));
        cp[18] = Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/block/Block;II)V".into()));
        cp[19] = Some(ConstantPoolEntry::NameAndType { name_index: 17, descriptor_index: 18 });
        cp[20] = Some(ConstantPoolEntry::Methodref { class_index: 16, name_and_type_index: 19 });

        let class = ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 0x0021,
            this_class: 2,
            super_class: 0,
            interfaces: Vec::new(),
            constant_pool: cp,
            fields: Vec::new(),
            methods: vec![MemberInfo {
                access_flags: 0x0008,
                name: "<clinit>".into(),
                descriptor: "()V".into(),
                attributes: vec![AttributeInfo { name: "Code".into(), info: Vec::new() }],
                code: Some(CodeAttribute {
                    max_stack: 4,
                    max_locals: 0,
                    code: vec![
                        0xb2, 0x00, 0x0e,
                        0xb2, 0x00, 0x08,
                        0x08,
                        0x10, 0x14,
                        0xb6, 0x00, 0x14,
                        0xb1,
                    ],
                    exception_table: Vec::new(),
                    attributes: Vec::new(),
                    line_numbers: Vec::new(),
                }),
            }],
            attributes: Vec::new(),
            bootstrap_methods: Vec::new(),
        };
        let mut index = CompiledRegistryIndex::default();
        index.field_registry.insert("RUBY_ORE".into(), "ruby_ore".into());
        index.parsed_classes.insert("FireInit".into(), std::sync::Arc::new(class));

        let found = scan_legacy_fire_info(&index);
        assert_eq!(found.get("ruby_ore"), Some(&(5, 20)));
    }

    #[test]
    fn recovers_compiled_get_item_dropped_and_fixed_quantity() {
        let mut cp = vec![None; 18];
        cp[1] = Some(ConstantPoolEntry::Utf8("demo/RubyOre".into()));
        cp[2] = Some(ConstantPoolEntry::Class { name_index: 1 });
        cp[3] = Some(ConstantPoolEntry::Utf8("net/minecraft/block/Block".into()));
        cp[4] = Some(ConstantPoolEntry::Class { name_index: 3 });
        cp[5] = Some(ConstantPoolEntry::Utf8("getItemDropped".into()));
        cp[6] = Some(ConstantPoolEntry::Utf8(
            "(Lnet/minecraft/block/state/IBlockState;Ljava/util/Random;I)Lnet/minecraft/item/Item;".into()
        ));
        cp[7] = Some(ConstantPoolEntry::Utf8("demo/ItemInit".into()));
        cp[8] = Some(ConstantPoolEntry::Class { name_index: 7 });
        cp[9] = Some(ConstantPoolEntry::Utf8("RUBY_GEM".into()));
        cp[10] = Some(ConstantPoolEntry::Utf8("Lnet/minecraft/item/Item;".into()));
        cp[11] = Some(ConstantPoolEntry::NameAndType { name_index: 9, descriptor_index: 10 });
        cp[12] = Some(ConstantPoolEntry::Fieldref { class_index: 8, name_and_type_index: 11 });
        cp[13] = Some(ConstantPoolEntry::Utf8("quantityDropped".into()));
        cp[14] = Some(ConstantPoolEntry::Utf8("()I".into()));
        cp[15] = Some(ConstantPoolEntry::Utf8("demo/BaseOreBlock".into()));
        cp[16] = Some(ConstantPoolEntry::Class { name_index: 15 });

        let class = ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 0x0021,
            this_class: 2,
            super_class: 16,
            interfaces: Vec::new(),
            constant_pool: cp,
            fields: Vec::new(),
            methods: vec![
                MemberInfo {
                    access_flags: 0x0001,
                    name: "getItemDropped".into(),
                    descriptor: "(Lnet/minecraft/block/state/IBlockState;Ljava/util/Random;I)Lnet/minecraft/item/Item;".into(),
                    attributes: vec![AttributeInfo { name: "Code".into(), info: Vec::new() }],
                    code: Some(CodeAttribute {
                        max_stack: 1,
                        max_locals: 4,
                        code: vec![0xb2, 0x00, 0x0c, 0xb0],
                        exception_table: Vec::new(),
                        attributes: Vec::new(),
                        line_numbers: Vec::new(),
                    }),
                },
            ],
            attributes: Vec::new(),
            bootstrap_methods: Vec::new(),
        };
        let path = PathBuf::from("RubyOre.class");
        let mut index = CompiledRegistryIndex::default();
        index.classes.insert("RubyOre".into(), crate::discovery::compiled_registry::CompiledClassInfo {
            class_name: "RubyOre".into(),
            superclass: "Block".into(),
            access_flags: 0x0021,
            path: path.clone(),
        });
        index.parsed_class_paths.insert(path, std::sync::Arc::new(class));

        // The ore inherits its fixed quantity from its registered custom base.
        let mut base_cp = vec![None; 7];
        base_cp[1] = Some(ConstantPoolEntry::Utf8("demo/BaseOreBlock".into()));
        base_cp[2] = Some(ConstantPoolEntry::Class { name_index: 1 });
        base_cp[3] = Some(ConstantPoolEntry::Utf8("net/minecraft/block/Block".into()));
        base_cp[4] = Some(ConstantPoolEntry::Class { name_index: 3 });
        base_cp[5] = Some(ConstantPoolEntry::Utf8("quantityDropped".into()));
        base_cp[6] = Some(ConstantPoolEntry::Utf8("()I".into()));
        let base_class = ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 0x0021,
            this_class: 2,
            super_class: 4,
            interfaces: Vec::new(),
            constant_pool: base_cp,
            fields: Vec::new(),
            methods: vec![MemberInfo {
                access_flags: 0x0001,
                name: "quantityDropped".into(),
                descriptor: "()I".into(),
                attributes: vec![AttributeInfo { name: "Code".into(), info: Vec::new() }],
                code: Some(CodeAttribute {
                    max_stack: 1,
                    max_locals: 1,
                    code: vec![0x06, 0xac],
                    exception_table: Vec::new(),
                    attributes: Vec::new(),
                    line_numbers: Vec::new(),
                }),
            }],
            attributes: Vec::new(),
            bootstrap_methods: Vec::new(),
        };
        let base_path = PathBuf::from("BaseOreBlock.class");
        index.classes.insert("BaseOreBlock".into(), crate::discovery::compiled_registry::CompiledClassInfo {
            class_name: "BaseOreBlock".into(),
            superclass: "Block".into(),
            access_flags: 0x0021,
            path: base_path.clone(),
        });
        index.parsed_class_paths.insert(base_path, std::sync::Arc::new(base_class));
        index.field_registry.insert("RUBY_GEM".into(), "ruby_gem".into());

        let found = extract_block_properties(&index, "RubyOre");
        assert_eq!(found["custom_drop"], "ruby_gem");
        assert_eq!(found["drop_amount"], 3);
    }

    #[test]
    fn recovers_compiled_block_item_drop_through_item_from_block() {
        let mut cp = vec![None; 20];
        cp[1] = Some(ConstantPoolEntry::Utf8("demo/RubyOre".into()));
        cp[2] = Some(ConstantPoolEntry::Class { name_index: 1 });
        cp[3] = Some(ConstantPoolEntry::Utf8("net/minecraft/block/Block".into()));
        cp[4] = Some(ConstantPoolEntry::Class { name_index: 3 });
        cp[5] = Some(ConstantPoolEntry::Utf8("getItemDropped".into()));
        cp[6] = Some(ConstantPoolEntry::Utf8(
            "(Lnet/minecraft/block/state/IBlockState;Ljava/util/Random;I)Lnet/minecraft/item/Item;".into()
        ));
        cp[7] = Some(ConstantPoolEntry::Utf8("demo/BlockInit".into()));
        cp[8] = Some(ConstantPoolEntry::Class { name_index: 7 });
        cp[9] = Some(ConstantPoolEntry::Utf8("RUBY_ORE".into()));
        cp[10] = Some(ConstantPoolEntry::Utf8("Lnet/minecraft/block/Block;".into()));
        cp[11] = Some(ConstantPoolEntry::NameAndType { name_index: 9, descriptor_index: 10 });
        cp[12] = Some(ConstantPoolEntry::Fieldref { class_index: 8, name_and_type_index: 11 });
        cp[13] = Some(ConstantPoolEntry::Utf8("net/minecraft/item/Item".into()));
        cp[14] = Some(ConstantPoolEntry::Class { name_index: 13 });
        cp[15] = Some(ConstantPoolEntry::Utf8("getItemFromBlock".into()));
        cp[16] = Some(ConstantPoolEntry::Utf8(
            "(Lnet/minecraft/block/Block;)Lnet/minecraft/item/Item;".into()
        ));
        cp[17] = Some(ConstantPoolEntry::NameAndType { name_index: 15, descriptor_index: 16 });
        cp[18] = Some(ConstantPoolEntry::Methodref { class_index: 14, name_and_type_index: 17 });

        let class = ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 0x0021,
            this_class: 2,
            super_class: 4,
            interfaces: Vec::new(),
            constant_pool: cp,
            fields: Vec::new(),
            methods: vec![MemberInfo {
                access_flags: 0x0001,
                name: "getItemDropped".into(),
                descriptor: "(Lnet/minecraft/block/state/IBlockState;Ljava/util/Random;I)Lnet/minecraft/item/Item;".into(),
                attributes: vec![AttributeInfo { name: "Code".into(), info: Vec::new() }],
                code: Some(CodeAttribute {
                    max_stack: 1,
                    max_locals: 4,
                    code: vec![0xb2, 0x00, 0x0c, 0xb8, 0x00, 0x12, 0xb0],
                    exception_table: Vec::new(),
                    attributes: Vec::new(),
                    line_numbers: Vec::new(),
                }),
            }],
            attributes: Vec::new(),
            bootstrap_methods: Vec::new(),
        };
        let path = PathBuf::from("RubyOre.class");
        let mut index = CompiledRegistryIndex::default();
        index.classes.insert("RubyOre".into(), crate::discovery::compiled_registry::CompiledClassInfo {
            class_name: "RubyOre".into(),
            superclass: "Block".into(),
            access_flags: 0x0021,
            path: path.clone(),
        });
        index.parsed_class_paths.insert(path, std::sync::Arc::new(class));
        index.field_registry.insert("RUBY_ORE".into(), "ruby_ore".into());

        let found = extract_block_properties(&index, "RubyOre");
        assert_eq!(found["custom_drop"], "ruby_ore");
    }

    #[test]
    fn extracts_legacy_setters_from_compiled_block_constructor() {
        let mut cp = vec![None; 36];
        cp[1] = Some(ConstantPoolEntry::Utf8("demo/GlowBlock".into()));
        cp[2] = Some(ConstantPoolEntry::Class { name_index: 1 });
        cp[3] = Some(ConstantPoolEntry::Utf8("net/minecraft/block/Block".into()));
        cp[4] = Some(ConstantPoolEntry::Class { name_index: 3 });
        cp[5] = Some(ConstantPoolEntry::Utf8("<init>".into()));
        cp[6] = Some(ConstantPoolEntry::Utf8("()V".into()));
        cp[7] = Some(ConstantPoolEntry::NameAndType { name_index: 5, descriptor_index: 6 });
        cp[8] = Some(ConstantPoolEntry::Methodref { class_index: 4, name_and_type_index: 7 });
        cp[9] = Some(ConstantPoolEntry::Utf8("setHardness".into()));
        cp[10] = Some(ConstantPoolEntry::Utf8("(F)Lnet/minecraft/block/Block;".into()));
        cp[11] = Some(ConstantPoolEntry::NameAndType { name_index: 9, descriptor_index: 10 });
        cp[12] = Some(ConstantPoolEntry::Methodref { class_index: 4, name_and_type_index: 11 });
        cp[13] = Some(ConstantPoolEntry::Utf8("setResistance".into()));
        cp[14] = Some(ConstantPoolEntry::Utf8("(F)Lnet/minecraft/block/Block;".into()));
        cp[15] = Some(ConstantPoolEntry::NameAndType { name_index: 13, descriptor_index: 14 });
        cp[16] = Some(ConstantPoolEntry::Methodref { class_index: 4, name_and_type_index: 15 });
        cp[17] = Some(ConstantPoolEntry::Utf8("setLightLevel".into()));
        cp[18] = Some(ConstantPoolEntry::Utf8("(F)Lnet/minecraft/block/Block;".into()));
        cp[19] = Some(ConstantPoolEntry::NameAndType { name_index: 17, descriptor_index: 18 });
        cp[20] = Some(ConstantPoolEntry::Methodref { class_index: 4, name_and_type_index: 19 });
        cp[21] = Some(ConstantPoolEntry::Utf8("setLightOpacity".into()));
        cp[22] = Some(ConstantPoolEntry::Utf8("(I)V".into()));
        cp[23] = Some(ConstantPoolEntry::NameAndType { name_index: 21, descriptor_index: 22 });
        cp[24] = Some(ConstantPoolEntry::Methodref { class_index: 4, name_and_type_index: 23 });
        cp[25] = Some(ConstantPoolEntry::Utf8("setTickRandomly".into()));
        cp[26] = Some(ConstantPoolEntry::Utf8("(Z)V".into()));
        cp[27] = Some(ConstantPoolEntry::NameAndType { name_index: 25, descriptor_index: 26 });
        cp[28] = Some(ConstantPoolEntry::Methodref { class_index: 4, name_and_type_index: 27 });
        cp[29] = Some(ConstantPoolEntry::Utf8("setHarvestLevel".into()));
        cp[30] = Some(ConstantPoolEntry::Utf8("(Ljava/lang/String;I)V".into()));
        cp[31] = Some(ConstantPoolEntry::NameAndType { name_index: 29, descriptor_index: 30 });
        cp[32] = Some(ConstantPoolEntry::Methodref { class_index: 4, name_and_type_index: 31 });
        cp[33] = Some(ConstantPoolEntry::Utf8("pickaxe".into()));
        cp[34] = Some(ConstantPoolEntry::String { string_index: 33 });
        cp[35] = Some(ConstantPoolEntry::Float(0.8));

        let code = vec![
            0x2a, 0xb7, 0x00, 0x08,
            0x2a, 0x0d, 0xb6, 0x00, 0x0c, 0x57,
            0x2a, 0x0d, 0xb6, 0x00, 0x10, 0x57,
            0x2a, 0x12, 0x23, 0xb6, 0x00, 0x14, 0x57,
            0x2a, 0x10, 0x04, 0xb6, 0x00, 0x18,
            0x2a, 0x04, 0xb6, 0x00, 0x1c,
            0x2a, 0x12, 0x22, 0x05, 0xb6, 0x00, 0x20,
            0xb1,
        ];
        let class = ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 0x0021,
            this_class: 2,
            super_class: 4,
            interfaces: Vec::new(),
            constant_pool: cp,
            fields: Vec::new(),
            methods: vec![MemberInfo {
                access_flags: 0x0001,
                name: "<init>".into(),
                descriptor: "()V".into(),
                attributes: vec![AttributeInfo { name: "Code".into(), info: Vec::new() }],
                code: Some(CodeAttribute {
                    max_stack: 3,
                    max_locals: 1,
                    code,
                    exception_table: Vec::new(),
                    attributes: Vec::new(),
                    line_numbers: Vec::new(),
                }),
            }],
            attributes: Vec::new(),
            bootstrap_methods: Vec::new(),
        };
        let mut index = CompiledRegistryIndex::default();
        let class = std::sync::Arc::new(class);
        let path = PathBuf::from("GlowBlock.class");
        index.classes.insert("GlowBlock".into(), crate::discovery::compiled_registry::CompiledClassInfo {
            class_name: "GlowBlock".into(),
            superclass: "Block".into(),
            access_flags: 0x0021,
            path: path.clone(),
        });
        index.parsed_class_paths.insert(path, class);
        let found = extract_block_properties(&index, "GlowBlock");
        assert_eq!(found["hardness"], 2.0);
        assert_eq!(found["resistance"], 1.2);
        assert_eq!(found["light_level"], 12.0);
        assert_eq!(found["light_opacity"], 4);
        assert_eq!(found["random_ticks"], true);
        assert_eq!(found["harvest_level"], 2);
        assert_eq!(found["destroy_tool"], "Pickaxe");
        let fragment = source_fragment(&index, "GlowBlock");
        assert!(fragment.contains(".lightLevel(() -> 12)"));
        let block_source = crate::targets::mcreator::elements::block::BlockSource {
            class_name: "GlowBlock".into(),
            superclass: "Block".into(),
            registry_name: "glow_block".into(),
            source_path: "GlowBlock.class".into(),
            source_text: fragment,
        };
        let normalized = crate::targets::mcreator::elements::block::source_block_properties(&block_source);
        assert_eq!(normalized["hardness"], 2.0);
        assert_eq!(normalized["resistance"], 1.2);
        assert_eq!(normalized["light_level"], 12.0);
        assert_eq!(normalized["light_opacity"], 4);
        assert_eq!(normalized["random_ticks"], true);
        assert_eq!(normalized["harvest_level"], 2);
        assert_eq!(normalized["destroy_tool"], "Pickaxe");
    }
}

#[derive(Clone)]
enum Item {
    Val(ValueOnStack),
    Inst(usize),
}

struct Instance {
    properties: Map<String, Value>,
    name: Option<String>,
}

fn extends_block(index: &CompiledRegistryIndex, internal_name: &str) -> bool {
    let mut current = internal_name.to_owned();
    for _ in 0..16 {
        if current == "net/minecraft/block/Block" { return true; }
        let Some(class) = class_for_name(index, &current) else {
            // The chain left the mod's own classes at a vanilla block type (BlockBush, BlockPane...).
            return current.starts_with("net/minecraft/block/");
        };
        let Some(parent) = class.super_name() else { return false };
        current = parent.to_owned();
    }
    false
}

fn values(items: Vec<Item>) -> Vec<ValueOnStack> {
    items.into_iter().map(|item| match item { Item::Val(v) => v, Item::Inst(_) => ValueOnStack::Unknown }).collect()
}

/// Recovers per-block properties from registration code such as
/// `FIELD = new BlockBasic("name").setLightLevel(0.5F)` stored with `putstatic`. Legacy mods
/// build hundreds of blocks from a few shared classes, so the class alone cannot say which
/// block glows or how hard it is. Keys are lower-case registry names without a namespace.
pub fn scan_block_instance_fragments(index: &CompiledRegistryIndex) -> std::collections::BTreeMap<String, String> {
    let mut output = std::collections::BTreeMap::new();
    for class in index.parsed_classes.values() {
        for method in &class.methods {
            let Some(code) = method.code.as_ref() else { continue };
            let Ok(instructions) = decode_instructions(&code.code) else { continue };
            if !instructions.iter().any(|i| i.opcode == 0xb3) { continue; }
            let mut instances: Vec<Instance> = Vec::new();
            let mut stack: Vec<Item> = Vec::new();
            let mut locals = vec![Item::Val(ValueOnStack::Unknown); code.max_locals as usize + 1];
            let mut active = BTreeSet::new();
            let pop_item = |stack: &mut Vec<Item>| stack.pop().unwrap_or(Item::Val(ValueOnStack::Unknown));
            for instruction in &instructions {
                if let Some(value) = literal(class, instruction) { stack.push(Item::Val(value)); continue; }
                if let Some(local) = load_local(instruction) {
                    stack.push(locals.get(local).cloned().unwrap_or(Item::Val(ValueOnStack::Unknown)));
                    continue;
                }
                if let Some(local) = store_local(instruction) {
                    let item = pop_item(&mut stack);
                    if let Some(target) = locals.get_mut(local) { *target = item; }
                    continue;
                }
                match instruction.opcode {
                    0x01 => stack.push(Item::Val(ValueOnStack::Unknown)),
                    0x57 => { pop_item(&mut stack); }
                    0x58 => { pop_item(&mut stack); pop_item(&mut stack); }
                    0x59 => { let top = stack.last().cloned().unwrap_or(Item::Val(ValueOnStack::Unknown)); stack.push(top); }
                    0xbb => {
                        let cp = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                        match class.class_name(cp) {
                            Some(name) if extends_block(index, name) => {
                                instances.push(Instance { properties: Map::new(), name: None });
                                stack.push(Item::Inst(instances.len() - 1));
                            }
                            _ => stack.push(Item::Val(ValueOnStack::Unknown)),
                        }
                    }
                    0xb2 => {
                        let cp = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                        stack.push(Item::Val(match class.member_reference(cp) {
                            Some((owner, field, _)) => ValueOnStack::Enum(format!("{}.{field}", owner.rsplit('/').next().unwrap_or(&owner))),
                            None => ValueOnStack::Unknown,
                        }));
                    }
                    0xb3 => {
                        if let Item::Inst(id) = pop_item(&mut stack) {
                            let instance = &instances[id];
                            let name = instance.properties.get("registry_name").and_then(Value::as_str)
                                .map(str::to_owned).or_else(|| instance.name.clone())
                                .or_else(|| instance.properties.get("unlocalized_name").and_then(Value::as_str).map(str::to_owned));
                            if let Some(name) = name {
                                let fragment = fragment_from_properties(&instance.properties);
                                if !fragment.is_empty() { output.insert(name.to_ascii_lowercase(), fragment); }
                            }
                        }
                    }
                    0xb4 => { pop_item(&mut stack); stack.push(Item::Val(ValueOnStack::Unknown)); }
                    0xb5 => { pop_item(&mut stack); pop_item(&mut stack); }
                    0xb6..=0xb9 => {
                        let cp = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                        let Some((owner, name, descriptor)) = class.member_reference(cp) else { continue };
                        let Some(parsed) = parse_method_descriptor(&descriptor).ok() else { continue };
                        let count = parsed.argument_value_count();
                        let split = stack.len().saturating_sub(count);
                        let mut raw = stack.split_off(split);
                        while raw.len() < count { raw.insert(0, Item::Val(ValueOnStack::Unknown)); }
                        let args = values(raw);
                        let receiver = if instruction.opcode == 0xb8 { Item::Val(ValueOnStack::Unknown) } else { pop_item(&mut stack) };
                        match receiver {
                            Item::Inst(id) if name == "<init>" => {
                                if let Some(owner_class) = class_for_name(index, &owner) {
                                    if let Some(constructor) = owner_class.methods.iter()
                                        .find(|candidate| candidate.name == "<init>" && candidate.descriptor == descriptor)
                                    {
                                        execute_constructor(index, owner_class, constructor, &args, &mut instances[id].properties, &mut active, 0);
                                    }
                                    apply_class_getters(index, owner_class, &mut instances[id].properties);
                                }
                                instances[id].name = args.iter().find_map(|value| as_text(Some(value)));
                            }
                            Item::Inst(id) => {
                                record_call(&name, &args, &mut instances[id].properties);
                                if !matches!(parsed.return_type, JvmType::Void) {
                                    stack.push(if parsed.return_type.is_reference() { Item::Inst(id) } else { Item::Val(ValueOnStack::Unknown) });
                                }
                            }
                            _ => {
                                if !matches!(parsed.return_type, JvmType::Void) { stack.push(Item::Val(ValueOnStack::Unknown)); }
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    output
}

#[cfg(test)]
mod debug_probe {
    #[test]
    #[ignore]
    fn probe_real_mod() {
        let Ok(root) = std::env::var("MODPORT_PROBE_ROOT") else { return };
        let index = crate::discovery::compiled_registry::scan_compiled_registrations(&[std::path::PathBuf::from(root)]).unwrap();
        let fragments = super::scan_block_instance_fragments(&index);
        println!("CLASSES {} main={:?}", index.parsed_classes.len(), index.parsed_classes.keys().filter(|k| k.contains("OreSpawnMain")).collect::<Vec<_>>());
        for (k, c) in index.parsed_classes.iter().filter(|(k, _)| k.ends_with("OreSpawnMain")) {
            for m in &c.methods { if let Some(code) = m.code.as_ref() { let ok = super::decode_instructions(&code.code).is_ok(); let n = super::decode_instructions(&code.code).map(|v| v.iter().filter(|i| i.opcode == 0xb3).count()).unwrap_or(0); if n > 5 || !ok { println!("M {k}.{} len={} ok={ok} putstatic={n}", m.name, code.code.len()); } } }
        }
        println!("INSTANCES {} light={} ", fragments.len(), fragments.values().filter(|f| f.contains("lightLevel")).count());
        for key in ["extremetorch", "crystaltorch", "pizza", "ducttape", "krakenrepellent"] { println!("FRAG {key}: {:?}", fragments.get(key)); }
        for class in ["BlockBasic", "BlockCappedPlant", "BlockBasicBoolState", "BlockBasicGlass"] {
            let props = super::extract_block_properties(&index, class);
            println!("{class}: {props:?} | fragment: {:?}", super::source_fragment(&index, class));
        }
    }
}
