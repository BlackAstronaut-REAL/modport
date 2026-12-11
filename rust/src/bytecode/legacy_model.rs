use anyhow::{bail, Context, Result};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use crate::bytecode::classfile::{ClassFile, ConstantPoolEntry, ConstantValue};
use crate::bytecode::{decode_instructions, parse_method_descriptor, Instruction, JvmType};
use crate::model::{Cube, ParsedModel, Part};

#[derive(Debug, Clone)]
struct LegacyPart {
    name: String,
    texture_u: i32,
    texture_v: i32,
    offset: [f64; 3],
    rotation: [f64; 3],
    mirror: bool,
    texture_prefix: String,
    cubes: Vec<Cube>,
    parent: Option<String>,
    source_index: usize,
}

impl LegacyPart {
    fn new(name: String, source_index: usize) -> Self {
        Self {
            name, texture_u: 0, texture_v: 0, offset: [0.0; 3],
            rotation: [0.0; 3], mirror: false, texture_prefix: String::new(),
            cubes: Vec::new(), parent: None, source_index,
        }
    }
}

#[derive(Debug, Clone)]
struct CubeData {
    x: f64, y: f64, z: f64,
    dx: f64, dy: f64, dz: f64,
    texture_u: i32, texture_v: i32,
    inflate: f64, mirror: bool,
    owner: Option<usize>,
}

impl Default for CubeData {
    fn default() -> Self {
        Self { x:0.0, y:0.0, z:0.0, dx:0.0, dy:0.0, dz:0.0, texture_u:0, texture_v:0, inflate:0.0, mirror:false, owner:None }
    }
}

#[derive(Debug, Clone)]
enum Value {
    This,
    Number(f64),
    Boolean(bool),
    String(String),
    Object(usize),
    CubeList(usize),
    Cube(usize),
    Opaque(String),
    Null,
}

impl Value {
    fn number(&self) -> Option<f64> {
        match self { Self::Number(v) => Some(*v), Self::Boolean(v) => Some(if *v {1.0} else {0.0}), _ => None }
    }
    fn boolean(&self) -> Option<bool> {
        match self { Self::Boolean(v) => Some(*v), Self::Number(v) => Some(*v != 0.0), _ => None }
    }
}

#[derive(Debug, Clone)]
struct ConstructorResult {
    parts: Vec<LegacyPart>,
    texture_width: u32,
    texture_height: u32,
    scalar_fields: HashMap<String, f64>,
    warnings: Vec<String>,
    cube_count: usize,
}

fn legacy_model_parent_class_path(path: &Path, parent_internal_name: &str) -> Option<PathBuf> {
    let lower = parent_internal_name.to_ascii_lowercase();
    if lower.starts_with("java/")
        || lower.starts_with("javax/")
        || lower.starts_with("net/minecraft/")
        || lower.starts_with("net/minecraftforge/")
        || lower.starts_with("com/mojang/")
    {
        return None;
    }
    let parent_simple = parent_internal_name.rsplit('/').next()?;
    let parent_file = format!("{parent_simple}.class");
    let relative_path = PathBuf::from(format!("{parent_internal_name}.class"));
    let current = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    let mut candidates = Vec::new();
    if let Some(directory) = path.parent() {
        candidates.push(directory.join(&parent_file));
        for ancestor in directory.ancestors() {
            candidates.push(ancestor.join(&relative_path));
        }
    }
    candidates.dedup();
    candidates.into_iter().find(|candidate| {
        candidate.is_file()
            && candidate.canonicalize().unwrap_or_else(|_| candidate.to_path_buf()) != current
    })
}

fn legacy_model_hierarchy_supported(
    path: &Path,
    class: &ClassFile,
    visited: &mut BTreeSet<PathBuf>,
    depth: usize,
) -> bool {
    if depth > 16 {
        return false;
    }
    let identity = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    if !visited.insert(identity) {
        return false;
    }
    let has_renderer_fields = class.fields.iter().any(|field| {
        field.descriptor.ends_with("ModelRenderer;")
            || field.descriptor.contains("ModelRenderer")
    });
    let super_name = class.super_name().unwrap_or_default();
    if has_renderer_fields
        || super_name.ends_with("ModelBase")
        || super_name.ends_with("ModelBiped")
        || super_name.ends_with("ModelPlayer")
    {
        return true;
    }
    let Some(parent_path) = legacy_model_parent_class_path(path, super_name) else {
        return false;
    };
    let Ok(parent_bytes) = fs::read(&parent_path) else { return false; };
    let Ok(parent_class) = ClassFile::parse(&parent_bytes) else { return false; };
    legacy_model_hierarchy_supported(&parent_path, &parent_class, visited, depth + 1)
}

fn legacy_model_hierarchy_has_biped_base(
    path: &Path,
    class: &ClassFile,
    visited: &mut BTreeSet<PathBuf>,
    depth: usize,
) -> bool {
    if depth > 16 { return false; }
    let identity = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    if !visited.insert(identity) { return false; }
    let parent = class.super_name().unwrap_or_default();
    if parent.ends_with("ModelBiped") || parent.ends_with("ModelPlayer") {
        return true;
    }
    let Some(parent_path) = legacy_model_parent_class_path(path, parent) else { return false; };
    let Ok(bytes) = fs::read(&parent_path) else { return false; };
    let Ok(parent_class) = ClassFile::parse(&bytes) else { return false; };
    legacy_model_hierarchy_has_biped_base(&parent_path, &parent_class, visited, depth + 1)
}

