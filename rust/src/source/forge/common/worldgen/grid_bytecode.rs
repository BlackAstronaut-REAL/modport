//! Bytecode recovery of CSV-grid chunk generators.
//!
//! `legacy_grid_worldgen` understands generators whose Java source is available.
//! Most legacy mods ship only compiled classes, so this module interprets the
//! generator's own methods instead: the CSV name given to `GridParse`, the
//! `getNodeAtLocation` offsets, the base height, the per-area piece resolver
//! (`typeToStructureName` and the string switches it dispatches to), the
//! random-piece helpers and the `extraStructureDetail` table. No mod ids, CSV
//! names, offsets or piece names are baked in.

use std::collections::BTreeMap;
use std::path::PathBuf;

use crate::bytecode::classfile::{ClassFile, ConstantValue, MemberInfo};
use crate::bytecode::instructions::{decode_instructions, Instruction};
use crate::discovery::compiled_registry::CompiledRegistryIndex;
use crate::source::forge::common::worldgen::grid_source::{LegacyGridCell, LegacyGridPlacement, LegacyGridPlan};

const MAX_VALUES: usize = 512;
const MAX_STATES: usize = 64;
const MAX_STEPS: usize = 6000;
const STRING_DESC: &str = "(Ljava/lang/String;)Ljava/lang/String;";

#[derive(Clone, Debug)]
enum Value {
    Str(Vec<String>),
    Int(Vec<i32>),
    Builder(Vec<String>),
    This,
    Other,
}

#[derive(Clone)]
struct State {
    pc: usize,
    stack: Vec<Value>,
    locals: Vec<Value>,
}

fn operand_u16(i: &Instruction) -> Option<u16> {
    Some(u16::from_be_bytes([*i.operands.first()?, *i.operands.get(1)?]))
}

fn int_constant(class: &ClassFile, i: &Instruction) -> Option<i32> {
    match i.opcode {
        0x02..=0x08 => Some(i.opcode as i32 - 3),
        0x10 => i.operands.first().map(|b| *b as i8 as i32),
        0x11 => operand_u16(i).map(|v| v as i16 as i32),
        0x12 | 0x13 => {
            let index = if i.opcode == 0x12 { *i.operands.first()? as u16 } else { operand_u16(i)? };
            match class.constant(index)? { ConstantValue::Integer(v) => Some(v), _ => None }
        }
        _ => None,
    }
}

fn string_constant(class: &ClassFile, i: &Instruction) -> Option<String> {
    if !matches!(i.opcode, 0x12 | 0x13) { return None; }
    let index = if i.opcode == 0x12 { *i.operands.first()? as u16 } else { operand_u16(i)? };
    match class.constant(index)? { ConstantValue::String(v) => Some(v), _ => None }
}

fn argument_count(descriptor: &str) -> usize {
    let bytes = descriptor.as_bytes();
    let mut count = 0;
    let mut i = 1;
    while i < bytes.len() && bytes[i] != b')' {
        while bytes[i] == b'[' { i += 1; }
        if bytes[i] == b'L' { while bytes[i] != b';' { i += 1; } }
        i += 1;
        count += 1;
    }
    count
}

fn returns_value(descriptor: &str) -> bool { !descriptor.ends_with(")V") }

fn jump_target(i: &Instruction) -> Option<usize> {
    let delta = operand_u16(i)? as i16 as i64;
    Some((i.offset as i64 + delta) as usize)
}

fn cross(prefix: &[String], suffix: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for a in prefix {
        for b in suffix {
            if out.len() >= MAX_VALUES { return out; }
            out.push(format!("{a}{b}"));
        }
    }
    out
}

struct Interpreter<'a> {
    class: &'a ClassFile,
}

