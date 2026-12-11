//! Behavior-based recovery for legacy current/max-health HUDs.
use regex::Regex;
use serde::Serialize;
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use walkdir::WalkDir;

use crate::bytecode::{decode_instructions, ClassFile, ConstantPoolEntry, ConstantValue, Instruction};

#[derive(Debug, Clone, Serialize)]
pub struct NativeHealthOverlayPlan {
    pub source_class: String,
    pub source_path: String,
    pub texture_path: Option<String>,
    pub digit_start_u: Option<u32>,
    pub digit_step: u32,
    pub decimal_u: Option<u32>,
    pub separator_u: Option<u32>,
    pub compact_suffix_u: Option<u32>,
    pub cell_width: u32,
    pub cell_height: u32,
    pub texture_width: u32,
    pub texture_height: u32,
    pub animation_frames: u32,
    pub animation_interval_frames: u32,
    pub compact_threshold: u32,
    pub x_offset: i32,
    pub y_offset: i32,
}

fn capture_u(source: &str, pattern: &str) -> Option<u32> {
    Regex::new(pattern).ok()?.captures(source)?.get(1)?.as_str().parse().ok()
}

fn find_texture(source: &str) -> Option<String> {
    let regex = Regex::new(r#"(?i)["']([^"']*textures/gui/[^"']+\.png)["']"#).ok()?;
    let raw = regex.captures(source)?.get(1)?.as_str().replace('\\', "/");
    let start = raw.to_ascii_lowercase().find("textures/gui/")?;
    Some(raw[start..].to_owned())
}

fn sprite_mapping(source: &str) -> (Option<u32>, u32, Option<u32>, Option<u32>, Option<u32>) {
    let digit = Regex::new(r"(?is)(\d+)\s*\+\s*Character\s*\.\s*getNumericValue\s*\([^)]*\)\s*\*\s*(\d+)")
        .ok().and_then(|regex| regex.captures(source));
    let start = digit.as_ref().and_then(|m| m.get(1)?.as_str().parse().ok());
    let step = digit.as_ref().and_then(|m| m.get(2)?.as_str().parse().ok()).unwrap_or(9);
    let special = |ch: char| {
        let pattern = format!(r#"(?is)case\s*['"]{}['"]\s*:\s*return\s*(\d+)"#, regex::escape(&ch.to_string()));
        capture_u(source, &pattern)
    };
    (start, step, special('.'), special('/'), special('k'))
}

fn texture_dimensions(roots: &[PathBuf], wanted: &str) -> Option<(u32, u32)> {
    for root in roots {
        for entry in WalkDir::new(root).follow_links(false).into_iter().filter_map(Result::ok) {
            if !entry.file_type().is_file() { continue; }
            let relative = entry.path().strip_prefix(root).ok()?.to_string_lossy().replace('\\', "/");
            if !relative.to_ascii_lowercase().ends_with(&wanted.to_ascii_lowercase()) { continue; }
            let bytes = fs::read(entry.path()).ok()?;
            if bytes.len() >= 24 && &bytes[..8] == b"\x89PNG\r\n\x1a\n" {
                let width = u32::from_be_bytes(bytes[16..20].try_into().ok()?);
                let height = u32::from_be_bytes(bytes[20..24].try_into().ok()?);
                if width > 0 && height > 0 { return Some((width, height)); }
            }
        }
    }
    None
}


fn referenced_offset_field(source: &str, width: bool) -> Option<String> {
    let coordinate = if width {
        r"(?is)\bint\s+[A-Za-z_$][A-Za-z0-9_$]*\s*=\s*[^;]*(?:getGuiScaledWidth|getScaledWidth|func_78326_a)[^;]*;"
    } else {
        r"(?is)\bint\s+[A-Za-z_$][A-Za-z0-9_$]*\s*=\s*[^;]*(?:getGuiScaledHeight|getScaledHeight|func_78328_b)[^;]*;"
    };
    let assignment = Regex::new(coordinate).ok()?.captures(source)?.get(0)?.as_str().to_owned();
    let fields = Regex::new(r"\b[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)").ok()?;
    fields.captures_iter(&assignment).filter_map(|capture| capture.get(1))
        .last().map(|value| value.as_str().to_owned())
}

fn configured_integer_default(roots: &[PathBuf], field: &str) -> i32 {
    let pattern = format!(
        r"(?is)\b{}\s*=\s*[^;]*?\bget\s*\([^,]+,[^,]+,\s*(-?\d+)\s*\)",
        regex::escape(field)
    );
    let configured = Regex::new(&pattern).ok();
    let direct = Regex::new(&format!(r"(?is)\b{}\s*=\s*(-?\d+)\s*;", regex::escape(field))).ok();
    for root in roots {
        for entry in WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if !entry.file_type().is_file()
                || !entry.path().extension().is_some_and(|extension| extension.to_string_lossy().eq_ignore_ascii_case("java"))
            { continue; }
            let Ok(source) = fs::read_to_string(entry.path()) else { continue; };
            if let Some(value) = configured.as_ref().and_then(|regex| regex.captures(&source))
                .and_then(|capture| capture.get(1)).and_then(|value| value.as_str().parse().ok())
            { return value; }
            if let Some(value) = direct.as_ref().and_then(|regex| regex.captures(&source))
                .and_then(|capture| capture.get(1)).and_then(|value| value.as_str().parse().ok())
            { return value; }
        }
    }
    0
}

/// Find a HUD that reads both living-health values and renders them as a ratio.
pub fn discover_health_overlay(roots: &[PathBuf]) -> Option<NativeHealthOverlayPlan> {
    let current = Regex::new(r"(?i)(?:func_110143_aJ|getHealth)\s*\(").ok()?;
    let maximum = Regex::new(r"(?i)(?:func_110138_aP|getMaxHealth)\s*\(").ok()?;
    let event = Regex::new(r"(?i)(?:RenderGameOverlayEvent|RegisterGuiLayersEvent|RenderGuiLayerEvent)").ok()?;
    let renderer = Regex::new(r"(?i)(?:func_73729_b|drawTexturedModalRect|\.blit\s*\(|drawString\s*\()").ok()?;
    let ratio = Regex::new(r#"(?s)(?:\+\s*["'][^"']*/[^"']*["']\s*\+|format\s*\([^)]*/[^)]*)"#).ok()?;
    let mut candidates = Vec::new();

    for root in roots {
        for entry in WalkDir::new(root).follow_links(false).into_iter().filter_map(Result::ok) {
            if !entry.file_type().is_file()
                || !entry.path().extension().is_some_and(|e| e.to_string_lossy().eq_ignore_ascii_case("java"))
            { continue; }
            let Ok(source) = fs::read_to_string(entry.path()) else { continue; };
            if !current.is_match(&source) || !maximum.is_match(&source)
                || !event.is_match(&source) || !renderer.is_match(&source)
                || !ratio.is_match(&source)
            { continue; }

            let (digit_start_u, digit_step, decimal_u, separator_u, compact_suffix_u) = sprite_mapping(&source);
            let texture_path = find_texture(&source);
            let animation_frames = if source.contains("Math.floorDiv") {
                capture_u(&source, r"(?is)Math\s*\.\s*floorDiv\s*\([^,]+,\s*(\d+)").unwrap_or(1).max(1)
            } else { 1 };
            let animation_interval_frames = capture_u(&source, r"(?is)\w+\s*%\s*(\d+)\s*==\s*0").unwrap_or(1).max(1);
            let compact_threshold = capture_u(&source, r"(?is)>\s*(\d+)\s*\)\s*\{").unwrap_or(1000);
            let x_offset = referenced_offset_field(&source, true)
                .map(|field| configured_integer_default(roots, &field)).unwrap_or(0);
            let y_offset = referenced_offset_field(&source, false)
                .map(|field| configured_integer_default(roots, &field)).unwrap_or(0);
            let (texture_width, texture_height) = texture_path.as_deref()
                .and_then(|path| texture_dimensions(roots, path)).unwrap_or((256, 256));
            let plan = NativeHealthOverlayPlan {
                source_class: entry.path().file_stem().and_then(|s| s.to_str()).unwrap_or("HealthOverlay").to_owned(),
                source_path: entry.path().to_string_lossy().to_string(),
                texture_path,
                digit_start_u,
                digit_step,
                decimal_u,
                separator_u,
                compact_suffix_u,
                cell_width: digit_step.max(1),
                cell_height: digit_step.max(1),
                texture_width,
                texture_height,
                animation_frames,
                animation_interval_frames,
                compact_threshold,
                x_offset,
                y_offset,
            };
            let score = (plan.texture_path.is_some() as usize) * 4
                + (plan.digit_start_u.is_some() as usize) * 4
                + (source.contains("Character.getNumericValue") as usize);
            candidates.push((score, plan));
        }
    }
    candidates.sort_by(|a, b| b.0.cmp(&a.0));
    candidates.into_iter().next().map(|(_, plan)| plan)
}

fn compiled_health_integer(class: &ClassFile, instruction: &Instruction) -> Option<i32> {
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

fn compiled_switch_glyph_values(class: &ClassFile, method: &crate::bytecode::MemberInfo) -> BTreeMap<char, u32> {
    let Some(code) = method.code.as_ref() else { return BTreeMap::new(); };
    let Ok(instructions) = decode_instructions(&code.code) else { return BTreeMap::new(); };
    let mut mappings = BTreeMap::new();
    for switch in instructions.iter().filter(|instruction| matches!(instruction.opcode, 0xaa | 0xab)) {
        let mut cursor = switch.offset + 1;
        while cursor % 4 != 0 { cursor += 1; }
        let read_i32 = |at: usize| -> Option<i32> {
            Some(i32::from_be_bytes(code.code.get(at..at + 4)?.try_into().ok()?))
        };
        let pairs = if switch.opcode == 0xab {
            let Some(count) = read_i32(cursor + 4) else { continue; };
            if count < 0 || count > 4096 { continue; }
            (0..count as usize).filter_map(|index| {
                let at = cursor + 8 + index * 8;
                Some((read_i32(at)?, read_i32(at + 4)?))
            }).collect::<Vec<_>>()
        } else {
            let (Some(low), Some(high)) = (read_i32(cursor + 4), read_i32(cursor + 8)) else { continue; };
            if high < low || high as i64 - low as i64 > 4096 { continue; }
            (low..=high).filter_map(|key| {
                Some((key, read_i32(cursor + 12 + (key - low) as usize * 4)?))
            }).collect::<Vec<_>>()
        };
        for (key, branch) in pairs {
            let target = switch.offset as i64 + branch as i64;
            if target < 0 { continue; }
            let Some(index) = instructions.iter().position(|candidate| candidate.offset == target as usize) else { continue; };
            let value = instructions.iter().skip(index).take(4).find_map(|candidate| {
                if candidate.opcode == 0xac { return None; }
                compiled_health_integer(class, candidate)
            });
            let Some(character) = char::from_u32(key as u32) else { continue; };
            if let Some(value) = value.filter(|value| (0..=512).contains(value)) {
                mappings.insert(character, value as u32);
            }
        }
    }
    mappings
}

fn compiled_health_method_references(class: &ClassFile, method: &crate::bytecode::MemberInfo) -> Vec<String> {
    let Some(code) = method.code.as_ref() else { return Vec::new(); };
    let Ok(instructions) = decode_instructions(&code.code) else { return Vec::new(); };
    instructions.into_iter().filter_map(|instruction| {
        if !(0xb2..=0xb9).contains(&instruction.opcode) || instruction.operands.len() < 2 {
            return None;
        }
        let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
        class.member_reference(index).map(|(_, name, _)| name)
    }).collect()
}

fn compiled_health_method_integers(class: &ClassFile, method: &crate::bytecode::MemberInfo) -> Vec<i32> {
    let Some(code) = method.code.as_ref() else { return Vec::new(); };
    let Ok(instructions) = decode_instructions(&code.code) else { return Vec::new(); };
    instructions.iter().filter_map(|instruction| compiled_health_integer(class, instruction)).collect()
}

fn compiled_health_constant_before(
    class: &ClassFile,
    method: &crate::bytecode::MemberInfo,
    method_name: &str,
) -> Option<i32> {
    let code = method.code.as_ref()?;
    let instructions = decode_instructions(&code.code).ok()?;
    for (index, instruction) in instructions.iter().enumerate() {
        if !(0xb6..=0xb9).contains(&instruction.opcode) || instruction.operands.len() < 2 {
            continue;
        }
        let reference = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
        if class.member_reference(reference).is_some_and(|(_, name, _)| name == method_name) {
            return instructions.iter().take(index).rev().take(5)
                .find_map(|candidate| compiled_health_integer(class, candidate));
        }
    }
    None
}

fn compiled_health_atlas(class: &ClassFile) -> (Option<u32>, u32, Option<u32>, Option<u32>, Option<u32>, u32, u32, u32, u32, u32) {
    let mut digit_start = None;
    let mut digit_step = 9;
    let mut decimal = None;
    let mut separator = None;
    let mut compact_suffix = None;
    let mut cell_width = 9;
    let mut cell_height = 9;
    let mut animation_frames = 1;
    let mut animation_interval = 1;
    let mut compact_threshold = 1000;

    for method in &class.methods {
        let references = compiled_health_method_references(class, method);
        let integers = compiled_health_method_integers(class, method);
        if references.iter().any(|name| name == "getNumericValue") {
            if integers.contains(&10) && integers.contains(&9) {
                digit_start = Some(10);
                digit_step = 9;
            }
            for (glyph, value) in compiled_switch_glyph_values(class, method) {
                match glyph {
                    '.' => decimal = Some(value),
                    '/' => separator = Some(value),
                    'k' | 'K' => compact_suffix = Some(value),
                    _ => {}
                }
            }
        }
        if references.iter().any(|name| name == "floorDiv") {
            animation_frames = compiled_health_constant_before(class, method, "floorDiv")
                .filter(|value| (1..=16).contains(value))
                .unwrap_or(animation_frames as i32) as u32;
        }
        if references.iter().any(|name| name == "toString") {
            if let Some(value) = integers.iter().copied().filter(|value| (100..=100_000).contains(value)).max() {
                compact_threshold = value as u32;
            }
        }
        if references.iter().any(|name| matches!(
            name.as_str(), "drawTexturedModalRect" | "func_73729_b" | "blit"
        )) {
            let mut frequencies = BTreeMap::<i32, usize>::new();
            for value in integers.iter().copied().filter(|value| (1..=32).contains(value)) {
                *frequencies.entry(value).or_default() += 1;
            }
            if let Some((dimension, _)) = frequencies.into_iter().max_by_key(|(value, count)| (*count, *value)) {
                cell_width = dimension as u32;
                cell_height = dimension as u32;
            }
        }
        if method.code.as_ref().is_some_and(|code| {
            decode_instructions(&code.code).ok().is_some_and(|instructions| {
                instructions.iter().any(|instruction| instruction.opcode == 0x70)
            })
        }) {
            animation_interval = compiled_health_constant_before_opcode(class, method, 0x70)
                .filter(|value| (1..=30).contains(value))
                .unwrap_or(animation_interval as i32) as u32;
        }
    }

    (digit_start, digit_step, decimal, separator, compact_suffix,
        cell_width, cell_height, animation_frames, animation_interval, compact_threshold)
}

fn compiled_health_constant_before_opcode(
    class: &ClassFile,
    method: &crate::bytecode::MemberInfo,
    opcode: u8,
) -> Option<i32> {
    let code = method.code.as_ref()?;
    let instructions = decode_instructions(&code.code).ok()?;
    let (index, _) = instructions.iter().enumerate().find(|(_, instruction)| instruction.opcode == opcode)?;
    instructions.iter().take(index).rev().take(5)
        .find_map(|candidate| compiled_health_integer(class, candidate))
}

/// Recover the current/max-health counter from compiled listener classes.
pub fn discover_compiled_health_overlay(
    class_files: &BTreeMap<String, PathBuf>,
    roots: &[PathBuf],
) -> Option<NativeHealthOverlayPlan> {
    struct CompiledHudClass {
        name: String,
        path: PathBuf,
        event_listener: bool,
        referenced_classes: Vec<String>,
        reads_current: bool,
        reads_maximum: bool,
        draws_hud: bool,
        ratio_separator: bool,
        texture_path: Option<String>,
        atlas: (Option<u32>, u32, Option<u32>, Option<u32>, Option<u32>, u32, u32, u32, u32, u32),
    }

    let mut scanned = Vec::new();
    for path in class_files.values() {
        let Ok(bytes) = fs::read(path) else { continue; };
        let Ok(class) = ClassFile::parse(&bytes) else { continue; };
        let mut methods = Vec::new();
        let mut referenced_classes = Vec::new();
        let mut event_listener = false;

        for (index, entry) in class.constant_pool.iter().enumerate() {
            match entry {
                Some(ConstantPoolEntry::Class { .. }) => {
                    if let Some(name) = class.class_name(index as u16) {
                        if name.contains("RenderGameOverlayEvent")
                            || name.contains("RegisterGuiLayersEvent")
                            || name.contains("RenderGuiLayerEvent")
                        {
                            event_listener = true;
                        }
                    }
                }
                _ => {}
            }
            if entry.is_some() {
                if let Some((owner, name, _)) = class.member_reference(index as u16) {
                    referenced_classes.push(owner);
                    methods.push(name);
                }
            }
        }

        let reads_current = methods.iter().any(|name| matches!(
            name.as_str(), "getHealth" | "func_110143_aJ"
        ));
        let reads_maximum = methods.iter().any(|name| matches!(
            name.as_str(), "getMaxHealth" | "func_110138_aP"
        ));
        let draws_hud = methods.iter().any(|name| matches!(
            name.as_str(),
            "func_73729_b" | "func_78276_b" | "func_78261_a" | "func_175065_a"
                | "drawTexturedModalRect" | "drawStringWithShadow" | "drawString"
                | "blit" | "drawString"
        ));
        let ratio_separator = class.constant_pool.iter().enumerate().any(|(index, entry)| {
            entry.is_some() && class.string_constant(index as u16).is_some_and(|value| value == "/")
        });
        let texture_path = class.constant_pool.iter().enumerate().find_map(|(index, entry)| {
            if entry.is_none() { return None; }
            let raw = class.string_constant(index as u16)?.replace('\\', "/");
            let lower = raw.to_ascii_lowercase();
            let start = lower.find("textures/gui/")?;
            Some(raw[start..].to_owned())
        });
        let name = class.this_name()
            .map(str::to_owned)
            .unwrap_or_else(|| path.file_stem().and_then(|value| value.to_str()).unwrap_or("HealthOverlay").to_owned());

        scanned.push(CompiledHudClass {
            name,
            path: path.clone(),
            event_listener,
            referenced_classes,
            reads_current,
            reads_maximum,
            draws_hud,
            ratio_separator,
            texture_path,
            atlas: compiled_health_atlas(&class),
        });
    }

    // Legacy clients commonly split a HUD into a drawing helper and a separate
    // event subscriber. Connect those pieces through actual bytecode method/field
    // references rather than requiring them to be implemented in one class.
    let listener_targets: Vec<String> = scanned.iter()
        .filter(|class| class.event_listener)
        .flat_map(|class| class.referenced_classes.iter().cloned())
        .collect();

    let mut candidates = Vec::new();
    for class in scanned {
        let event_bound = class.event_listener || listener_targets.iter().any(|target| target == &class.name);
        if !class.reads_current || !class.reads_maximum || !class.draws_hud
            || !class.ratio_separator || !event_bound
        {
            continue;
        }

        let (texture_width, texture_height) = class.texture_path.as_deref()
            .and_then(|wanted| texture_dimensions(roots, wanted)).unwrap_or((256, 256));
        let source_class = class.name.rsplit('/').next().unwrap_or(&class.name).to_owned();
        let plan = NativeHealthOverlayPlan {
            source_class,
            source_path: class.path.to_string_lossy().to_string(),
            texture_path: class.texture_path,
            digit_start_u: class.atlas.0,
            digit_step: class.atlas.1,
            decimal_u: class.atlas.2,
            separator_u: class.atlas.3,
            compact_suffix_u: class.atlas.4,
            cell_width: class.atlas.5,
            cell_height: class.atlas.6,
            texture_width,
            texture_height,
            animation_frames: class.atlas.7,
            animation_interval_frames: class.atlas.8,
            compact_threshold: class.atlas.9,
            x_offset: 0,
            y_offset: 0,
        };
        let score = (plan.texture_path.is_some() as usize) * 2
            + (class.event_listener as usize) * 4
            + (class.draws_hud as usize);
        candidates.push((score, plan));
    }

    candidates.sort_by(|left, right| right.0.cmp(&left.0));
    candidates.into_iter().next().map(|(_, plan)| plan)
}

/// Emit the source-recovered current/max-health HUD as a NeoForge 1.21.1 GUI layer.
/// Copy a recovered HUD atlas into the target mod namespace used by the generated GUI layer.
pub fn copy_health_overlay_texture(
    roots: &[PathBuf],
    resources_root: &std::path::Path,
    mod_id: &str,
    plan: &NativeHealthOverlayPlan,
) -> anyhow::Result<Option<String>> {
    let Some(texture_path) = plan.texture_path.as_deref() else { return Ok(None); };
    let relative = std::path::Path::new(texture_path);
    if relative.is_absolute() || relative.components().any(|part| {
        matches!(part, std::path::Component::ParentDir | std::path::Component::RootDir | std::path::Component::Prefix(_))
    }) {
        anyhow::bail!("Recovered HUD texture path is not a safe relative resource path: {texture_path}");
    }

    let normalized = texture_path.replace('\\', "/").trim_start_matches('/').to_owned();
    let destination = resources_root.join("assets").join(mod_id).join(relative);
    if destination.is_file() {
        return Ok(Some(format!("assets/{mod_id}/{normalized}")));
    }

    let wanted = normalized.to_ascii_lowercase();
    let mut source = None;
    'roots: for root in roots {
        for entry in WalkDir::new(root).follow_links(false).into_iter().filter_map(Result::ok) {
            if !entry.file_type().is_file() { continue; }
            let path = entry.path().to_string_lossy().replace('\\', "/").to_ascii_lowercase();
            if path.ends_with(&wanted) {
                source = Some(entry.path().to_path_buf());
                break 'roots;
            }
        }
    }
    let Some(source) = source else { return Ok(None); };

    if let Some(parent) = destination.parent() { fs::create_dir_all(parent)?; }
    fs::copy(source, &destination)?;
    Ok(Some(format!("assets/{mod_id}/{normalized}")))
}

pub fn generate_health_overlay_java(package: &str, mod_id: &str, plan: &NativeHealthOverlayPlan) -> String {
    let atlas_enabled = plan.texture_path.is_some()
        && plan.digit_start_u.is_some()
        && plan.separator_u.is_some()
        && plan.compact_suffix_u.is_some();
    let atlas_import = if atlas_enabled { "import net.minecraft.resources.ResourceLocation;\n" } else { "" };
    let value_width = if atlas_enabled {
        format!("value.replace(\".\", \"\").length() * {}", plan.cell_width)
    } else {
        "minecraft.font.width(value)".to_owned()
    };
    let atlas_code = if atlas_enabled {
        format!(r#"    private static final ResourceLocation TEXTURE = ResourceLocation.fromNamespaceAndPath("{mod_id}", "{texture}");
    private static final int DIGIT_START_U = {digit_start};
    private static final int DIGIT_STEP = {digit_step};
    private static final int DECIMAL_U = {decimal_u};
    private static final int SEPARATOR_U = {separator_u};
    private static final int COMPACT_SUFFIX_U = {suffix_u};
    private static final int CELL_WIDTH = {cell_width};
    private static final int CELL_HEIGHT = {cell_height};
    private static final int TEXTURE_WIDTH = {texture_width};
    private static final int TEXTURE_HEIGHT = {texture_height};
    private static final int ANIMATION_FRAMES = {frames};
    private static final int ANIMATION_INTERVAL_FRAMES = {interval};
    private static int renderFrames;
    private static int animationOffset;

    private static int spriteU(char glyph) {{
        if (glyph >= '0' && glyph <= '9') return DIGIT_START_U + (glyph - '0') * DIGIT_STEP;
        return switch (glyph) {{
            case '.' -> DECIMAL_U;
            case '/' -> SEPARATOR_U;
            case 'k' -> COMPACT_SUFFIX_U;
            default -> -1;
        }};
    }}

    private static void drawHealth(GuiGraphics graphics, String value, int x, int y) {{
        if (renderFrames++ % ANIMATION_INTERVAL_FRAMES == 0) {{
            animationOffset++;
            int cycle = value.length() * ANIMATION_FRAMES + ANIMATION_FRAMES;
            if (animationOffset >= cycle) animationOffset = 0;
        }}
        int cursor = 0;
        for (int index = 0; index < value.length(); index++) {{
            char glyph = value.charAt(index);
            int u = spriteU(glyph);
            if (u >= 0) {{
                int v = Math.floorDiv(animationOffset, ANIMATION_FRAMES) == index
                    ? CELL_HEIGHT * (animationOffset % ANIMATION_FRAMES) : 0;
                graphics.blit(TEXTURE, x + cursor, y, u, v, CELL_WIDTH, CELL_HEIGHT, TEXTURE_WIDTH, TEXTURE_HEIGHT);
            }}
            cursor += glyph == '.' ? Math.max(1, CELL_WIDTH / 3) : CELL_WIDTH;
        }}
        graphics.blit(TEXTURE, x - CELL_WIDTH - 2, y, 0, 0, CELL_WIDTH, CELL_HEIGHT, TEXTURE_WIDTH, TEXTURE_HEIGHT);
    }}
"#,
            texture=plan.texture_path.as_deref().unwrap_or("textures/gui/health.png"),
            digit_start=plan.digit_start_u.unwrap_or(0),
            digit_step=plan.digit_step,
            decimal_u=plan.decimal_u.unwrap_or(0),
            separator_u=plan.separator_u.unwrap_or(0),
            suffix_u=plan.compact_suffix_u.unwrap_or(0),
            cell_width=plan.cell_width,
            cell_height=plan.cell_height,
            texture_width=plan.texture_width,
            texture_height=plan.texture_height,
            frames=plan.animation_frames.max(1),
            interval=plan.animation_interval_frames.max(1),
        )
    } else {
        r#"    private static void drawHealth(GuiGraphics graphics, String value, int x, int y) {
        graphics.drawString(Minecraft.getInstance().font, value, x, y, 0xFFFFFF, true);
    }
"#.to_owned()
    };

    format!(r#"package {package}.client;

import net.minecraft.client.DeltaTracker;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.world.entity.player.Player;
import net.neoforged.api.distmarker.Dist;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.client.event.RegisterGuiLayersEvent;
{atlas_import}
@EventBusSubscriber(modid = "{mod_id}", bus = EventBusSubscriber.Bus.MOD, value = Dist.CLIENT)
public final class HealthValueOverlay {{
    private static final int COMPACT_THRESHOLD = {threshold};
    private HealthValueOverlay() {{}}

    @SubscribeEvent
    public static void registerGuiLayers(RegisterGuiLayersEvent event) {{
        event.registerAboveAll(net.minecraft.resources.ResourceLocation.fromNamespaceAndPath("{mod_id}", "health_counter"), HealthValueOverlay::render);
    }}

    private static void render(GuiGraphics graphics, DeltaTracker deltaTracker) {{
        Minecraft minecraft = Minecraft.getInstance();
        Player player = minecraft.player;
        if (player == null || minecraft.screen != null) return;

        String current = formatHealth(Math.round(player.getHealth()));
        String maximum = formatHealth(Math.round(player.getMaxHealth()));
        String value = current + "/" + maximum;
        int width = {value_width};
        int x = (minecraft.getWindow().getGuiScaledWidth() / 2 - 91) / 2 - width / 2 + {x_offset};
        int y = minecraft.getWindow().getGuiScaledHeight() - 13 + {y_offset};
        drawHealth(graphics, value, x, y);
    }}

    private static String formatHealth(int health) {{
        if (health > COMPACT_THRESHOLD) {{
            float compact = Math.round(health / 100.0F) / 10.0F;
            return compact + "k";
        }}
        return Integer.toString(health);
    }}

{atlas_code}}}
"#,
        package=package,
        mod_id=mod_id,
        atlas_import=atlas_import,
        threshold=plan.compact_threshold,
        x_offset=plan.x_offset,
        y_offset=plan.y_offset,
        value_width=value_width,
        atlas_code=atlas_code,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    const SOURCE: &str = r#"package sample.client;
import net.minecraftforge.client.event.RenderGameOverlayEvent;
class NumericVitals {
  void render(RenderGameOverlayEvent.Post event) {
    int maximum = player.func_110138_aP();
    int current = player.func_110143_aJ();
    String display = current + "/" + maximum;
    drawAtlas(display);
    if (frame % 5 == 0) Math.floorDiv(frameValue, 4);
  }
  int digitSprite(char c) { return 10 + Character.getNumericValue(c) * 9; }
  int specialSprite(char c) { switch(c) { case '.': return 118; case '/': return 109; case 'k': return 100; } return 0; }
  void drawAtlas(String s) { gui.func_73729_b(x, y, 0, 0, 9, 9); }
  String shorten(int health) { if (health > 1000) return "k"; return ""; }
}
new ResourceLocation("example", "textures/gui/vitals.png");
"#;

    #[test]
    fn detects_ratio_hud_without_mod_or_class_name_matching() {
        let root = tempdir().unwrap();
        let java = root.path().join("unrelated/client/NumericVitals.java");
        fs::create_dir_all(java.parent().unwrap()).unwrap();
        fs::write(&java, SOURCE.replace(
            "    int maximum = player.func_110138_aP();",
            "    int x = (scaledresolution.func_78326_a() / 2 - 91) / 2 - width / 2 + ConfigurationHandler.horizontal_offset;\\n    int y = scaledresolution.func_78328_b() - 13 + ConfigurationHandler.vertical_offset;\\n    int maximum = player.func_110138_aP();"
        )).unwrap();
        fs::write(root.path().join("Config.java"), r#"
            class Config {
                static int horizontal_offset;
                static int vertical_offset;
                void load() {
                    horizontal_offset = cfg.get("HUD", "horizontal", 3).getInt();
                    vertical_offset = cfg.get("HUD", "vertical", -4).getInt();
                }
            }
        "#).unwrap();
        let plan = discover_health_overlay(&[root.path().to_path_buf()]).unwrap();
        assert_eq!(plan.source_class, "NumericVitals");
        assert_eq!(plan.texture_path.as_deref(), Some("textures/gui/vitals.png"));
        assert_eq!(plan.digit_start_u, Some(10));
        assert_eq!(plan.digit_step, 9);
        assert_eq!(plan.decimal_u, Some(118));
        assert_eq!(plan.separator_u, Some(109));
        assert_eq!(plan.compact_suffix_u, Some(100));
        assert_eq!(plan.compact_threshold, 1000);
        assert_eq!(plan.x_offset, 3);
        assert_eq!(plan.y_offset, -4);
        assert_eq!(plan.animation_frames, 4);
        assert_eq!(plan.animation_interval_frames, 5);
    }

    #[test]
    fn generated_overlay_registers_only_on_the_client_mod_bus() {
        let plan = NativeHealthOverlayPlan {
            source_class: "NumericVitals".to_owned(),
            source_path: "NumericVitals.java".to_owned(),
            texture_path: None,
            digit_start_u: None,
            digit_step: 9,
            decimal_u: None,
            separator_u: None,
            compact_suffix_u: None,
            cell_width: 9,
            cell_height: 9,
            texture_width: 256,
            texture_height: 256,
            animation_frames: 1,
            animation_interval_frames: 1,
            compact_threshold: 1000,
            x_offset: 0,
            y_offset: 0,
        };
        let java = generate_health_overlay_java("com.example.ported", "ported", &plan);
        assert!(java.contains("@EventBusSubscriber(modid = \"ported\""));
        assert!(java.contains("bus = EventBusSubscriber.Bus.MOD"));
        assert!(java.contains("value = Dist.CLIENT"));
        assert!(java.contains("@SubscribeEvent"));
        assert!(java.contains("RegisterGuiLayersEvent event"));
        assert!(java.contains("int width = minecraft.font.width(value);"));
        assert!(java.contains("graphics.drawString(Minecraft.getInstance().font, value, x, y, 0xFFFFFF, true);"));
    }

    #[test]
    fn atlas_backed_overlay_emits_the_recovered_glyph_dimensions() {
        let plan = NativeHealthOverlayPlan {
            source_class: "HudRenderer".to_owned(),
            source_path: "HudRenderer.class".to_owned(),
            texture_path: Some("textures/gui/vitals.png".to_owned()),
            digit_start_u: Some(10),
            digit_step: 9,
            decimal_u: Some(118),
            separator_u: Some(109),
            compact_suffix_u: Some(100),
            cell_width: 9,
            cell_height: 9,
            texture_width: 256,
            texture_height: 256,
            animation_frames: 4,
            animation_interval_frames: 5,
            compact_threshold: 1000,
            x_offset: 2,
            y_offset: -3,
        };
        let java = generate_health_overlay_java("com.example.ported", "ported", &plan);
        assert!(java.contains("private static final int CELL_WIDTH = 9;"));
        assert!(java.contains("private static final int CELL_HEIGHT = 9;"));
        assert!(java.contains("int width = value.replace(\".\", \"\").length() * 9;"));
        assert!(java.contains("graphics.blit(TEXTURE"));
    }

    #[test]
    fn copies_health_overlay_texture_into_target_namespace() {
        let source_root = tempdir().unwrap();
        let resources_root = tempdir().unwrap();
        let source_texture = source_root.path()
            .join("assets/lostinfinity/textures/gui/healthicon.png");
        fs::create_dir_all(source_texture.parent().unwrap()).unwrap();
        fs::write(&source_texture, b"health atlas").unwrap();
        let plan = NativeHealthOverlayPlan {
            source_class: "HealthValueGUI".to_owned(),
            source_path: "HealthValueGUI.class".to_owned(),
            texture_path: Some("textures/gui/healthicon.png".to_owned()),
            digit_start_u: Some(10),
            digit_step: 9,
            decimal_u: Some(118),
            separator_u: Some(109),
            compact_suffix_u: Some(100),
            cell_width: 9,
            cell_height: 9,
            texture_width: 256,
            texture_height: 256,
            animation_frames: 4,
            animation_interval_frames: 5,
            compact_threshold: 1000,
            x_offset: 0,
            y_offset: 0,
        };
        let path = copy_health_overlay_texture(
            &[source_root.path().to_path_buf()],
            resources_root.path(),
            "ported",
            &plan,
        ).unwrap().unwrap();
        assert_eq!(path, "assets/ported/textures/gui/healthicon.png");
        assert_eq!(
            fs::read(resources_root.path().join(&path)).unwrap(),
            b"health atlas"
        );
    }

    #[test]
    fn ignores_damage_helpers_without_a_client_ratio_overlay() {
        let root = tempdir().unwrap();
        fs::write(root.path().join("DamageMath.java"),
            "class DamageMath { float hit() { return target.getHealth() - target.getMaxHealth(); } }").unwrap();
        assert!(discover_health_overlay(&[root.path().to_path_buf()]).is_none());
    }
}
