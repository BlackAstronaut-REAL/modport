//! Render layers for compiled legacy blocks, read from the overrides the block classes carry.
//!
//! `isOpaqueCube` (`func_149662_c`) returning false means the block is see-through, `getRenderBlockPass`
//! (`func_149701_w`) returning 1 means the alpha pass (translucent), and `getRenderType` (`func_149645_b`)
//! returning 1 means the crossed-plane plant renderer (cutout).

use crate::{bytecode::decode_instructions, discovery::compiled_registry::CompiledRegistryIndex};

fn render_layer(name: &str) -> Option<(&'static str, bool)> {
    match name {
        "SOLID" => Some(("minecraft:solid", false)),
        "CUTOUT_MIPPED" => Some(("minecraft:cutout_mipped", true)),
        "CUTOUT" => Some(("minecraft:cutout", true)),
        "TRANSLUCENT" => Some(("minecraft:translucent", true)),
        _ => None,
    }
}

/// Recover the 1.12 BlockRenderLayer chosen by a source block. Keeping the
/// layer separate from opacity is important: CUTOUT_MIPPED and TRANSLUCENT
/// have different mipmap/blending behavior even when both are non-opaque.
pub fn source_render_type(source: &str) -> Option<(&'static str, bool)> {
    use crate::source::java::extract_balanced;

    for method in ["getBlockLayer", "getRenderLayer"] {
        let pattern = crate::parsing::regex_cache::cached_regex(&format!(
            r"(?s)\b{}\s*\([^)]*\)\s*\{{",
            regex::escape(method)
        )).ok()?;
        for matched in pattern.find_iter(source) {
            let open = matched.end().checked_sub(1)?;
            let Ok((body, _)) = extract_balanced(source, open, '{', '}') else { continue };
            let returned = crate::parsing::regex_cache::cached_regex(
                r"(?i)\b(?:BlockRenderLayer|[A-Za-z0-9_$.]*BlockRenderLayer)\s*\.\s*([A-Z_]+)\b"
            ).ok()?;
            let mut layers = returned.captures_iter(&body)
                .filter_map(|capture| capture.get(1).map(|value| value.as_str().to_owned()))
                .collect::<std::collections::BTreeSet<_>>();
            if layers.len() == 1 {
                if let Some(layer) = layers.pop_first() {
                    if let Some(result) = render_layer(&layer) { return Some(result); }
                }
            }
        }
    }
    None
}

/// Recover the enum constant returned by a compiled BlockRenderLayer override.
fn compiled_render_layer(index: &CompiledRegistryIndex, class_name: &str) -> Option<(&'static str, bool)> {
    let mut current = index.parsed_classes.values()
        .find(|class| class.this_name().is_some_and(|name| simple(name) == simple(class_name)))?
        .clone();
    for _ in 0..8 {
        if let Some(method) = current.methods.iter().find(|method| {
            matches!(method.name.as_str(), "getBlockLayer" | "getRenderLayer")
                && method.descriptor.contains("BlockRenderLayer")
        }) {
            let instructions = decode_instructions(&method.code.as_ref()?.code).ok()?;
            let mut layers = std::collections::BTreeSet::new();
            for instruction in instructions.iter().filter(|instruction| instruction.opcode == 0xb2) {
                let reference = u16::from_be_bytes([
                    *instruction.operands.first()?, *instruction.operands.get(1)?
                ]);
                if let Some((owner, field, _)) = current.member_reference(reference) {
                    if simple(&owner) == "BlockRenderLayer" {
                        layers.insert(field.to_owned());
                    }
                }
            }
            if layers.len() == 1 {
                if let Some(layer) = layers.into_iter().next() {
                    return render_layer(&layer);
                }
            }
            return None;
        }
        let parent = current.super_name()?.to_owned();
        current = index.parsed_classes.values()
            .find(|class| class.this_name().is_some_and(|name| name == parent))?
            .clone();
    }
    None
}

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
    if let Some(layer) = compiled_render_layer(index, class_name) { return Some(layer); }
    if constant_return(index, class_name, "func_149701_w") == Some(1) { return Some(("minecraft:translucent", true)); }
    if constant_return(index, class_name, "func_149645_b") == Some(1) { return Some(("minecraft:cutout", true)); }
    if constant_return(index, class_name, "func_149662_c") == Some(0) { return Some(("minecraft:cutout", false)); }
    None
}