impl<'a> Interpreter<'a> {
    fn method(&self, name: &str, descriptor: &str) -> Option<&'a MemberInfo> {
        self.class.methods.iter().find(|m| m.name == name && m.descriptor == descriptor && m.code.is_some())
    }

    /// Interprets a method from `start` and returns one string set per distinct
    /// `areturn` path.
    fn run(&self, method: &MemberInfo, start: usize, locals: Vec<Value>, depth: usize) -> Vec<Vec<String>> {
        let Some(code) = method.code.as_ref() else { return Vec::new() };
        let Ok(instructions) = decode_instructions(&code.code) else { return Vec::new() };
        let by_offset: BTreeMap<usize, usize> = instructions.iter().enumerate().map(|(n, i)| (i.offset, n)).collect();
        let Some(&first) = by_offset.get(&start) else { return Vec::new() };
        let mut locals = locals;
        if locals.len() < code.max_locals as usize { locals.resize(code.max_locals as usize + 1, Value::Other); }
        let mut work = vec![State { pc: first, stack: Vec::new(), locals }];
        let mut results: Vec<Vec<String>> = Vec::new();
        let mut steps = 0usize;
        let mut finished = 0usize;
        while let Some(mut state) = work.pop() {
            if finished >= MAX_STATES { break; }
            loop {
                steps += 1;
                if steps > MAX_STEPS || state.pc >= instructions.len() { break; }
                let i = &instructions[state.pc];
                state.pc += 1;
                match i.opcode {
                    0x00 => {}
                    0x01 => state.stack.push(Value::Other),
                    0x02..=0x08 | 0x10 | 0x11 => {
                        let Some(v) = int_constant(self.class, i) else { break };
                        state.stack.push(Value::Int(vec![v]));
                    }
                    0x09..=0x0f | 0x14 => state.stack.push(Value::Other),
                    0x12 | 0x13 => {
                        if let Some(s) = string_constant(self.class, i) { state.stack.push(Value::Str(vec![s])); }
                        else if let Some(v) = int_constant(self.class, i) { state.stack.push(Value::Int(vec![v])); }
                        else { state.stack.push(Value::Other); }
                    }
                    0x15..=0x19 => {
                        let slot = *i.operands.first().unwrap_or(&0) as usize;
                        state.stack.push(state.locals.get(slot).cloned().unwrap_or(Value::Other));
                    }
                    0x1a..=0x2d => {
                        let slot = (i.opcode as usize - 0x1a) % 4;
                        state.stack.push(state.locals.get(slot).cloned().unwrap_or(Value::Other));
                    }
                    0x2e..=0x35 => { state.stack.pop(); state.stack.pop(); state.stack.push(Value::Other); }
                    0x36..=0x3a => {
                        let slot = *i.operands.first().unwrap_or(&0) as usize;
                        let v = state.stack.pop().unwrap_or(Value::Other);
                        if slot >= state.locals.len() { state.locals.resize(slot + 1, Value::Other); }
                        state.locals[slot] = v;
                    }
                    0x3b..=0x4e => {
                        let slot = (i.opcode as usize - 0x3b) % 4;
                        let v = state.stack.pop().unwrap_or(Value::Other);
                        if slot >= state.locals.len() { state.locals.resize(slot + 1, Value::Other); }
                        state.locals[slot] = v;
                    }
                    0x4f..=0x56 => { state.stack.pop(); state.stack.pop(); state.stack.pop(); }
                    0x57 => { state.stack.pop(); }
                    0x58 => { state.stack.pop(); state.stack.pop(); }
                    0x59 => { let v = state.stack.last().cloned().unwrap_or(Value::Other); state.stack.push(v); }
                    0x60..=0x73 | 0x78..=0x83 | 0x94..=0x98 => {
                        // Binary arithmetic/comparison: values are not tracked.
                        state.stack.pop(); state.stack.pop(); state.stack.push(Value::Other);
                    }
                    0x74..=0x77 | 0x85..=0x93 => { state.stack.pop(); state.stack.push(Value::Other); }
                    0x84 => {
                        let slot = *i.operands.first().unwrap_or(&0) as usize;
                        let delta = *i.operands.get(1).unwrap_or(&0) as i8 as i32;
                        if let Some(Value::Int(values)) = state.locals.get_mut(slot) {
                            for v in values.iter_mut() { *v += delta; }
                        }
                    }
                    0x99..=0x9e | 0xc6 | 0xc7 => {
                        state.stack.pop();
                        if let Some(target) = jump_target(i).and_then(|t| by_offset.get(&t).copied()) {
                            let mut branch = state.clone();
                            branch.pc = target;
                            work.push(branch);
                        }
                    }
                    0x9f..=0xa6 => {
                        state.stack.pop(); state.stack.pop();
                        if let Some(target) = jump_target(i).and_then(|t| by_offset.get(&t).copied()) {
                            let mut branch = state.clone();
                            branch.pc = target;
                            work.push(branch);
                        }
                    }
                    0xa7 => {
                        match jump_target(i).and_then(|t| by_offset.get(&t).copied()) {
                            Some(target) => state.pc = target,
                            None => break,
                        }
                    }
                    0xb0 => {
                        if let Some(Value::Str(values)) = state.stack.pop() {
                            if !values.is_empty() && !results.contains(&values) { results.push(values); }
                        }
                        finished += 1;
                        break;
                    }
                    0xac..=0xb1 | 0xbf => break,
                    0xb2 => state.stack.push(Value::Other),
                    0xb3 => { state.stack.pop(); }
                    0xb4 => { state.stack.pop(); state.stack.push(Value::Other); }
                    0xb5 => { state.stack.pop(); state.stack.pop(); }
                    0xb6..=0xb8 => {
                        let Some((owner, name, descriptor)) = operand_u16(i).and_then(|n| self.class.member_reference(n)) else { break };
                        let mut args = Vec::new();
                        for _ in 0..argument_count(&descriptor) { args.push(state.stack.pop().unwrap_or(Value::Other)); }
                        args.reverse();
                        let receiver = if i.opcode == 0xb8 { None } else { state.stack.pop() };
                        let result = self.call(&owner, &name, &descriptor, receiver, args, depth);
                        if returns_value(&descriptor) { state.stack.push(result); }
                    }
                    0xba => break,
                    0xbb => {
                        let name = operand_u16(i).and_then(|n| self.class.class_name(n)).unwrap_or("");
                        state.stack.push(if name.ends_with("StringBuilder") { Value::Builder(vec![String::new()]) } else { Value::Other });
                    }
                    0xc0 | 0xc1 => { if i.opcode == 0xc1 { state.stack.pop(); state.stack.push(Value::Other); } }
                    _ => break,
                }
            }
        }
        results
    }

    fn call(&self, owner: &str, name: &str, descriptor: &str, receiver: Option<Value>, args: Vec<Value>, depth: usize) -> Value {
        if owner.ends_with("StringBuilder") {
            return match (name, receiver, args.first()) {
                ("<init>", _, _) => Value::Other,
                ("append", Some(Value::Builder(prefix)), Some(Value::Str(values))) => Value::Builder(cross(&prefix, values)),
                ("append", Some(Value::Builder(prefix)), Some(Value::Int(values))) =>
                    Value::Builder(cross(&prefix, &values.iter().map(|v| v.to_string()).collect::<Vec<_>>())),
                ("toString", Some(Value::Builder(values)), _) => Value::Str(values),
                _ => Value::Other,
            };
        }
        if owner.ends_with("java/util/Random") && name == "nextInt" && descriptor == "(I)I" {
            return match args.first() {
                Some(Value::Int(values)) => {
                    let bound = values.iter().copied().max().unwrap_or(0).clamp(0, MAX_VALUES as i32);
                    Value::Int((0..bound).collect())
                }
                _ => Value::Other,
            };
        }
        if owner == self.class.this_name().unwrap_or("") && depth < 6 && returns_value(descriptor) && descriptor.ends_with(")Ljava/lang/String;") {
            if let Some(method) = self.method(name, descriptor) {
                let mut locals = vec![Value::This];
                locals.extend(args);
                let mut merged: Vec<String> = Vec::new();
                for set in self.run(method, 0, locals, depth + 1) {
                    for value in set { if merged.len() < MAX_VALUES && !merged.contains(&value) { merged.push(value); } }
                }
                if !merged.is_empty() { return Value::Str(merged); }
            }
        }
        Value::Other
    }
}