fn vanilla_biped_constructor_seed() -> ConstructorResult {
    // ModelBiped's superclass constructor creates these renderer parts and their
    // default cubes before a custom armor constructor adds its own geometry.
    // Reuse the source parser's canonical definitions to avoid drifting pivots,
    // UVs, mirroring, or inflation between source and compiled-class parsing.
    let parts: Vec<LegacyPart> = crate::source::legacy_model::vanilla_biped_base_parts_for_bytecode()
        .into_iter()
        .enumerate()
        .map(|(index, part)| LegacyPart {
            name: part.variable,
            texture_u: part.cubes.first().map(|cube| cube.uv_x).unwrap_or(0),
            texture_v: part.cubes.first().map(|cube| cube.uv_y).unwrap_or(0),
            offset: part.offset,
            rotation: part.rotation,
            mirror: part.cubes.iter().any(|cube| cube.mirror),
            texture_prefix: String::new(),
            cubes: part.cubes,
            parent: part.parent,
            source_index: index,
        })
        .collect();
    let cube_count = parts.iter().map(|part| part.cubes.len()).sum();
    ConstructorResult {
        parts,
        texture_width: 64,
        texture_height: 32,
        scalar_fields: HashMap::new(),
        warnings: Vec::new(),
        cube_count,
    }
}

/// ModelBiped renderer fields by canonical part name: MCP name, 1.8.9–1.12.2 SRG
/// name, and 1.7.10 SRG name. (`field_178723_h` is bipedRightArm and
/// `field_178721_j` bipedRightLeg; the left-hand fields are `_i` / `_k`.)
const BIPED_FIELD_ALIASES: &[(&str, &[&str])] = &[
    ("head", &["bipedHead", "field_78116_c"]),
    ("hat", &["bipedHeadwear", "field_178720_f", "field_78114_d"]),
    ("body", &["bipedBody", "field_78115_e"]),
    ("right_arm", &["bipedRightArm", "field_178723_h", "field_78112_f"]),
    ("left_arm", &["bipedLeftArm", "field_178724_i", "field_78113_g"]),
    ("right_leg", &["bipedRightLeg", "field_178721_j", "field_78123_h"]),
    ("left_leg", &["bipedLeftLeg", "field_178722_k", "field_78124_i"]),
];

fn canonical_biped_part_name(field: &str) -> &str {
    BIPED_FIELD_ALIASES.iter()
        .find(|(canonical, fields)| *canonical == field || fields.contains(&field))
        .map(|(canonical, _)| *canonical)
        .unwrap_or(field)
}

/// Resolve a `this.<field>` renderer reference. Inherited biped parts may be
/// stored under a different alias than the subclass bytecode uses (a parent
/// parsed as `head` while the armor class reads `field_78116_c`).
fn lookup_field_object(field_objects: &HashMap<String, usize>, name: &str) -> Option<usize> {
    if let Some(index) = field_objects.get(name) { return Some(*index); }
    let canonical = canonical_biped_part_name(name);
    let (_, fields) = BIPED_FIELD_ALIASES.iter().find(|(c, _)| *c == canonical)?;
    std::iter::once(canonical).chain(fields.iter().copied())
        .find_map(|alias| field_objects.get(alias).copied())
}

fn inherited_constructor_seed(model: &ParsedModel) -> ConstructorResult {
    // Seed with the parent's original JVM field names (`Part::variable`), not the
    // canonical display names, so the subclass's getfield/putfield references and
    // `cubeList.add(new ModelBox(...))` calls resolve to the inherited renderers.
    let legacy_name = |part: &Part| -> String {
        if part.variable.is_empty() { part.name.clone() } else { part.variable.clone() }
    };
    let by_display: HashMap<&str, String> = model.parts.iter()
        .map(|part| (part.name.as_str(), legacy_name(part))).collect();
    let parts: Vec<LegacyPart> = model.parts.iter().enumerate().map(|(index, part)| {
        LegacyPart {
            name: legacy_name(part),
            texture_u: part.cubes.first().map(|cube| cube.uv_x).unwrap_or(0),
            texture_v: part.cubes.first().map(|cube| cube.uv_y).unwrap_or(0),
            offset: part.offset,
            rotation: part.rotation,
            mirror: part.cubes.iter().any(|cube| cube.mirror),
            texture_prefix: String::new(),
            cubes: part.cubes.clone(),
            parent: part.parent.as_ref().map(|parent| {
                by_display.get(parent.as_str()).cloned().unwrap_or_else(|| parent.clone())
            }),
            source_index: index,
        }
    }).collect();
    let cube_count = parts.iter().map(|part| part.cubes.len()).sum();
    ConstructorResult {
        parts,
        texture_width: model.texture_width,
        texture_height: model.texture_height,
        scalar_fields: model.scalar_fields.iter().map(|(name, value)| (name.clone(), *value)).collect(),
        warnings: model.warnings.clone(),
        cube_count,
    }
}

fn u16_at(bytes: &[u8], offset: usize) -> Option<u16> {
    Some(u16::from_be_bytes([*bytes.get(offset)?, *bytes.get(offset+1)?]))
}

fn local_index(instruction: &Instruction) -> Option<usize> {
    let op = instruction.opcode;
    let implicit = match op {
        0x1a..=0x1d => Some((op - 0x1a) as usize),
        0x1e..=0x21 => Some((op - 0x1e) as usize),
        0x22..=0x25 => Some((op - 0x22) as usize),
        0x26..=0x29 => Some((op - 0x26) as usize),
        0x2a..=0x2d => Some((op - 0x2a) as usize),
        0x3b..=0x3e => Some((op - 0x3b) as usize),
        0x3f..=0x42 => Some((op - 0x3f) as usize),
        0x43..=0x46 => Some((op - 0x43) as usize),
        0x47..=0x4a => Some((op - 0x47) as usize),
        0x4b..=0x4e => Some((op - 0x4b) as usize),
        _ => None,
    };
    if implicit.is_some() { return implicit; }
    match op {
        0x15..=0x19 | 0x36..=0x3a | 0xa9 => instruction.operands.first().map(|v| *v as usize),
        0xc4 if instruction.operands.len() >= 3 => u16_at(&instruction.operands, 1).map(|v| v as usize),
        _ => None,
    }
}

