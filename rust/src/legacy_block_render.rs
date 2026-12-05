//! Render layers for compiled legacy blocks, read from the overrides the block classes carry.
//!
//! `isOpaqueCube` (`func_149662_c`) returning false means the block is see-through, `getRenderBlockPass`
//! (`func_149701_w`) returning 1 means the alpha pass (translucent), and `getRenderType` (`func_149645_b`)
//! returning 1 means the crossed-plane plant renderer (cutout).

use crate::{bytecode::decode_instructions, compiled_registry::CompiledRegistryIndex};

fn simple(name: &str) -> &str { name.rsplit(['/', '.']).next().unwrap_or(name) }

/// The constant a no-argument-like override returns when it is a plain `iconst; ireturn`.
fn constant_return(index: &CompiledRegistryIndex, class_name: &str, method: &str) -> Option<i32> {
    let mut current = index.parsed_classes.values().find(|c| c.this_name().is_some_and(|n| simple(n) == simple(class_name)))?.clone();
    for _ in 0..8 {
        if let Some(m) = current.methods.iter().find(|m| m.name == method) {
            let ins = decode_instructions(&m.code.as_ref()?.code).ok()?;
            let v = match ins.first()?.opcode {
                op @ 0x02..=0x08 => op as i32 - 3,
                0x10 => *ins.first()?.operands.first()? as i8 as i32,
                _ => return None,
            };
            return (ins.get(1)?.opcode == 0xac).then_some(v);
        }
        let parent = current.super_name()?.to_owned();
        current = index.parsed_classes.values().find(|c| c.this_name().is_some_and(|n| n == parent))?.clone();
    }
    None
}

/// The render layer the block class asks for, and whether the block stops occluding its neighbours.
/// A block that only reports "not opaque" still draws as a full cube in 1.7.10, so it keeps occluding.
pub fn render_type(index: &CompiledRegistryIndex, class_name: &str) -> Option<(&'static str, bool)> {
    if constant_return(index, class_name, "func_149701_w") == Some(1) { return Some(("minecraft:translucent", true)); }
    if constant_return(index, class_name, "func_149645_b") == Some(1) { return Some(("minecraft:cutout", true)); }
    if constant_return(index, class_name, "func_149662_c") == Some(0) { return Some(("minecraft:cutout", false)); }
    None
}