/// `key -> index` from the `hashCode` string-switch prologue of a method.
fn string_switch_indices(class: &ClassFile, instructions: &[Instruction]) -> BTreeMap<String, i32> {
    let mut out = BTreeMap::new();
    let mut seen_lookup = false;
    let mut key: Option<String> = None;
    let mut pending: Option<i32> = None;
    for i in instructions {
        if i.opcode == 0xab { seen_lookup = true; continue; }
        if i.opcode == 0xaa && seen_lookup { break; }
        if !seen_lookup { continue; }
        if let Some(s) = string_constant(class, i) { key = Some(s); pending = None; continue; }
        if key.is_some() && pending.is_none() {
            if let Some(v) = int_constant(class, i) { pending = Some(v); continue; }
        }
        if matches!(i.opcode, 0x36 | 0x3b..=0x3e) {
            if let (Some(k), Some(p)) = (key.take(), pending.take()) { out.insert(k, p); }
        }
    }
    out
}

fn table_targets(code: &[u8], instructions: &[Instruction]) -> BTreeMap<i32, usize> {
    let mut out = BTreeMap::new();
    let be = |at: usize| -> Option<i32> {
        Some(i32::from_be_bytes([*code.get(at)?, *code.get(at + 1)?, *code.get(at + 2)?, *code.get(at + 3)?]))
    };
    let mut after_lookup = false;
    for i in instructions {
        if i.opcode == 0xab { after_lookup = true; continue; }
        if i.opcode != 0xaa { continue; }
        // Use the tableswitch that follows a string switch when one exists.
        if !after_lookup && instructions.iter().any(|x| x.opcode == 0xab) { continue; }
        let mut at = i.offset + 1;
        at += (4 - at % 4) % 4 + 4;
        let (Some(low), Some(high)) = (be(at), be(at + 4)) else { return out };
        at += 8;
        for key in low..=high {
            let Some(delta) = be(at) else { break };
            out.insert(key, (i.offset as i64 + delta as i64) as usize);
            at += 4;
        }
        break;
    }
    out
}

