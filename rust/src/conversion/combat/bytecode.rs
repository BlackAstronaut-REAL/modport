//! Shared compiled-method constant recovery used by combat conversion scanners.

use crate::bytecode::{decode_instructions, ClassFile, ConstantValue};

pub(crate) fn compiled_method_strings(
    class: &ClassFile,
    method: &crate::bytecode::MemberInfo,
) -> Vec<String> {

    let Some(code) = method.code.as_ref() else { return Vec::new(); };
    let Ok(instructions) = decode_instructions(&code.code) else { return Vec::new(); };
    let mut values = Vec::new();
    for instruction in instructions {
        let index = match instruction.opcode {
            0x12 => instruction.operands.first().copied().map(u16::from),
            0x13 if instruction.operands.len() >= 2 => {
                Some(u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]))
            }
            _ => None,
        };
        let Some(index) = index else { continue; };
        if let Some(ConstantValue::String(value)) = class.constant(index) {
            if !values.contains(&value) { values.push(value); }
        }
    }
    values
}