const FACE_METHODS: [&str; 3] = ["shouldSideBeRendered", "func_176225_a", "func_149646_a"];
/// Vanilla bases whose faces next to the same block are never drawn (glass, ice and friends).
const CULLING_BASES: [&str; 5] = ["BlockGlass", "BlockStainedGlass", "BlockBreakable", "BlockIce", "BlockPackedIce"];

/// Whether a decompiled block hides the faces it shares with a neighbour of its own kind: it extends a glass-like
/// vanilla base, or its `shouldSideBeRendered` compares the neighbouring block with `this`.
pub fn source_culls_same_neighbor(source: &str) -> bool {
    use crate::source::java::extract_balanced;
    for method in FACE_METHODS {
        let Ok(pattern) = crate::parsing::regex_cache::cached_regex(&format!(r"(?s)\b{}\s*\([^)]*\)\s*\{{", regex::escape(method))) else { continue };
        for matched in pattern.find_iter(source) {
            let Some(open) = matched.end().checked_sub(1) else { continue };
            let Ok((body, _)) = extract_balanced(source, open, '{', '}') else { continue };
            return crate::parsing::regex_cache::cached_regex(r"(==|!=)\s*this\b|\bthis\s*(==|!=)").map(|re| re.is_match(&body)).unwrap_or(false);
        }
    }
    crate::parsing::regex_cache::cached_regex(r"\bextends\s+(?:[A-Za-z0-9_$.]*\.)?(BlockGlass|BlockStainedGlass|BlockBreakable|BlockIce|BlockPackedIce)\b")
        .map(|re| re.is_match(source)).unwrap_or(false)
}

/// The compiled form of [`source_culls_same_neighbor`], following the superclass chain through the mod's own classes.
pub fn compiled_culls_same_neighbor(index: &CompiledRegistryIndex, class_name: &str) -> bool {
    let Some(mut current) = index.parsed_classes.values().find(|c| c.this_name().is_some_and(|n| simple(n) == simple(class_name))).cloned() else { return false };
    for _ in 0..8 {
        if let Some(method) = current.methods.iter().find(|m| FACE_METHODS.contains(&m.name.as_str())) {
            let Some(code) = method.code.as_ref().and_then(|c| decode_instructions(&c.code).ok()) else { return false };
            let compares = code.iter().any(|i| i.opcode == 0xa5 || i.opcode == 0xa6);
            let loads_this = code.iter().any(|i| i.opcode == 0x2a);
            return compares && loads_this;
        }
        let Some(parent) = current.super_name().map(str::to_owned) else { return false };
        if CULLING_BASES.contains(&simple(&parent)) { return true; }
        match index.parsed_classes.values().find(|c| c.this_name().is_some_and(|n| n == parent)) {
            Some(next) => current = next.clone(),
            None => return false,
        }
    }
    false
}



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn culling_detection_reads_glass_bases_and_self_comparisons() {
        assert!(source_culls_same_neighbor("public class A extends BlockGlass { }"));
        assert!(source_culls_same_neighbor("class A extends Block { public boolean shouldSideBeRendered(IBlockState s, IBlockAccess w, BlockPos p, EnumFacing f) { return w.getBlockState(p.offset(f)).getBlock() != this; } }"));
        assert!(!source_culls_same_neighbor("class A extends Block { public boolean shouldSideBeRendered(IBlockState s, IBlockAccess w, BlockPos p, EnumFacing f) { return true; } }"));
        assert!(!source_culls_same_neighbor("class A extends Block { }"));
    }

    #[test]
    fn source_render_layers_preserve_mipmap_and_blending_modes() {
        assert_eq!(
            source_render_type("public BlockRenderLayer getBlockLayer() { return BlockRenderLayer.CUTOUT_MIPPED; }"),
            Some(("minecraft:cutout_mipped", true))
        );
        assert_eq!(
            source_render_type("public BlockRenderLayer getBlockLayer(IBlockState state) { return BlockRenderLayer.TRANSLUCENT; }"),
            Some(("minecraft:translucent", true))
        );
        assert_eq!(
            source_render_type("public BlockRenderLayer getBlockLayer() { return BlockRenderLayer.SOLID; }"),
            Some(("minecraft:solid", false))
        );
        assert_eq!(source_render_type("public void randomTick() {}"), None);
    }
}