/// Evaluates every case of a string-switch resolver method.
fn resolver_cases(class: &ClassFile, name: &str) -> BTreeMap<String, Vec<Vec<String>>> {
    let interpreter = Interpreter { class };
    let Some(method) = interpreter.method(name, STRING_DESC) else { return BTreeMap::new() };
    let Some(code) = method.code.as_ref() else { return BTreeMap::new() };
    let Ok(instructions) = decode_instructions(&code.code) else { return BTreeMap::new() };
    let keys = string_switch_indices(class, &instructions);
    let targets = table_targets(&code.code, &instructions);
    let mut out = BTreeMap::new();
    for (key, index) in keys {
        let Some(&offset) = targets.get(&index) else { continue };
        let result = interpreter.run(method, offset, vec![Value::This, Value::Other], 0);
        if !result.is_empty() { out.insert(key, result); }
    }
    out
}

fn area_methods(class: &ClassFile, name: &str) -> BTreeMap<i32, String> {
    let mut out = BTreeMap::new();
    let Some(method) = class.methods.iter().find(|m| m.name == name && m.descriptor == STRING_DESC) else { return out };
    let Some(code) = method.code.as_ref() else { return out };
    let Ok(instructions) = decode_instructions(&code.code) else { return out };
    let targets = table_targets(&code.code, &instructions);
    for (area, offset) in targets {
        let Some(start) = instructions.iter().position(|i| i.offset == offset) else { continue };
        for i in &instructions[start..] {
            if matches!(i.opcode, 0xb6 | 0xb7) {
                if let Some((owner, callee, descriptor)) = operand_u16(i).and_then(|n| class.member_reference(n)) {
                    if descriptor == STRING_DESC && owner == class.this_name().unwrap_or("") && callee != name {
                        out.insert(area, callee);
                        break;
                    }
                }
            }
            if matches!(i.opcode, 0xb0) { break; }
        }
    }
    out
}

struct GridHeader {
    grid_file: String,
    row_offset: i32,
    column_offset: i32,
    base_y: i32,
    chunk_center_offset: i32,
    resolver: String,
    extras: Option<String>,
}