fn push_constant(class: &ClassFile, instruction: &Instruction) -> Option<Value> {
    let op = instruction.opcode;
    let value = match op {
        0x02 => -1.0,
        0x03..=0x08 => (op - 0x03) as f64,
        0x09..=0x0a => (op - 0x09) as f64,
        0x0b..=0x0d => (op - 0x0b) as f64,
        0x0e..=0x0f => (op - 0x0e) as f64,
        0x10 => *instruction.operands.first()? as i8 as f64,
        0x11 => i16::from_be_bytes(instruction.operands.get(0..2)?.try_into().ok()?) as f64,
        _ => {
            let index = match op {
                0x12 => *instruction.operands.first()? as u16,
                0x13 | 0x14 => u16_at(&instruction.operands, 0)?,
                _ => return None,
            };
            return match class.constant(index)? {
                ConstantValue::Integer(v) => Some(Value::Number(v as f64)),
                ConstantValue::Float(v) => Some(Value::Number(v as f64)),
                ConstantValue::Long(v) => Some(Value::Number(v as f64)),
                ConstantValue::Double(v) => Some(Value::Number(v)),
                ConstantValue::String(v) => Some(Value::String(v)),
                ConstantValue::Class(v) => Some(Value::Opaque(v)),
            };
        }
    };
    Some(Value::Number(value))
}

fn pop(stack: &mut Vec<Value>) -> Value { stack.pop().unwrap_or(Value::Null) }

fn pop_n(stack: &mut Vec<Value>, count: usize) -> Vec<Value> {
    let missing = count.saturating_sub(stack.len());
    let mut values = vec![Value::Null; missing];
    let split = stack.len().saturating_sub(count);
    values.extend(stack.drain(split..));
    values
}

fn descriptor_slots(descriptor: &str) -> Result<Vec<JvmType>> {
    Ok(parse_method_descriptor(descriptor)?.parameters)
}

fn apply_binary(op: u8, stack: &mut Vec<Value>) {
    let right = pop(stack);
    let left = pop(stack);
    let result = match (left.number(), right.number()) {
        (Some(a), Some(b)) => {
            let value = match op {
                0x60..=0x63 => a + b,
                0x64..=0x67 => a - b,
                0x68..=0x6b => a * b,
                0x6c..=0x6f => if b.abs() > f64::EPSILON {a / b} else {0.0},
                0x70..=0x73 => if b.abs() > f64::EPSILON {a % b} else {0.0},
                _ => 0.0,
            };
            Value::Number(value)
        }
        _ => Value::Number(0.0),
    };
    stack.push(result);
}

fn constant_class_name(class: &ClassFile, index: u16) -> Option<String> {
    match class.constant_pool.get(index as usize)?.as_ref()? {
        ConstantPoolEntry::Class { name_index } => class.utf8(*name_index).map(str::to_owned),
        _ => None,
    }
}

fn model_renderer_position_axis(name: &str) -> Option<usize> {
    match name {
        "field_78800_c" | "rotationPointX" => Some(0),
        "field_78797_d" | "rotationPointY" => Some(1),
        "field_78798_e" | "rotationPointZ" => Some(2),
        _ => None,
    }
}