fn grid_header(class: &ClassFile) -> Option<GridHeader> {
    let mut grid_file = None;
    for method in class.methods.iter().filter(|m| m.name == "<init>") {
        let Some(code) = method.code.as_ref() else { continue };
        let Ok(instructions) = decode_instructions(&code.code) else { continue };
        let mut last_string = None;
        for i in &instructions {
            if let Some(s) = string_constant(class, i) { last_string = Some(s); }
            if i.opcode == 0xb7 {
                if let Some((owner, name, _)) = operand_u16(i).and_then(|n| class.member_reference(n)) {
                    let simple = owner.rsplit('/').next().unwrap_or("");
                    if name == "<init>" && matches!(simple, "GridParse" | "GridParser" | "GridReader") && last_string.is_some() {
                        grid_file = last_string.clone();
                    }
                }
            }
        }
    }
    let grid_file = grid_file?;

    for method in &class.methods {
        let Some(code) = method.code.as_ref() else { continue };
        let Ok(instructions) = decode_instructions(&code.code) else { continue };
        let Some(call) = instructions.iter().position(|i| {
            i.opcode == 0xb6 && operand_u16(i).and_then(|n| class.member_reference(n))
                .is_some_and(|(_, name, descriptor)| name == "getNodeAtLocation" && descriptor.starts_with("(IIII)"))
        }) else { continue };
        if call < 2 { continue; }
        let row_offset = int_constant(class, &instructions[call - 2])?;
        let column_offset = int_constant(class, &instructions[call - 1])?;

        let height = instructions.iter().position(|i| {
            i.opcode == 0xb6 && operand_u16(i).and_then(|n| class.member_reference(n))
                .is_some_and(|(_, name, _)| name == "getHeightDiff" || name == "getHeightOffset")
        });
        let base_y = height.and_then(|at| {
            (at.saturating_sub(4)..at).rev().find_map(|n| int_constant(class, &instructions[n]))
        }).unwrap_or(0);

        let chunk_center_offset = instructions.windows(4).find_map(|w| {
            (int_constant(class, &w[0]) == Some(16) && w[1].opcode == 0x68 && w[3].opcode == 0x60)
                .then(|| int_constant(class, &w[2])).flatten()
        }).unwrap_or(8);

        let mut called: Vec<String> = Vec::new();
        for i in &instructions {
            if matches!(i.opcode, 0xb6 | 0xb7) {
                if let Some((owner, name, descriptor)) = operand_u16(i).and_then(|n| class.member_reference(n)) {
                    if descriptor == STRING_DESC && owner == class.this_name().unwrap_or("") && !called.contains(&name) {
                        called.push(name);
                    }
                }
            }
        }
        let resolver = called.first()?.clone();
        return Some(GridHeader {
            grid_file, row_offset, column_offset, base_y, chunk_center_offset,
            resolver, extras: called.get(1).cloned(),
        });
    }
    None
}

/// An "empty" generator fills no terrain: its chunk primer is returned untouched.
pub(crate) fn generates_no_terrain(class: &ClassFile) -> bool {
    let Some(method) = class.methods.iter().find(|m| m.name == "func_185932_a" || m.name == "generateChunk") else { return true };
    let Some(code) = method.code.as_ref() else { return true };
    let Ok(instructions) = decode_instructions(&code.code) else { return false };
    !instructions.iter().any(|i| {
        i.opcode >= 0xb6 && i.opcode <= 0xb9 && operand_u16(i).and_then(|n| class.member_reference(n))
            .is_some_and(|(_, name, _)| matches!(name.as_str(), "setBlockState" | "func_177855_a" | "func_180501_a"))
    })
}

fn split_marker(value: &str) -> (&str, Option<&str>) {
    match value.split_once(',') {
        Some((template, marker)) => (template, Some(marker)),
        None => (value, None),
    }
}

pub fn plan_from_bytecode(
    index: &CompiledRegistryIndex,
    generator_class: &str,
    roots: &[PathBuf],
    source_modid: &str,
    target_modid: &str,
) -> Option<LegacyGridPlan> {
    let class = index.parsed_classes.values().find(|c| {
        c.this_name().is_some_and(|n| n.rsplit('/').next() == Some(generator_class))
    })?;
    if !generates_no_terrain(class) { return None; }
    let header = grid_header(class)?;

    let extra_cases = header.extras.as_deref().map(|name| resolver_cases(class, name)).unwrap_or_default();
    let mut extras: BTreeMap<String, Vec<LegacyGridPlacement>> = BTreeMap::new();
    for (marker, paths) in &extra_cases {
        for set in paths {
            let mut grouped: BTreeMap<(i32, i32, i32, i32), Vec<String>> = BTreeMap::new();
            for value in set {
                let mut parts = value.rsplitn(5, ',').collect::<Vec<_>>();
                if parts.len() != 5 { continue; }
                parts.reverse();
                let numbers = parts[1..].iter().map(|p| p.trim().parse::<i32>().ok()).collect::<Option<Vec<_>>>();
                let Some(n) = numbers else { continue };
                grouped.entry((n[0], n[1].max(0), n[2].max(0), n[3])).or_default().push(parts[0].to_owned());
            }
            for ((y, x, z, rotation), templates) in grouped {
                extras.entry(marker.clone()).or_default().push(LegacyGridPlacement {
                    templates, y_offset: y, x_offset_max: x, z_offset_max: z, rotation,
                });
            }
        }
    }

    let mut pieces = BTreeMap::new();
    for (area, method_name) in area_methods(class, &header.resolver) {
        for (code, paths) in resolver_cases(class, &method_name) {
            let mut alternatives: Vec<Vec<LegacyGridPlacement>> = Vec::new();
            for set in paths {
                let mut by_marker: BTreeMap<Option<String>, Vec<String>> = BTreeMap::new();
                for value in &set {
                    let (template, marker) = split_marker(value);
                    if template.is_empty() { continue; }
                    by_marker.entry(marker.map(str::to_owned)).or_default().push(template.to_owned());
                }
                for (marker, templates) in by_marker {
                    let mut placements = vec![LegacyGridPlacement {
                        templates, y_offset: 0, x_offset_max: 0, z_offset_max: 0, rotation: -99,
                    }];
                    if let Some(details) = marker.as_ref().and_then(|m| extras.get(m)) {
                        placements.extend(details.iter().cloned());
                    }
                    if !alternatives.contains(&placements) { alternatives.push(placements); }
                }
            }
            if !alternatives.is_empty() {
                pieces.insert(format!("{area}{code}"), LegacyGridCell { alternatives });
            }
        }
    }
    if pieces.is_empty() { return None; }

    let grid_relative = crate::source::forge::common::worldgen::grid_source::find_csv_relative_path(roots, source_modid, &header.grid_file)
        .unwrap_or_else(|| format!("predefined/{}", header.grid_file));
    Some(LegacyGridPlan {
        generator_class: generator_class.to_owned(),
        grid_resource: format!("data/{target_modid}/legacy_grid/{grid_relative}"),
        row_offset: header.row_offset,
        column_offset: header.column_offset,
        base_y: header.base_y,
        chunk_center_offset: header.chunk_center_offset,
        pieces,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_descriptor_arguments_including_arrays_and_objects() {
        assert_eq!(argument_count("()V"), 0);
        assert_eq!(argument_count("(Ljava/lang/String;Ljava/lang/String;I)Ljava/lang/String;"), 3);
        assert_eq!(argument_count("([ILjava/util/List;J)V"), 3);
    }

    #[test]
    fn splits_piece_marker_only_at_first_comma() {
        assert_eq!(split_marker("fungal/tunnel3,lumabove"), ("fungal/tunnel3", Some("lumabove")));
        assert_eq!(split_marker("fungal/blockage"), ("fungal/blockage", None));
    }

    #[test]
    fn cross_product_is_capped() {
        let a = (0..400).map(|n| n.to_string()).collect::<Vec<_>>();
        assert_eq!(cross(&a, &a).len(), MAX_VALUES);
    }
}