fn run_constructor(
    class: &ClassFile,
    method: &crate::bytecode::MemberInfo,
    supplied_args: &[serde_json::Value],
    seed: Option<&ConstructorResult>,
) -> Result<ConstructorResult> {
    let code = method.code.as_ref().context("Model initializer has no Code attribute")?;
    let instructions = decode_instructions(&code.code)?;
    let descriptor = parse_method_descriptor(&method.descriptor)?;
    let mut locals = HashMap::<usize, Value>::new();
    locals.insert(0, Value::This);

    let mut slot = 1usize;
    for (index, parameter) in descriptor.parameters.iter().enumerate() {
        let supplied = supplied_args.get(index);
        let value = if let Some(value) = supplied {
            if let Some(number) = value.as_f64().or_else(|| value.as_i64().map(|v| v as f64)) {
                Value::Number(number)
            } else if let Some(boolean) = value.as_bool() {
                Value::Boolean(boolean)
            } else if let Some(string) = value.as_str() {
                Value::String(string.to_owned())
            } else {
                Value::Opaque(format!("constructor_arg_{index}"))
            }
        } else {
            match parameter {
                JvmType::Boolean => Value::Boolean(false),
                JvmType::Byte | JvmType::Char | JvmType::Int | JvmType::Long | JvmType::Float | JvmType::Double | JvmType::Short => Value::Number(0.0),
                JvmType::Object(name) => Value::Opaque(name.clone()),
                JvmType::Array(_) => Value::Opaque(format!("array_arg_{index}")),
                JvmType::Void => Value::Null,
            }
        };
        locals.insert(slot, value);
        slot += parameter.slots();
    }

    let mut stack = Vec::<Value>::new();
    let mut parts = seed.map(|state| state.parts.clone()).unwrap_or_default();
    let mut field_objects: HashMap<String, usize> = parts.iter().enumerate()
        .map(|(index, part)| (part.name.clone(), index)).collect();
    let mut cube_objects = Vec::<CubeData>::new();
    let mut texture_offsets = HashMap::<String, (i32, i32)>::new();
    let mut texture_width = seed.map(|state| state.texture_width).unwrap_or(64);
    let mut texture_height = seed.map(|state| state.texture_height).unwrap_or(32);
    let mut scalar_fields = seed.map(|state| state.scalar_fields.clone()).unwrap_or_default();
    let mut warnings = seed.map(|state| state.warnings.clone()).unwrap_or_default();

    for instruction in &instructions {
        let op = instruction.opcode;

        // Local loads.
        if let Some(index) = local_index(instruction) {
            let effective = if op == 0xc4 { instruction.operands.first().copied().unwrap_or(0) } else { op };
            if matches!(effective, 0x15..=0x19 | 0x1a..=0x2d) {
                stack.push(locals.get(&index).cloned().unwrap_or(Value::Opaque(format!("local{index}"))));
                continue;
            }
            if matches!(effective, 0x36..=0x3a | 0x3b..=0x4e) {
                locals.insert(index, pop(&mut stack));
                continue;
            }
        }

        if let Some(value) = push_constant(class, instruction) {
            if matches!(op, 0x02..=0x14) {
                stack.push(value);
                continue;
            }
        }

        match op {
            0xbb => {
                let index = u16_at(&instruction.operands, 0).unwrap_or(0);
                let name = constant_class_name(class, index).unwrap_or_default();
                if name.ends_with("ModelRenderer") || name.ends_with("ModelBox") {
                    if name.ends_with("ModelRenderer") {
                        let part_index = parts.len();
                        parts.push(LegacyPart::new(format!("__tmp_{part_index}"), part_index));
                        stack.push(Value::Object(part_index));
                    } else {
                        let cube_index = cube_objects.len();
                        cube_objects.push(CubeData::default());
                        stack.push(Value::Cube(cube_index));
                    }
                } else {
                    stack.push(Value::Opaque(name));
                }
            }
            0x59 => {
                if let Some(value) = stack.last().cloned() { stack.push(value); }
            }
            0x5a => { // dup_x1
                if stack.len() >= 2 {
                    let a = pop(&mut stack); let b = pop(&mut stack);
                    stack.push(a.clone()); stack.push(b); stack.push(a);
                }
            }
            0x5c => { // dup2 (common for category-2 numeric or two refs)
                if stack.len() >= 2 {
                    let a = stack[stack.len()-2].clone();
                    let b = stack[stack.len()-1].clone();
                    stack.push(a); stack.push(b);
                } else if let Some(value) = stack.last().cloned() { stack.push(value); }
            }
            0x57 => { let _ = pop(&mut stack); }
            0x58 => { let _ = pop(&mut stack); let _ = pop(&mut stack); }
            0x60..=0x73 => apply_binary(op, &mut stack),
            0x74..=0x77 => {
                let value = pop(&mut stack);
                stack.push(Value::Number(-value.number().unwrap_or(0.0)));
            }
            0x84 => {
                if instruction.operands.len() >= 2 {
                    let index = instruction.operands[0] as usize;
                    let delta = instruction.operands[1] as i8 as f64;
                    let current = locals.get(&index).and_then(Value::number).unwrap_or(0.0);
                    locals.insert(index, Value::Number(current + delta));
                }
            }
            0x85..=0x93 | 0x94..=0x98 => { /* numeric conversions/comparisons retain no model data */ }
            0xb2 | 0xb4 => {
                let cp_index = u16_at(&instruction.operands, 0).unwrap_or(0);
                let reference = class.member_reference(cp_index);
                if op == 0xb2 {
                    if let Some((_, name, _)) = reference {
                        stack.push(Value::Opaque(name));
                    }
                } else {
                    let owner = pop(&mut stack);
                    if let Some((_, name, _)) = reference {
                        match owner {
                            Value::Object(part_index) if name == "field_78804_l" || name == "cubeList" => {
                                stack.push(Value::CubeList(part_index));
                            }
                            Value::Object(part_index) => {
                                if let Some(part) = parts.get(part_index) {
                                    let value = if let Some(axis) = model_renderer_position_axis(&name) {
                                        Value::Number(part.offset[axis])
                                    } else {
                                        match name.as_str() {
                                            "field_78795_f" | "rotateAngleX" => Value::Number(part.rotation[0]),
                                            "field_78796_g" | "rotateAngleY" => Value::Number(part.rotation[1]),
                                            "field_78808_h" | "rotateAngleZ" => Value::Number(part.rotation[2]),
                                            _ => Value::Opaque(name),
                                        }
                                    };
                                    stack.push(value);
                                } else {
                                    stack.push(Value::Opaque(name));
                                }
                            }
                            Value::This if lookup_field_object(&field_objects, &name).is_some() => {
                                if let Some(index) = lookup_field_object(&field_objects, &name) {
                                    stack.push(Value::Object(index));
                                } else {
                                    stack.push(Value::Opaque(name));
                                }
                            }
                            Value::This if name == "field_78090_t" || name == "textureWidth" => {
                                stack.push(Value::Opaque("__texture_width".into()));
                            }
                            Value::This if name == "field_78089_u" || name == "textureHeight" => {
                                stack.push(Value::Opaque("__texture_height".into()));
                            }
                            _ => stack.push(Value::Opaque(name)),
                        }
                    }
                }
            }
            0xb3 => { let _ = pop(&mut stack); }
            0xb5 => {
                let cp_index = u16_at(&instruction.operands, 0).unwrap_or(0);
                let reference = class.member_reference(cp_index);
                let value = pop(&mut stack);
                let owner = pop(&mut stack);
                if let Some((_, name, _)) = reference {
                    match value {
                        Value::Object(index) => {
                            if let Some(part) = parts.get_mut(index) {
                                part.name = name.clone();
                            }
                            field_objects.insert(name, index);
                        }
                        Value::Number(number) => {
                            match &owner {
                                Value::This => {
                                    if name == "field_78090_t" || name == "textureWidth" {
                                        texture_width = (number as i64).max(1) as u32;
                                    } else if name == "field_78089_u" || name == "textureHeight" {
                                        texture_height = (number as i64).max(1) as u32;
                                    } else {
                                        scalar_fields.insert(name.clone(), number);
                                    }
                                }
                                Value::Object(index) => {
                                    if let Some(part) = parts.get_mut(*index) {
                                        if let Some(axis) = model_renderer_position_axis(&name) {
                                            part.offset[axis] = number;
                                        } else {
                                            match name.as_str() {
                                                "field_78809_i" | "mirror" => part.mirror = number != 0.0,
                                                "field_78795_f" | "rotateAngleX" | "xRot" => part.rotation[0] = number,
                                                "field_78796_g" | "rotateAngleY" | "yRot" => part.rotation[1] = number,
                                                "field_78808_h" | "rotateAngleZ" | "zRot" => part.rotation[2] = number,
                                                _ => {}
                                            }
                                        }
                                    }
                                }
                                _ => {}
                            }
                        }
                        Value::Boolean(boolean) => {
                            if let Value::Object(index) = owner {
                                if let Some(part) = parts.get_mut(index) {
                                    if name == "field_78809_i" || name == "mirror" {
                                        part.mirror = boolean;
                                    }
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
            0xb6 | 0xb7 | 0xb8 | 0xb9 => {
                let cp_index = u16_at(&instruction.operands, 0).unwrap_or(0);
                let reference = class.member_reference(cp_index);
                let Some((owner_name, name, desc)) = reference else {
                    continue;
                };
                let parameters = descriptor_slots(&desc)?;
                let args = pop_n(&mut stack, parameters.len());
                let receiver = if op == 0xb8 { Value::Null } else { pop(&mut stack) };

                // ModelBase / ModelBiped constructors may provide explicit
                // atlas dimensions as their final two integer parameters.
                if name == "<init>"
                    && matches!(&receiver, Value::This)
                    && (owner_name.ends_with("ModelBase") || owner_name.ends_with("ModelBiped") || owner_name.ends_with("ModelPlayer"))
                {
                    if parameters.len() >= 2
                        && matches!(parameters.get(parameters.len()-2), Some(JvmType::Int))
                        && matches!(parameters.last(), Some(JvmType::Int))
                    {
                        if let (Some(width), Some(height)) = (
                            args.get(args.len().saturating_sub(2)).and_then(Value::number),
                            args.last().and_then(Value::number),
                        ) {
                            texture_width = (width as i64).max(1) as u32;
                            texture_height = (height as i64).max(1) as u32;
                        }
                    }
                    continue;
                }

                if name == "<init>" && owner_name.ends_with("ModelRenderer") {
                    if let Value::Object(index) = receiver {
                        let numeric: Vec<f64> = args.iter().filter_map(Value::number).collect();
                        if numeric.len() >= 2 {
                            if let Some(part) = parts.get_mut(index) {
                                part.texture_u = numeric[numeric.len()-2] as i32;
                                part.texture_v = numeric[numeric.len()-1] as i32;
                            }
                        }
                        // A ModelBase;String constructor carries a texture prefix.
                        if let Some(Value::String(prefix)) = args.last() {
                            if let Some(part) = parts.get_mut(index) { part.texture_prefix = prefix.clone(); }
                        }
                    }
                    continue;
                }

                if name == "<init>" && owner_name.ends_with("ModelBox") {
                    if let Value::Cube(cube_index) = receiver {
                        let numbers: Vec<f64> = args.iter().filter_map(Value::number).collect();
                        // Arguments: renderer, u, v, x, y, z, dx, dy, dz, delta, mirror.
                        if numbers.len() >= 8 {
                            let mut cube = CubeData::default();
                            let start = if args.first().map(|v| matches!(v, Value::Object(_))).unwrap_or(false) { 1 } else { 0 };
                            let tail: Vec<Value> = args.iter().skip(start).cloned().collect();
                            if tail.len() >= 8 {
                                let values: Vec<f64> = tail.iter().map(|v| v.number().unwrap_or(0.0)).collect();
                                cube.texture_u = values[0] as i32;
                                cube.texture_v = values[1] as i32;
                                cube.x=values[2]; cube.y=values[3]; cube.z=values[4];
                                cube.dx=values[5]; cube.dy=values[6]; cube.dz=values[7];
                                if values.len() > 8 { cube.inflate=values[8]; }
                                cube.mirror=tail.get(9).and_then(Value::boolean).unwrap_or(false);
                                cube.owner = args.first().and_then(|v| if let Value::Object(i)=v {Some(*i)} else {None});
                                cube_objects[cube_index] = cube;
                            }
                        }
                    }
                    continue;
                }

                if name == "setTextureSize" || name == "func_78787_b" {
                    if let (Some(width),Some(height))=(args.first().and_then(Value::number),args.get(1).and_then(Value::number)) {
                        // ModelRenderer.setTextureSize can override dimensions
                        // inherited from ModelBase on custom armor meshes.
                        texture_width=texture_width.max((width as i64).max(1) as u32);
                        texture_height=texture_height.max((height as i64).max(1) as u32);
                    }
                    continue;
                }

                if name == "setTextureOffset" || name == "func_78784_a" || name == "func_78085_a" {
                    if let (Value::Object(index),Some(u),Some(v))=(receiver.clone(),args.first().and_then(Value::number),args.get(1).and_then(Value::number)) {
                        if let Some(part)=parts.get_mut(index) {part.texture_u=u as i32;part.texture_v=v as i32;}
                        stack.push(receiver);
                    } else if let (Some(Value::String(key)),Some(u),Some(v))=(args.first(),args.get(1).and_then(Value::number),args.get(2).and_then(Value::number)) {
                        texture_offsets.insert(key.clone(),(u as i32,v as i32));
                    }
                    continue;
                }

                if name == "setRotationPoint" || name == "func_78793_a" {
                    if let Value::Object(index)=receiver {
                        let numbers:Vec<f64>=args.iter().filter_map(Value::number).collect();
                        if numbers.len()>=3 { if let Some(part)=parts.get_mut(index) {part.offset=[numbers[0],numbers[1],numbers[2]];} }
                    }
                    continue;
                }

                if name == "setRotateAngle" || name == "setRotationAngle" || name == "setRotation" || name == "setAngles" {
                    if let Value::Object(index)=args.first().cloned().unwrap_or(Value::Null) {
                        let numbers:Vec<f64>=args.iter().skip(1).filter_map(Value::number).collect();
                        if numbers.len()>=3 { if let Some(part)=parts.get_mut(index) {part.rotation=[numbers[0],numbers[1],numbers[2]];} }
                    }
                    continue;
                }

                if name == "addChild" || name == "func_78792_a" {
                    if let (Value::Object(parent),Some(Value::Object(child)))=(receiver,args.first()) {
                        let parent_name = parts.get(parent).map(|p|p.name.clone());
                        if let Some(child_part)=parts.get_mut(*child) {
                            child_part.parent=parent_name;
                        }
                    }
                    continue;
                }

                if name == "addBox" || name == "func_78789_a" || name == "func_78790_a" || name == "func_78786_a" {
                    if let Value::Object(index)=receiver {
                        let has_name=parameters.first().map(|p| matches!(p,JvmType::Object(name) if name=="java/lang/String")).unwrap_or(false);
                        let raw_name=if has_name { args.first().and_then(|v| if let Value::String(s)=v {Some(s.clone())} else {None}) } else {None};
                        let numbers:Vec<f64>=args.iter().skip(usize::from(has_name)).filter_map(Value::number).collect();
                        if numbers.len()>=6 {
                            let renderer_uv = parts.get(index).map(|part|(part.texture_u,part.texture_v)).unwrap_or((0,0));
                            let named_uv = raw_name.as_deref().and_then(|box_name| {
                                let prefix = parts.get(index).map(|part|part.texture_prefix.as_str()).unwrap_or("");
                                let prefixed = if prefix.is_empty() {
                                    box_name.to_owned()
                                } else {
                                    format!("{}.{}", prefix.trim_end_matches('.'), box_name)
                                };
                                texture_offsets.get(&prefixed).or_else(||texture_offsets.get(box_name)).copied()
                            });
                            let (uv_x,uv_y)=named_uv.unwrap_or(renderer_uv);
                            if let Some(part)=parts.get_mut(index) {
                                part.cubes.push(Cube {
                                    x:numbers[0],y:numbers[1],z:numbers[2],dx:numbers[3],dy:numbers[4],dz:numbers[5],
                                    uv_x,uv_y,mirror:part.mirror,
                                    inflate:numbers.get(6).copied().unwrap_or(0.0),
                                    name:raw_name.unwrap_or_else(|| format!("{}_cube_{}",part.name,part.cubes.len()+1)),
                                });
                            }
                        }
                    }
                    continue;
                }

                if name == "add" && (owner_name.contains("List") || owner_name.contains("Collection")) {
                    let mut added = false;
                    if let (Value::CubeList(owner),Some(Value::Cube(cube)))=(receiver,args.first()) {
                        if let (Some(part),Some(cube))=(parts.get_mut(owner),cube_objects.get(*cube)) {
                            let name=format!("{}_cube_{}",part.name,part.cubes.len()+1);
                            part.cubes.push(Cube {
                                x:cube.x,y:cube.y,z:cube.z,dx:cube.dx,dy:cube.dy,dz:cube.dz,
                                uv_x:cube.texture_u,uv_y:cube.texture_v,mirror:cube.mirror,inflate:cube.inflate,name,
                            });
                            added = true;
                        }
                    }
                    // List.add / Collection.add return boolean. Preserve that
                    // JVM stack value so a following POP cannot consume an
                    // unrelated renderer/constructor reference.
                    if desc.ends_with(")Z") {
                        stack.push(Value::Boolean(added));
                    }
                    continue;
                }

                // Consume unsupported method calls using descriptor arity, just
                // as Beta 12 did, so stale stack values cannot skew later ops.
                if !parameters.is_empty() || op != 0xb8 {
                    let _ = args;
                }
                if desc.ends_with(")V") {
                    // void result: nothing to push
                } else if owner_name.starts_with("java/lang/Math") && (name == "sin" || name == "cos") {
                    let arg = args.first().and_then(Value::number).unwrap_or(0.0);
                    stack.push(Value::Number(if name=="sin" {arg.sin()} else {arg.cos()}));
                } else {
                    stack.push(Value::Opaque(format!("{owner_name}.{name}")));
                }
            }
            0xc0 => { /* checkcast leaves the reference on the stack */ }
            0xbe => { let _ = pop(&mut stack); stack.push(Value::Number(0.0)); }
            0xb0..=0xb1 | 0xbf => break,
            _ => {}
        }
    }

    // Apply CubeList.add(ModelBox) objects after bytecode interpreted their constructors.
    // Any direct list-add above attached them at that exact call position.
    let mut ordered = Vec::<LegacyPart>::new();
    let mut part_indices = HashMap::<String, usize>::new();
    for mut part in parts {
        if let Some(index) = part_indices.get(&part.name).copied() {
            let existing = &mut ordered[index];
            for cube in part.cubes.drain(..) {
                let duplicate = existing.cubes.iter().any(|known| {
                    known.name == cube.name
                        && known.x == cube.x && known.y == cube.y && known.z == cube.z
                        && known.dx == cube.dx && known.dy == cube.dy && known.dz == cube.dz
                        && known.uv_x == cube.uv_x && known.uv_y == cube.uv_y
                });
                if !duplicate { existing.cubes.push(cube); }
            }
            if existing.parent.is_none() { existing.parent = part.parent; }
            if existing.offset == [0.0; 3] { existing.offset = part.offset; }
            if existing.rotation == [0.0; 3] { existing.rotation = part.rotation; }
            existing.mirror |= part.mirror;
        } else {
            let index = ordered.len();
            part_indices.insert(part.name.clone(), index);
            ordered.push(part);
        }
    }
    ordered.retain(|part| !part.cubes.is_empty() || part.parent.is_some());
    for (index, part) in ordered.iter_mut().enumerate() { part.source_index=index; }
    let cube_count = ordered.iter().map(|part|part.cubes.len()).sum();
    Ok(ConstructorResult {
        parts: ordered, texture_width, texture_height, scalar_fields, warnings, cube_count,
    })
}

fn method_initializes_model_geometry(
    class: &ClassFile,
    method: &crate::bytecode::MemberInfo,
) -> bool {
    if method.name == "<init>" || method.access_flags & 0x0008 != 0 {
        return false;
    }
    let Ok(descriptor) = parse_method_descriptor(&method.descriptor) else { return false; };
    if !descriptor.parameters.is_empty() || !method.descriptor.ends_with(")V") {
        return false;
    }
    let Some(code) = method.code.as_ref() else { return false; };
    let Ok(instructions) = decode_instructions(&code.code) else { return false; };
    instructions.iter().any(|instruction| match instruction.opcode {
        0xbb => {
            let index = u16_at(&instruction.operands, 0).unwrap_or(0);
            constant_class_name(class, index).is_some_and(|name| {
                name.ends_with("ModelRenderer") || name.ends_with("ModelBox")
            })
        }
        0xb6..=0xb9 => {
            let index = u16_at(&instruction.operands, 0).unwrap_or(0);
            class.member_reference(index).is_some_and(|(owner, name, _)| {
                (owner.ends_with("ModelRenderer") || owner.ends_with("ModelBox"))
                    && matches!(name.as_str(),
                        "addBox" | "func_78789_a" | "func_78790_a" | "func_78786_a"
                        | "addChild" | "func_78792_a" | "setTextureOffset" | "func_78784_a"
                        | "func_78085_a" | "setRotationPoint" | "func_78793_a")
            })
        }
        _ => false,
    })
}

/// Reconstruct the legacy ModelBase / ModelRenderer geometry directly from JVM
/// bytes. This replaces the old javap subprocess for 1.7.10–1.12.2 class files.
pub fn parse_legacy_class_file(path: &Path, constructor_args: &[serde_json::Value]) -> Result<ParsedModel> {
    parse_legacy_class_file_inner(path, constructor_args, &mut BTreeSet::new())
}

fn parse_legacy_class_file_inner(
    path: &Path,
    constructor_args: &[serde_json::Value],
    visited: &mut BTreeSet<PathBuf>,
) -> Result<ParsedModel> {
    let identity = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    if !visited.insert(identity) {
        bail!("Cyclic compiled model inheritance encountered at {}.", path.display());
    }
    let bytes=fs::read(path).with_context(||format!("Reading compiled model {}",path.display()))?;
    let class=ClassFile::parse(&bytes)?;
    let class_name=class.this_name().map(|v|v.rsplit('/').next().unwrap_or(v).to_owned())
        .unwrap_or_else(||path.file_stem().and_then(|v|v.to_str()).unwrap_or("LegacyModel").to_owned());
    let super_name=class.super_name().unwrap_or_default();
    let mut hierarchy_visited = BTreeSet::new();
    if !legacy_model_hierarchy_supported(path, &class, &mut hierarchy_visited, 0) {
        bail!("{} does not look like a legacy ModelBase/ModelRenderer model.",path.display());
    }

    // Shared armor base classes often own the common ModelRenderer bones and
    // cubes. Parse that parent first and seed the child interpreter with its
    // geometry so inherited fields and their attachments remain resolvable.
    let inherited_model = legacy_model_parent_class_path(path, super_name)
        .and_then(|parent_path| parse_legacy_class_file_inner(&parent_path, &[], visited).ok());
    let mut inherited_seed = inherited_model.as_ref().map(inherited_constructor_seed);
    if inherited_seed.is_none() {
        let mut biped_visited = BTreeSet::new();
        if legacy_model_hierarchy_has_biped_base(path, &class, &mut biped_visited, 0) {
            inherited_seed = Some(vanilla_biped_constructor_seed());
        }
    }

    let constructors:Vec<_>=class.methods.iter().filter(|method|method.name=="<init>").collect();
    if constructors.is_empty() { bail!("No JVM constructor was found in {}.",path.display()); }
    let mut candidates=Vec::new();
    for method in constructors {
        match run_constructor(&class,method,constructor_args,inherited_seed.as_ref()) {
            Ok(result)=>candidates.push((result,method.descriptor.clone())),
            Err(error)=>candidates.push((ConstructorResult {
                parts:inherited_seed.as_ref().map(|seed| seed.parts.clone()).unwrap_or_default(),
                texture_width:inherited_seed.as_ref().map(|seed| seed.texture_width).unwrap_or(64),
                texture_height:inherited_seed.as_ref().map(|seed| seed.texture_height).unwrap_or(32),
                scalar_fields:inherited_seed.as_ref().map(|seed| seed.scalar_fields.clone()).unwrap_or_default(),
                warnings:vec![format!("Constructor {} failed: {error}",method.descriptor)],
                cube_count:inherited_seed.as_ref().map(|seed| seed.cube_count).unwrap_or(0)
            },method.descriptor.clone()))
        }
    }
    candidates.sort_by(|(a,desc_a),(b,desc_b)| b.cube_count.cmp(&a.cube_count)
        .then_with(||b.parts.len().cmp(&a.parts.len()))
        .then_with(||desc_a.len().cmp(&desc_b.len())));
    let (mut best,descriptor)=candidates.into_iter().next().unwrap();

    // Legacy armor classes often split mesh construction across no-argument
    // helpers. Replay those helpers against the constructor's field state so
    // their additional ModelRenderer boxes are included in the exported mesh.
    for method in class.methods.iter().filter(|method| method_initializes_model_geometry(&class, method)) {
        match run_constructor(&class, method, &[], Some(&best)) {
            Ok(expanded) => {
                if expanded.cube_count > best.cube_count || expanded.parts.len() > best.parts.len() {
                    best = expanded;
                }
            }
            Err(error) => best.warnings.push(format!(
                "Model geometry helper '{}' could not be reconstructed: {error}",
                method.name
            )),
        }
    }

    if best.parts.is_empty() || best.cube_count == 0 {
        bail!("No ModelRenderer cubes were recovered from {}. Constructor tested: {descriptor}; helper initializers were also inspected.",path.display());
    }

    let mut parts=Vec::<Part>::new();
    let canonical_names: HashMap<String, String> = best.parts.iter()
        .map(|part| (part.name.clone(), canonical_biped_part_name(&part.name).to_owned()))
        .collect();
    let names:HashMap<String,String>=best.parts.iter().map(|part| {
        let name = canonical_names.get(&part.name).cloned().unwrap_or_else(|| part.name.clone());
        let parent = part.parent.as_ref().map(|parent| {
            canonical_names.get(parent).cloned().unwrap_or_else(|| parent.clone())
        }).unwrap_or_default();
        (name, parent)
    }).collect();
    for (index,legacy) in best.parts.iter().enumerate() {
        let name = canonical_names.get(&legacy.name).cloned().unwrap_or_else(|| legacy.name.clone());
        let parent = legacy.parent.as_ref().map(|parent| {
            canonical_names.get(parent).cloned().unwrap_or_else(|| parent.clone())
        });
        let mut part=Part {
            name:name.clone(),variable:legacy.name.clone(),
            parent_variable:parent.clone().unwrap_or_else(||"root".into()),
            offset:legacy.offset,rotation:legacy.rotation,cubes:legacy.cubes.clone(),
            parent:parent.clone(),children:Vec::new(),source_index:index,source_name:legacy.name.clone(),
            render_instance_index:0,render_instance_spec:serde_json::Value::Null,
            origin:[0.0,24.0,0.0],group_uuid:String::new(),
        };
        part.children=names.iter().filter(|(_,parent)|*parent==&name).map(|(name,_)|name.clone()).collect();
        parts.push(part);
    }

    let mut model=ParsedModel::new(class_name,best.texture_width,best.texture_height,parts,best.warnings);
    model.source_format=if class.major_version<=50 {
        "minecraft_1.7_1.8_modelbase_class".into()
    } else if class.major_version<=52 {
        "minecraft_1.9_1.12_modelbase_class".into()
    } else {
        "legacy_modelbase_class".into()
    };
    model.constructor_args=constructor_args.to_vec();
    model.scalar_fields=best.scalar_fields.into_iter().collect();
    model.animation_analysis=serde_json::json!({
        "source_format":model.source_format,
        "mode":"geometry_recovered",
        "animation_port_status":"pending",
        "note":"Model geometry was reconstructed by the native class-file interpreter."
    });
    match crate::animation::legacy::extract_legacy_animation(&class, &model.parts, &model.scalar_fields) {
        Ok(Some(animation)) => {
            model.animation_analysis = animation.analysis;
            model.animation_logic = animation.logic;
            model.animation_source = animation.source;
            model.blockbench_animations = animation.blockbench_animations;
        }
        Ok(None) => {
            model.warnings.push("No supported procedural pose assignments were recovered from the compiled animation methods.".to_owned());
        }
        Err(error) => {
            model.warnings.push(format!("Compiled animation analysis was incomplete: {error}"));
        }
    }
    Ok(model)
}

#[cfg(test)]
mod position_field_tests {
    use super::*;

    #[test]
    fn maps_legacy_modelrenderer_srg_position_fields_to_xyz() {
        assert_eq!(model_renderer_position_axis("field_78800_c"), Some(0));
        assert_eq!(model_renderer_position_axis("field_78797_d"), Some(1));
        assert_eq!(model_renderer_position_axis("field_78798_e"), Some(2));
        assert_eq!(model_renderer_position_axis("rotationPointX"), Some(0));
        assert_eq!(model_renderer_position_axis("rotationPointY"), Some(1));
        assert_eq!(model_renderer_position_axis("rotationPointZ"), Some(2));
    }
    #[test]
    fn recovers_inherited_modelbiped_renderer_geometry_for_lost_infinity_armor() {
        let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/lost-infinity-1.12.2");
        let path = fixture.join(
            "xol/lostinfinity/item/armor/model/ModelArmorBionicVeggitron.class"
        );
        let model = parse_legacy_class_file(&path, &[])
            .expect("Bionic Veggitron must resolve its inherited ModelBiped renderer fields");
        let cubes_for = |name: &str| model.parts.iter()
            .find(|part| part.name == name)
            .map(|part| part.cubes.len())
            .unwrap_or(0);
        for part in ["head", "body", "right_arm", "left_arm", "right_leg", "left_leg"] {
            assert!(cubes_for(part) > 0, "expected inherited {part} geometry; parts: {:?}",
                model.parts.iter().map(|part| (&part.name, part.cubes.len())).collect::<Vec<_>>());
        }
        // The armor class appends ModelBoxes straight onto the inherited renderers
        // (`this.field_78116_c.cubeList.add(new ModelBox(...))`): 16 on the head,
        // 8 on bipedRightArm (field_178723_h), 4 on each other limb. They must land
        // on those parts in addition to ModelBiped's default box.
        let summary = model.parts.iter().map(|part| (&part.name, part.cubes.len())).collect::<Vec<_>>();
        assert!(cubes_for("head") >= 17, "head ModelBoxes were dropped: {summary:?}");
        assert!(cubes_for("right_arm") >= 9, "right arm ModelBoxes were dropped or mirrored: {summary:?}");
        assert!(cubes_for("left_arm") >= 5, "left arm ModelBoxes were dropped: {summary:?}");
        assert!(cubes_for("right_leg") >= 5, "right leg ModelBoxes were dropped: {summary:?}");
        assert!(cubes_for("left_leg") >= 5, "left leg ModelBoxes were dropped: {summary:?}");
        let right_arm = model.parts.iter().find(|part| part.name == "right_arm").unwrap();
        assert!(right_arm.offset[0] < 0.0, "bipedRightArm must keep the right-hand pivot: {:?}", right_arm.offset);
    }

    #[test]
    fn recovers_animation_from_legacy_modelbase_class_fixture() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("ModelTheKing.class");
        fs::write(
            &source,
            include_bytes!("../../tests/fixtures/ModelTheKing.class"),
        ).unwrap();

        let model = parse_legacy_class_file(&source, &[]).unwrap();
        let formula_count = model.animation_analysis["formula_count"].as_u64().unwrap_or(0);
        assert!(formula_count > 0, "legacy model animation formulas were not recovered");
        assert!(!model.blockbench_animations.is_empty(), "legacy model produced no baked clips");
    }

}
