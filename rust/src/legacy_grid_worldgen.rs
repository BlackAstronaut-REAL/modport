//! Source-driven recovery of legacy chunk generators that place structure templates
//! from a fixed CSV grid while leaving terrain empty.
//!
//! The analysis reads the old generator's own resolver methods. No mod IDs,
//! dimension names, CSV names, offsets, or piece mappings are baked in.

use anyhow::{Context, Result};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

use crate::compiled_registry::CompiledRegistryIndex;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LegacyGridPlan {
    pub generator_class: String,
    pub grid_resource: String,
    pub row_offset: i32,
    pub column_offset: i32,
    pub base_y: i32,
    pub chunk_center_offset: i32,
    pub pieces: BTreeMap<String, LegacyGridCell>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LegacyGridCell {
    /// Each alternative represents one branch in the old resolver.
    pub alternatives: Vec<Vec<LegacyGridPlacement>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LegacyGridPlacement {
    /// Candidate paths relative to the target namespace's structures folder.
    pub templates: Vec<String>,
    pub y_offset: i32,
    pub x_offset_max: i32,
    pub z_offset_max: i32,
    /// -99 means use the rotation value stored in the CSV cell.
    pub rotation: i32,
}

fn java_method_body<'a>(source: &'a str, method_name: &str) -> Option<&'a str> {
    let signature = Regex::new(&format!(r"\b{}\s*\([^;{{}}]*\)\s*\{{", regex::escape(method_name))).ok()?;
    let matched = signature.find(source)?;
    let open = matched.end().checked_sub(1)?;
    let bytes = source.as_bytes();
    let mut depth = 0usize;
    let mut in_string = false;
    let mut in_char = false;
    let mut escaped = false;
    let mut line_comment = false;
    let mut block_comment = false;
    let mut index = open;
    while index < bytes.len() {
        let byte = bytes[index];
        let next = bytes.get(index + 1).copied().unwrap_or_default();
        if line_comment {
            if byte == b'\n' { line_comment = false; }
            index += 1;
            continue;
        }
        if block_comment {
            if byte == b'*' && next == b'/' { block_comment = false; index += 2; continue; }
            index += 1;
            continue;
        }
        if in_string || in_char {
            if escaped { escaped = false; }
            else if byte == b'\\' { escaped = true; }
            else if (in_string && byte == b'"') || (in_char && byte == b'\'') {
                in_string = false;
                in_char = false;
            }
            index += 1;
            continue;
        }
        if byte == b'/' && next == b'/' { line_comment = true; index += 2; continue; }
        if byte == b'/' && next == b'*' { block_comment = true; index += 2; continue; }
        if byte == b'"' { in_string = true; index += 1; continue; }
        if byte == b'\'' { in_char = true; index += 1; continue; }
        if byte == b'{' { depth += 1; }
        if byte == b'}' {
            depth = depth.saturating_sub(1);
            if depth == 0 { return source.get(open + 1..index); }
        }
        index += 1;
    }
    None
}

fn switch_cases(body: &str) -> Vec<(String, Vec<String>)> {
    let case_re = Regex::new(r#"case\s+"([^"]+)"\s*:"#).unwrap();
    let return_re = Regex::new(r"return\s+(.+?);").unwrap();
    let positions: Vec<_> = case_re.captures_iter(body).filter_map(|capture| {
        let whole = capture.get(0)?;
        let key = capture.get(1)?.as_str().to_owned();
        Some((whole.start(), whole.end(), key))
    }).collect();
    let mut cases = Vec::new();
    let mut pending_keys = Vec::new();
    for (index, (_, start_body, key)) in positions.iter().enumerate() {
        let end = positions.get(index + 1).map(|value| value.0)
            .or_else(|| body[*start_body..].find("default:").map(|offset| *start_body + offset))
            .unwrap_or(body.len());
        pending_keys.push(key.clone());
        let returns = return_re.captures_iter(&body[*start_body..end])
            .filter_map(|capture| capture.get(1).map(|value| value.as_str().trim().to_owned()))
            .collect::<Vec<_>>();
        // Java permits consecutive case labels to share one body. Preserve
        // that fall-through mapping rather than dropping all but the final
        // label (common in decompiled switch statements).
        if !returns.is_empty() {
            for pending in pending_keys.drain(..) {
                cases.push((pending, returns.clone()));
            }
        }
    }
    cases
}

fn candidate_method_names(source: &str) -> Vec<String> {
    let method_re = Regex::new(
        r"(?:public|private|protected)\s+(?:(?:static|final|synchronized)\s+)*(?:[A-Za-z_$][\w.$<>\[\]?]*\s+)+([A-Za-z_$][\w$]*)\s*\([^;{}]*\)\s*\{"
    ).unwrap();
    let mut names = method_re.captures_iter(source)
        .filter_map(|capture| capture.get(1).map(|value| value.as_str().to_owned()))
        .collect::<Vec<_>>();
    names.sort();
    names.dedup();
    names
}

fn area_methods(source: &str) -> BTreeMap<i32, String> {
    let mut candidates = vec!["typeToStructureName".to_owned()];
    candidates.extend(candidate_method_names(source));
    let area_re = Regex::new(r"case\s+(-?\d+)\s*:\s*return\s+(?:this\.)?(\w+)\s*\(\s*pieceType\s*\)").unwrap();
    for name in candidates {
        let Some(body) = java_method_body(source, &name) else { continue };
        let mut output = BTreeMap::new();
        for capture in area_re.captures_iter(body) {
            if let (Ok(area), Some(method)) = (capture[1].parse::<i32>(), capture.get(2)) {
                output.insert(area, method.as_str().to_owned());
            }
        }
        if !output.is_empty() { return output; }
    }
    BTreeMap::new()
}

/// Removes only parentheses that wrap the complete Java expression. Using
/// trim_matches(')') here corrupts ordinary method calls such as randomHall().
fn strip_outer_parentheses(mut expression: &str) -> &str {
    expression = expression.trim();
    loop {
        if !expression.starts_with('(') || !expression.ends_with(')') {
            return expression;
        }
        let bytes = expression.as_bytes();
        let mut depth = 0usize;
        let mut in_string = false;
        let mut in_char = false;
        let mut escaped = false;
        let mut wraps_expression = true;
        for (index, byte) in bytes.iter().copied().enumerate() {
            if in_string || in_char {
                if escaped {
                    escaped = false;
                } else if byte == b'\\' {
                    escaped = true;
                } else if (in_string && byte == b'"') || (in_char && byte == b'\'') {
                    in_string = false;
                    in_char = false;
                }
                continue;
            }
            if byte == b'"' {
                in_string = true;
            } else if byte == b'\'' {
                in_char = true;
            } else if byte == b'(' {
                depth += 1;
            } else if byte == b')' {
                depth = depth.saturating_sub(1);
                if depth == 0 && index + 1 < bytes.len() {
                    wraps_expression = false;
                    break;
                }
            }
        }
        if !wraps_expression || depth != 0 {
            return expression;
        }
        expression = expression[1..expression.len() - 1].trim();
    }
}

/// Infer whether a source mod's randomPiece helper emits zero- or one-based
/// template suffixes. Random.nextInt(n) is zero-based; only an explicit
/// increment in the helper makes the generated resource names one-based.
fn random_piece_index_start(source: &str) -> usize {
    let Some(body) = java_method_body(source, "randomPiece") else { return 0 };
    let assignment = Regex::new(
        r"(?:int|long)\s+([A-Za-z_$][\w$]*)\s*=\s*(?:this\.)?rand\.nextInt\s*\("
    ).unwrap();
    if let Some(variable) = assignment.captures(body).and_then(|capture| capture.get(1)) {
        let name = regex::escape(variable.as_str());
        let increment = Regex::new(&format!(
            r"(?:\+\+\s*{name}\b|\b{name}\s*\+\+|\b{name}\s*\+=\s*1\b|\b{name}\s*=\s*(?:{name}\s*\+\s*1|1\s*\+\s*{name}))"
        )).unwrap();
        if increment.is_match(body) { return 1; }
    }
    let inline_increment = Regex::new(
        r"(?:this\.)?rand\.nextInt\s*\([^)]*\)\s*\+\s*1\b"
    ).unwrap();
    if inline_increment.is_match(body) { 1 } else { 0 }
}

fn direct_random_piece(source: &str, expression: &str) -> Option<Vec<String>> {
    let call = Regex::new(r#"randomPiece\s*\(\s*"([^"]+)"\s*,\s*"([^"]+)"\s*,\s*(\d+)\s*\)"#).unwrap();
    let capture = call.captures(expression)?;
    let folder = capture.get(1)?.as_str().trim_matches('/');
    let stem = capture.get(2)?.as_str();
    let count = capture[3].parse::<usize>().ok()?.min(512);
    if count == 0 { return None; }
    let start = random_piece_index_start(source);
    Some((0..count).map(|offset| format!("{folder}/{stem}{}", offset + start)).collect())
}

fn resolve_templates(source: &str, expression: &str, visited: &mut BTreeSet<String>) -> Vec<String> {
    let expression = strip_outer_parentheses(expression);
    if let Some(values) = direct_random_piece(source, expression) { return values; }
    if expression.starts_with('"') && expression.ends_with('"') && expression.len() >= 2 {
        return vec![expression[1..expression.len()-1].to_owned()];
    }
    let call_re = Regex::new(r"(?:this\.)?([A-Za-z_$][A-Za-z0-9_$]*)\s*\(\s*\)").unwrap();
    if let Some(capture) = call_re.captures(expression) {
        let method = capture[1].to_owned();
        if !visited.insert(method.clone()) { return Vec::new(); }
        let Some(body) = java_method_body(source, &method) else { return Vec::new() };
        let output = resolve_templates_from_body(source, body, visited);
        visited.remove(&method);
        return output;
    }
    Vec::new()
}

fn resolve_templates_from_body(source: &str, body: &str, visited: &mut BTreeSet<String>) -> Vec<String> {
    let mut output = Vec::new();
    let random_piece_re = Regex::new(r#"randomPiece\s*\(\s*"([^"]+)"\s*,\s*"([^"]+)"\s*,\s*(\d+)\s*\)"#).unwrap();
    for capture in random_piece_re.captures_iter(body) {
        if let Some(call) = capture.get(0) {
            if let Some(templates) = direct_random_piece(source, call.as_str()) {
                output.extend(templates);
            }
        }
    }
    let return_re = Regex::new(r"return\s+(.+?);").unwrap();
    let dynamic_re = Regex::new(r#"^"([^"]*)"\s*\+\s*([A-Za-z_$][A-Za-z0-9_$]*)$"#).unwrap();
    for capture in return_re.captures_iter(body) {
        let expression = capture[1].trim();
        if expression.contains("randomPiece") { continue; }
        if expression.starts_with('"') && expression.ends_with('"') && expression.len() >= 2 {
            output.push(expression[1..expression.len()-1].to_owned());
            continue;
        }
        if let Some(dynamic) = dynamic_re.captures(expression) {
            let prefix = dynamic[1].to_owned();
            let variable = &dynamic[2];
            let count_re = Regex::new(&format!(r"(?:int|long)\s+{}\s*=\s*this\.rand\.nextInt\s*\(\s*(\d+)\s*\)", regex::escape(variable))).unwrap();
            let increment_re = Regex::new(&format!(r"(?:\+\+{}|{}\+\+|{}\s*\+=\s*1)", regex::escape(variable), regex::escape(variable), regex::escape(variable))).unwrap();
            if let Some(range) = count_re.captures(body).and_then(|c| c.get(1)).and_then(|v| v.as_str().parse::<usize>().ok()) {
                let start = if increment_re.is_match(body) { 1 } else { 0 };
                for number in start..(start + range.min(512)) { output.push(format!("{prefix}{number}")); }
            } else {
                output.push(prefix);
            }
            continue;
        }
        if let Some(values) = direct_random_piece(source, expression) { output.extend(values); continue; }
        let call_re = Regex::new(r"(?:this\.)?([A-Za-z_$][A-Za-z0-9_$]*)\s*\(\s*\)").unwrap();
        if let Some(call) = call_re.captures(expression) {
            let method = call[1].to_owned();
            if visited.insert(method.clone()) {
                if let Some(nested) = java_method_body(source, &method) {
                    output.extend(resolve_templates_from_body(source, nested, visited));
                }
                visited.remove(&method);
            }
        }
    }
    output.sort();
    output.dedup();
    output
}

#[derive(Debug, Clone)]
struct ExtraDetail {
    templates: Vec<String>,
    y_offset: i32,
    x_offset_max: i32,
    z_offset_max: i32,
    rotation: i32,
}

fn extra_details(source: &str) -> BTreeMap<String, Vec<ExtraDetail>> {
    let mut candidates = vec!["extraStructureDetail".to_owned()];
    candidates.extend(candidate_method_names(source));
    let literal = Regex::new(r#"^"([^"]+),(-?\d+),(-?\d+),(-?\d+),(-?\d+)"$"#).unwrap();
    let suffix = Regex::new(r#"^(.+?)\s*\+\s*",(-?\d+),(-?\d+),(-?\d+),(-?\d+)"$"#).unwrap();
    for name in candidates {
        let Some(body) = java_method_body(source, &name) else { continue };
        let mut output = BTreeMap::new();
        for (key, returns) in switch_cases(body) {
            let mut details = Vec::new();
            for expression in returns {
                let (template_expression, y, x_max, z_max, rotation) =
                    if let Some(capture) = literal.captures(&expression) {
                        (format!("\"{}\"", &capture[1]), capture[2].parse().unwrap_or(0),
                         capture[3].parse().unwrap_or(0), capture[4].parse().unwrap_or(0), capture[5].parse().unwrap_or(0))
                    } else if let Some(capture) = suffix.captures(&expression) {
                        (capture[1].trim().to_owned(), capture[2].parse().unwrap_or(0),
                         capture[3].parse().unwrap_or(0), capture[4].parse().unwrap_or(0), capture[5].parse().unwrap_or(0))
                    } else { continue };
                let templates = resolve_templates(source, &template_expression, &mut BTreeSet::new());
                if !templates.is_empty() {
                    details.push(ExtraDetail { templates, y_offset: y, x_offset_max: x_max.max(0),
                        z_offset_max: z_max.max(0), rotation });
                }
            }
            if !details.is_empty() { output.insert(key, details); }
        }
        if !output.is_empty() { return output; }
    }
    BTreeMap::new()
}
fn parse_cell_alternatives(
    source: &str,
    returns: &[String],
    extras: &BTreeMap<String, Vec<ExtraDetail>>,
) -> Vec<Vec<LegacyGridPlacement>> {
    let marker_re = Regex::new(r#"^(.+?)\s*\+\s*",([^"]+)"$"#).unwrap();
    let mut alternatives = Vec::new();
    for expression in returns {
        let (primary_expression, extra_marker) = if let Some(capture) = marker_re.captures(expression) {
            (capture[1].trim().to_owned(), Some(capture[2].to_owned()))
        } else if expression.starts_with('"') && expression.ends_with('"') && expression.len() >= 2 {
            let literal = &expression[1..expression.len() - 1];
            if let Some((primary, marker)) = literal.split_once(',') {
                (format!("\"{primary}\""), Some(marker.to_owned()))
            } else {
                (expression.trim().to_owned(), None)
            }
        } else {
            (expression.trim().to_owned(), None)
        };
        let templates = resolve_templates(source, &primary_expression, &mut BTreeSet::new());
        if templates.is_empty() { continue; }
        let mut placements = vec![LegacyGridPlacement {
            templates, y_offset: 0, x_offset_max: 0, z_offset_max: 0, rotation: -99,
        }];
        if let Some(marker) = extra_marker {
            if let Some(details) = extras.get(&marker) {
                for detail in details {
                    placements.push(LegacyGridPlacement {
                        templates: detail.templates.clone(),
                        y_offset: detail.y_offset,
                        x_offset_max: detail.x_offset_max,
                        z_offset_max: detail.z_offset_max,
                        rotation: detail.rotation,
                    });
                }
            }
        }
        alternatives.push(placements);
    }
    alternatives
}

pub(crate) fn find_csv_relative_path(roots: &[PathBuf], source_modid: &str, file_name: &str) -> Option<String> {
    let mut matches = Vec::new();
    for root in roots {
        for entry in WalkDir::new(root).follow_links(false).into_iter().filter_map(|e| e.ok()) {
            if !entry.file_type().is_file() || !entry.file_name().to_string_lossy().eq_ignore_ascii_case(file_name) { continue; }
            if !entry.path().extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("csv")) { continue; }
            let parts = entry.path().components().map(|c| c.as_os_str().to_string_lossy().to_string()).collect::<Vec<_>>();
            let Some(structures) = parts.iter().rposition(|p| p.eq_ignore_ascii_case("structures")) else { continue };
            if structures + 1 >= parts.len() { continue; }
            if let Some(assets) = parts.iter().position(|p| p.eq_ignore_ascii_case("assets")) {
                if assets + 1 < parts.len() && !source_modid.is_empty()
                    && !parts[assets + 1].eq_ignore_ascii_case(source_modid) { continue; }
            }
            matches.push(parts[structures + 1..].join("/"));
        }
    }
    matches.sort();
    matches.dedup();
    matches.into_iter().next()
}

fn is_empty_chunk_generator(source: &str) -> bool {
    let grid_parser = source.contains("GridParse") || source.contains("GridParser") || source.contains("GridReader");
    let template_placement = ["WorldGenStructure", "StructureTemplate", "TemplateManager",
        "generateWithRotation", "placeInWorld"].iter().any(|needle| source.contains(needle));
    if !grid_parser || !source.contains("getNodeAtLocation")
        || !template_placement || !source.contains("new ChunkPrimer") {
        return false;
    }
    ["func_185932_a", "generateChunk", "fillFromNoise", "makeBase"]
        .iter().filter_map(|name| java_method_body(source, name)).any(|body| {
            body.contains("new ChunkPrimer") && !body.contains("setBlockState(") && !body.contains("setBlock(")
        })
}

pub fn parse_grid_generator_source(
    source: &str,
    generator_class: &str,
    roots: &[PathBuf],
    source_modid: &str,
    target_modid: &str,
) -> Option<LegacyGridPlan> {
    if !is_empty_chunk_generator(source) { return None; }
    let grid_file_re = Regex::new(r#"new\s+(?:[A-Za-z_$][A-Za-z0-9_$.]*\.)?(?:GridParse|GridParser|GridReader)\s*\(\s*"([^"]+)"\s*\)"#).ok()?;
    let grid_file = grid_file_re.captures(source)?.get(1)?.as_str().to_owned();
    let grid_relative = find_csv_relative_path(roots, source_modid, &grid_file)
        .unwrap_or_else(|| format!("predefined/{grid_file}"));
    let node_re = Regex::new(r"getNodeAtLocation\s*\([^,]+,\s*[^,]+,\s*(-?\d+)\s*,\s*(-?\d+)\s*\)").ok()?;
    let node = node_re.captures(source)?;
    let row_offset = node[1].parse().ok()?;
    let column_offset = node[2].parse().ok()?;

    let base_y_from_node = Regex::new(r"int\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*node\.get(?:HeightDiff|HeightOffset)\s*\(\s*\)").ok()?;
    let direct_base_y = Regex::new(r"new\s+BlockPos\s*\([^,]+,\s*(-?\d+)\s*\+\s*node\.get(?:HeightDiff|HeightOffset)\s*\(\s*\)").ok()?;
    let base_y = if let Some(variable) = base_y_from_node.captures(source).and_then(|c| c.get(1)) {
        let expression = Regex::new(&format!(r"new\s+BlockPos\s*\(\s*posX\s*,\s*(-?\d+)\s*\+\s*{}\b", regex::escape(variable.as_str()))).ok()?;
        expression.captures(source).and_then(|c| c[1].parse().ok()).unwrap_or(0)
    } else {
        direct_base_y.captures(source).and_then(|c| c[1].parse().ok()).unwrap_or(0)
    };
    let center_re = Regex::new(r"chunk[XYZ]\s*\*\s*16\s*\+\s*(\d+)").ok()?;
    let chunk_center_offset = center_re.captures_iter(source).filter_map(|c| c[1].parse::<i32>().ok()).next().unwrap_or(8);

    let extras = extra_details(source);
    let mut pieces = BTreeMap::new();
    for (area, method_name) in area_methods(source) {
        let Some(body) = java_method_body(source, &method_name) else { continue };
        for (piece_code, returns) in switch_cases(body) {
            let alternatives = parse_cell_alternatives(source, &returns, &extras);
            if !alternatives.is_empty() {
                pieces.insert(format!("{area}{piece_code}"), LegacyGridCell { alternatives });
            }
        }
    }
    if pieces.is_empty() { return None; }

    Some(LegacyGridPlan {
        generator_class: generator_class.to_owned(),
        grid_resource: format!("data/{target_modid}/legacy_grid/{grid_relative}"),
        row_offset,
        column_offset,
        base_y,
        chunk_center_offset,
        pieces,
    })
}

pub fn scan_legacy_grid_generators(
    roots: &[PathBuf],
    index: &CompiledRegistryIndex,
    dimensions: &[crate::legacy_dimension::LegacyDimension],
    source_modid: &str,
    target_modid: &str,
) -> Vec<LegacyGridPlan> {
    let mut plans = Vec::new();
    let classes = dimensions.iter().filter_map(|d| d.chunk_generator.clone()).collect::<BTreeSet<_>>();
    for class_name in classes {
        let mut sources = Vec::new();
        for root in roots {
            for entry in WalkDir::new(root).follow_links(false).into_iter().filter_map(|e| e.ok()) {
                if !entry.file_type().is_file()
                    || !entry.path().extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("java")) {
                    continue;
                }
                if entry.path().file_stem().and_then(|n| n.to_str()).is_some_and(|name| name.eq_ignore_ascii_case(&class_name)) {
                    sources.push(entry.into_path());
                }
            }
        }
        sources.sort();
        let mut found = false;
        for path in sources {
            let Ok(source) = fs::read_to_string(&path) else { continue };
            if let Some(plan) = parse_grid_generator_source(&source, &class_name, roots, source_modid, target_modid) {
                plans.push(plan);
                found = true;
                break;
            }
        }
        if !found {
            // Compiled-only mods: interpret the generator's bytecode instead.
            if let Some(plan) = crate::legacy_grid_bytecode::plan_from_bytecode(index, &class_name, roots, source_modid, target_modid) {
                plans.push(plan);
            }
        }
    }
    plans.sort_by(|a, b| a.generator_class.cmp(&b.generator_class));
    plans
}

pub fn write_legacy_grid_generator_java(output_root: &Path, package: &str, mod_id: &str) -> Result<Vec<String>> {
    let worldgen_dir = output_root.join("src/main/java").join(package.replace('.', "/")).join("worldgen");
    fs::create_dir_all(&worldgen_dir)?;
    let path = worldgen_dir.join("LegacyGridChunkGenerator.java");
    fs::write(&path, generate_legacy_grid_generator_java(package, mod_id))
        .with_context(|| format!("writing {}", path.display()))?;

    let entrypoint = output_root.join("src/main/java").join(package.replace('.', "/")).join("NeoForgeMod.java");
    let mut entry_source = fs::read_to_string(&entrypoint)
        .with_context(|| format!("reading {}", entrypoint.display()))?;
    let import = format!("import {package}.worldgen.LegacyGridChunkGenerator;\n");
    if !entry_source.contains(&import) {
        let marker = format!("package {package};\n");
        entry_source = entry_source.replacen(&marker, &format!("{marker}\n{import}"), 1);
    }
    let ctor_marker = "public NeoForgeMod(IEventBus modEventBus) {";
    if !entry_source.contains("LegacyGridChunkGenerator.register(modEventBus);") {
        entry_source = entry_source.replacen(ctor_marker,
            &format!("{ctor_marker}\n        LegacyGridChunkGenerator.register(modEventBus);"), 1);
    }
    fs::write(&entrypoint, entry_source)?;
    Ok(vec![
        format!("src/main/java/{}/worldgen/LegacyGridChunkGenerator.java", package.replace('.', "/")),
        format!("src/main/java/{}/NeoForgeMod.java", package.replace('.', "/")),
    ])
}

fn generate_legacy_grid_generator_java(package: &str, mod_id: &str) -> String {
    format!(r#"package {package}.worldgen;

import com.mojang.serialization.Codec;
import com.mojang.serialization.MapCodec;
import com.mojang.serialization.codecs.RecordCodecBuilder;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Vec3i;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.util.RandomSource;
import net.minecraft.world.level.LevelHeightAccessor;
import net.minecraft.world.level.WorldGenLevel;
import net.minecraft.world.level.NoiseColumn;
import net.minecraft.world.level.biome.BiomeGenerationSettings;
import net.minecraft.world.level.biome.BiomeSource;
import net.minecraft.world.level.biome.BiomeManager;
import net.minecraft.world.level.block.Blocks;
import net.minecraft.world.level.block.Rotation;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.chunk.ChunkAccess;
import net.minecraft.world.level.chunk.ChunkGenerator;
import net.minecraft.world.level.ChunkPos;
import net.minecraft.world.level.levelgen.GenerationStep;
import net.minecraft.world.level.levelgen.Heightmap;
import net.minecraft.world.level.levelgen.structure.BoundingBox;
import net.minecraft.world.level.levelgen.RandomState;
import net.minecraft.world.level.levelgen.blending.Blender;
import net.minecraft.world.level.StructureManager;
import net.minecraft.world.level.levelgen.structure.templatesystem.StructurePlaceSettings;
import net.minecraft.world.level.levelgen.structure.templatesystem.StructureTemplate;
import net.minecraft.world.level.levelgen.structure.templatesystem.StructureTemplateManager;
import net.minecraft.server.level.WorldGenRegion;
import net.neoforged.bus.api.IEventBus;
import net.neoforged.neoforge.registries.RegisterEvent;

import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStream;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.Optional;
import java.util.concurrent.CompletableFuture;

public final class LegacyGridChunkGenerator extends ChunkGenerator {{
    public record PlacementSpec(List<String> templates, int yOffset, int xOffsetMax, int zOffsetMax, int rotation) {{
        static final Codec<PlacementSpec> CODEC = RecordCodecBuilder.create(instance -> instance.group(
            Codec.STRING.listOf().fieldOf("templates").forGetter(PlacementSpec::templates),
            Codec.INT.optionalFieldOf("y_offset", 0).forGetter(PlacementSpec::yOffset),
            Codec.INT.optionalFieldOf("x_offset_max", 0).forGetter(PlacementSpec::xOffsetMax),
            Codec.INT.optionalFieldOf("z_offset_max", 0).forGetter(PlacementSpec::zOffsetMax),
            Codec.INT.optionalFieldOf("rotation", -99).forGetter(PlacementSpec::rotation)
        ).apply(instance, PlacementSpec::new));
    }}

    public record CellSpec(List<List<PlacementSpec>> alternatives) {{
        static final Codec<CellSpec> CODEC = RecordCodecBuilder.create(instance -> instance.group(
            PlacementSpec.CODEC.listOf().listOf().fieldOf("alternatives").forGetter(CellSpec::alternatives)
        ).apply(instance, CellSpec::new));
    }}

    public record FixedSpec(String template, int x, int y, int z, int rotation) {{
        static final Codec<FixedSpec> CODEC = RecordCodecBuilder.create(instance -> instance.group(
            Codec.STRING.fieldOf("template").forGetter(FixedSpec::template),
            Codec.INT.fieldOf("x").forGetter(FixedSpec::x),
            Codec.INT.fieldOf("y").forGetter(FixedSpec::y),
            Codec.INT.fieldOf("z").forGetter(FixedSpec::z),
            Codec.INT.optionalFieldOf("rotation", 0).forGetter(FixedSpec::rotation)
        ).apply(instance, FixedSpec::new));
    }}

    public static final MapCodec<LegacyGridChunkGenerator> CODEC = RecordCodecBuilder.mapCodec(instance -> instance.group(
        BiomeSource.CODEC.fieldOf("biome_source").forGetter(LegacyGridChunkGenerator::getBiomeSource),
        Codec.STRING.optionalFieldOf("grid", "").forGetter(generator -> generator.gridResource),
        Codec.INT.optionalFieldOf("row_offset", 0).forGetter(generator -> generator.rowOffset),
        Codec.INT.optionalFieldOf("column_offset", 0).forGetter(generator -> generator.columnOffset),
        Codec.INT.optionalFieldOf("base_y", 0).forGetter(generator -> generator.baseY),
        Codec.INT.optionalFieldOf("chunk_center_offset", 8).forGetter(generator -> generator.chunkCenterOffset),
        Codec.unboundedMap(Codec.STRING, CellSpec.CODEC).optionalFieldOf("pieces", Map.of()).forGetter(generator -> generator.pieces),
        FixedSpec.CODEC.listOf().optionalFieldOf("placements", List.of()).forGetter(generator -> generator.fixedPlacements)
    ).apply(instance, LegacyGridChunkGenerator::new));

    private final String gridResource;
    private final int rowOffset;
    private final int columnOffset;
    private final int baseY;
    private final int chunkCenterOffset;
    private final Map<String, CellSpec> pieces;
    private final List<FixedSpec> fixedPlacements;
    private volatile List<String[]> cachedGrid;
    private volatile int cachedTemplateSearchRadiusBackward = -1;
    private volatile int cachedTemplateSearchRadiusForward = -1;

    public LegacyGridChunkGenerator(BiomeSource biomeSource, String gridResource, int rowOffset,
            int columnOffset, int baseY, int chunkCenterOffset, Map<String, CellSpec> pieces,
            List<FixedSpec> fixedPlacements) {{
        super(biomeSource, biome -> BiomeGenerationSettings.EMPTY);
        this.gridResource = gridResource;
        this.rowOffset = rowOffset;
        this.columnOffset = columnOffset;
        this.baseY = baseY;
        this.chunkCenterOffset = chunkCenterOffset;
        this.pieces = Map.copyOf(pieces);
        this.fixedPlacements = List.copyOf(fixedPlacements);
    }}

    public static void register(IEventBus modEventBus) {{
        modEventBus.addListener(LegacyGridChunkGenerator::onRegister);
    }}

    private static void onRegister(RegisterEvent event) {{
        event.register(Registries.CHUNK_GENERATOR, helper -> helper.register(
            ResourceLocation.fromNamespaceAndPath("{mod_id}", "legacy_grid"), CODEC));
    }}

    @Override
    protected MapCodec<? extends ChunkGenerator> codec() {{
        return CODEC;
    }}

    @Override
    public CompletableFuture<ChunkAccess> fillFromNoise(Blender blender, RandomState randomState,
            StructureManager structureManager, ChunkAccess chunk) {{
        return CompletableFuture.completedFuture(chunk);
    }}

    @Override
    public void buildSurface(WorldGenRegion level, StructureManager structureManager,
            RandomState random, ChunkAccess chunk) {{}}

    @Override
    public void applyCarvers(WorldGenRegion level, long seed, RandomState random,
            BiomeManager biomeManager, StructureManager structureManager, ChunkAccess chunk,
            GenerationStep.Carving step) {{}}

    @Override
    public void spawnOriginalMobs(WorldGenRegion level) {{}}

    @Override
    public int getGenDepth() {{ return 384; }}

    @Override
    public int getMinY() {{ return -64; }}

    @Override
    public int getSeaLevel() {{ return 0; }}

    @Override
    public int getBaseHeight(int x, int z, Heightmap.Types type, LevelHeightAccessor level, RandomState random) {{
        return level.getMinBuildHeight();
    }}

    @Override
    public NoiseColumn getBaseColumn(int x, int z, LevelHeightAccessor height, RandomState random) {{
        BlockState[] states = new BlockState[height.getHeight()];
        java.util.Arrays.fill(states, Blocks.AIR.defaultBlockState());
        return new NoiseColumn(height.getMinBuildHeight(), states);
    }}

    @Override
    public void addDebugScreenInfo(List<String> info, RandomState random, BlockPos pos) {{
        info.add("Legacy grid resource: " + this.gridResource);
        info.add("Recovered grid piece mappings: " + this.pieces.size());
    }}

    @Override
    public void applyBiomeDecoration(WorldGenLevel level, ChunkAccess chunk, StructureManager structureManager) {{
        ChunkPos targetChunkPos = chunk.getPos();
        BoundingBox chunkBounds = new BoundingBox(
            targetChunkPos.getMinBlockX(), level.getMinBuildHeight(), targetChunkPos.getMinBlockZ(),
            targetChunkPos.getMaxBlockX(), level.getMaxBuildHeight() - 1, targetChunkPos.getMaxBlockZ());
        StructureTemplateManager manager = level.getLevel().getStructureManager();
        this.cacheTemplateSearchRadii(manager);
        int searchRadiusBackward = this.cachedTemplateSearchRadiusBackward;
        int searchRadiusForward = this.cachedTemplateSearchRadiusForward;

        // A cell owns its template origin, but a template may cover neighboring chunks.
        // Revisit nearby cell origins for each chunk and clip placement to this chunk so
        // every segment is emitted by the chunk that owns it.
        for (int anchorChunkX = targetChunkPos.x - searchRadiusBackward;
                anchorChunkX <= targetChunkPos.x + searchRadiusForward; anchorChunkX++) {{
            for (int anchorChunkZ = targetChunkPos.z - searchRadiusBackward;
                    anchorChunkZ <= targetChunkPos.z + searchRadiusForward; anchorChunkZ++) {{
                this.placeAnchorCell(level, manager, chunkBounds, anchorChunkX, anchorChunkZ);
            }}
        }}
        for (FixedSpec spec : this.fixedPlacements) {{
            this.placeFixed(level, manager, chunkBounds, spec);
        }}
    }}

    private void placeFixed(WorldGenLevel level, StructureTemplateManager manager, BoundingBox chunkBounds, FixedSpec spec) {{
        ResourceLocation templateId = ResourceLocation.tryParse(spec.template());
        if (templateId == null) return;
        Optional<StructureTemplate> templateOptional = manager.get(templateId);
        if (templateOptional.isEmpty()) {{
            this.warnOnce("fixed:" + spec.template(), "Structure template '" + spec.template() + "' failed to load (missing file or datafixer error)");
            return;
        }}
        StructureTemplate template = templateOptional.get();
        Rotation rotation = switch (spec.rotation()) {{
            case -1 -> Rotation.COUNTERCLOCKWISE_90;
            case 1 -> Rotation.CLOCKWISE_90;
            case 2 -> Rotation.CLOCKWISE_180;
            default -> Rotation.NONE;
        }};
        BlockPos position = rotatedOrigin(new BlockPos(spec.x(), spec.y(), spec.z()), template.getSize(), rotation);
        StructurePlaceSettings settings = new StructurePlaceSettings()
            .setRotation(rotation); // pivot stays at the template-local origin, like 1.12's Template
        if (!template.getBoundingBox(settings, position).intersects(chunkBounds)) return;
        settings.setBoundingBox(chunkBounds);
        RandomSource random = RandomSource.create(level.getSeed() ^ ((long) spec.x() * 341873128712L) ^ ((long) spec.z() * 132897987541L));
        template.placeInWorld(level, position, position, settings, random, 2);
    }}

    private void cacheTemplateSearchRadii(StructureTemplateManager manager) {{
        if (this.cachedTemplateSearchRadiusBackward >= 0 && this.cachedTemplateSearchRadiusForward >= 0) return;
        synchronized (this) {{
            if (this.cachedTemplateSearchRadiusBackward >= 0 && this.cachedTemplateSearchRadiusForward >= 0) return;
            int maxReach = this.chunkCenterOffset;
            for (CellSpec cellSpec : this.pieces.values()) {{
                for (List<PlacementSpec> alternative : cellSpec.alternatives()) {{
                    for (PlacementSpec placement : alternative) {{
                        int maxOffset = Math.max(placement.xOffsetMax(), placement.zOffsetMax());
                        for (String templateName : placement.templates()) {{
                            ResourceLocation templateId = ResourceLocation.tryParse(templateName);
                            if (templateId == null) continue;
                            Optional<StructureTemplate> template = manager.get(templateId);
                            if (template.isEmpty()) continue;
                            Vec3i size = template.get().getSize();
                            int maxDimension = Math.max(size.getX(), size.getZ());
                            int reach = this.chunkCenterOffset
                                + Math.max(0, maxOffset - 1)
                                + Math.max(0, maxDimension - 1);
                            maxReach = Math.max(maxReach, reach);
                        }}
                    }}
                }}
            }}
            this.cachedTemplateSearchRadiusBackward = Math.max(0, maxReach / 16);
            this.cachedTemplateSearchRadiusForward = Math.max(0, (-this.chunkCenterOffset + 15) / 16);
        }}
    }}

    private void placeAnchorCell(WorldGenLevel level, StructureTemplateManager manager,
            BoundingBox chunkBounds, int anchorChunkX, int anchorChunkZ) {{
        String cell = this.cellAt(anchorChunkX, anchorChunkZ);
        if (cell == null || cell.isBlank()) return;
        String[] fields = cell.trim().split(":", -1);
        if (fields.length == 0) return;
        CellSpec cellSpec = this.pieces.get(fields[0].trim());
        if (cellSpec == null || cellSpec.alternatives().isEmpty()) {{
            this.warnOnce("piece:" + fields[0].trim(), "No recovered piece for grid cell '" + cell.trim() + "' at chunk " + anchorChunkX + "," + anchorChunkZ);
            return;
        }}

        long seed = level.getLevel().getSeed()
            ^ ((long)anchorChunkX * 341873128712L)
            ^ ((long)anchorChunkZ * 132897987541L);
        RandomSource random = RandomSource.create(seed);
        int cellRotation = parseInt(fields, 1, 0);
        int cellYOffset = parseInt(fields, 2, 0);
        List<PlacementSpec> alternative = cellSpec.alternatives().get(random.nextInt(cellSpec.alternatives().size()));

        for (PlacementSpec placement : alternative) {{
            if (placement.templates().isEmpty()) continue;
            String templateName = placement.templates().get(random.nextInt(placement.templates().size()));
            ResourceLocation templateId = ResourceLocation.tryParse(templateName);
            if (templateId == null) {{
                this.warnOnce("id:" + templateName, "Invalid structure template id '" + templateName + "' for grid cell '" + cell.trim() + "'");
                continue;
            }}
            Optional<StructureTemplate> templateOptional = manager.get(templateId);
            if (templateOptional.isEmpty()) {{
                this.warnOnce("tpl:" + templateName, "Structure template '" + templateName + "' failed to load (missing file or datafixer error) for grid cell '" + cell.trim() + "' at chunk " + anchorChunkX + "," + anchorChunkZ);
                continue;
            }}
            StructureTemplate template = templateOptional.get();

            int rotationCode = placement.rotation() == -99 ? cellRotation : placement.rotation();
            Rotation rotation = rotationFromCode(rotationCode, random);
            int xOffset = placement.xOffsetMax() > 0 ? random.nextInt(placement.xOffsetMax()) : 0;
            int zOffset = placement.zOffsetMax() > 0 ? random.nextInt(placement.zOffsetMax()) : 0;
            int x = anchorChunkX * 16 + this.chunkCenterOffset + xOffset;
            int z = anchorChunkZ * 16 + this.chunkCenterOffset + zOffset;
            int y = this.baseY + cellYOffset + placement.yOffset();
            BlockPos position = rotatedOrigin(new BlockPos(x, y, z), template.getSize(), rotation);
            StructurePlaceSettings settings = new StructurePlaceSettings()
                .setRotation(rotation); // pivot stays at the template-local origin, like 1.12's Template
            RandomSource placementRandom = RandomSource.create(random.nextLong());
            BoundingBox templateBounds = template.getBoundingBox(settings, position);
            if (!templateBounds.intersects(chunkBounds)) continue;
            settings.setBoundingBox(chunkBounds);
            template.placeInWorld(level, position, position, settings, placementRandom, 2);
        }}
    }}

    private final java.util.Set<String> warned = java.util.concurrent.ConcurrentHashMap.newKeySet();

    private void warnOnce(String key, String message) {{
        if (this.warned.add(key)) System.err.println("[Modport] " + message);
    }}

    private static int parseInt(String[] fields, int index, int fallback) {{
        if (index >= fields.length) return fallback;
        try {{ return Integer.parseInt(fields[index].trim()); }}
        catch (NumberFormatException ignored) {{ return fallback; }}
    }}

    private static Rotation rotationFromCode(int code, RandomSource random) {{
        return switch (code) {{
            case -1 -> Rotation.COUNTERCLOCKWISE_90;
            case 1 -> Rotation.CLOCKWISE_90;
            case 2 -> Rotation.CLOCKWISE_180;
            case 7 -> random.nextBoolean() ? Rotation.CLOCKWISE_90 : Rotation.COUNTERCLOCKWISE_90;
            case 8 -> random.nextBoolean() ? Rotation.NONE : Rotation.CLOCKWISE_180;
            case 9 -> switch (random.nextInt(4)) {{
                case 0 -> Rotation.COUNTERCLOCKWISE_90;
                case 1 -> Rotation.NONE;
                case 2 -> Rotation.CLOCKWISE_90;
                default -> Rotation.CLOCKWISE_180;
            }};
            default -> Rotation.NONE;
        }};
    }}

    private static BlockPos rotatedOrigin(BlockPos position, Vec3i size, Rotation rotation) {{
        return switch (rotation) {{
            case CLOCKWISE_90 -> position.offset(size.getZ() - 1, 0, 0);
            case CLOCKWISE_180 -> position.offset(size.getX() - 1, 0, size.getZ() - 1);
            case COUNTERCLOCKWISE_90 -> position.offset(0, 0, size.getX() - 1);
            default -> position;
        }};
    }}

    private String cellAt(int chunkX, int chunkZ) {{
        if (this.gridResource.isEmpty()) return null;
        List<String[]> grid = this.loadGrid();
        int row = grid.size() - 1 - chunkX + this.rowOffset;
        int column = chunkZ + this.columnOffset;
        if (row < 0 || row >= grid.size()) return null;
        String[] cells = grid.get(row);
        if (column < 0 || column >= cells.length) return null;
        return cells[column];
    }}

    private List<String[]> loadGrid() {{
        List<String[]> current = this.cachedGrid;
        if (current != null) return current;
        synchronized (this) {{
            if (this.cachedGrid != null) return this.cachedGrid;
            List<String[]> rows = new ArrayList<>();
            try (InputStream stream = LegacyGridChunkGenerator.class.getClassLoader().getResourceAsStream(this.gridResource)) {{
                if (stream == null) {{
                    System.err.println("[Modport] Missing legacy grid resource: " + this.gridResource);
                }} else {{
                    try (BufferedReader reader = new BufferedReader(new InputStreamReader(stream, StandardCharsets.UTF_8))) {{
                        String line;
                        while ((line = reader.readLine()) != null) rows.add(line.split(",", -1));
                    }}
                }}
            }} catch (IOException error) {{
                System.err.println("[Modport] Could not read legacy grid " + this.gridResource + ": " + error.getMessage());
            }}
            this.cachedGrid = List.copyOf(rows);
            return this.cachedGrid;
        }}
    }}
}}
"#)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn synthetic_generator() -> &'static str {
        r#"
        class ExampleGridGenerator {
            private GridParse grid = new GridParse("rooms.csv");
            private final Random rand = new Random();
            public void generateStructures(int chunkX, int chunkZ) {
                GridNode node = grid.getNodeAtLocation(chunkX, chunkZ, -3, 12);
                int posX = chunkX * 16 + 8;
                int posZ = chunkZ * 16 + 8;
                new WorldGenStructure(typeToStructureName(node.getPieceType())).generate(world, rand,
                    new BlockPos(posX, 64 + node.getHeightDiff(), posZ));
            }
            private String typeToStructureName(String pieceType) {
                switch (0) {
                    case 0: return this.roomPieces(pieceType);
                    default: return "";
                }
            }
            private String roomPieces(String pieceType) {
                switch (pieceType) {
                    case "entry": return "rooms/entry";
                    case "hall": return randomHall();
                    default: return "";
                }
            }
            private String randomHall() {
                int variant = this.rand.nextInt(3);
                ++variant;
                return "rooms/hall" + variant;
            }
            public Chunk generateChunk(int x, int z) {
                ChunkPrimer primer = new ChunkPrimer();
                return new Chunk(world, primer, x, z);
            }
        }
        "#
    }

    #[test]
    fn extracts_void_grid_layout_and_source_driven_piece_variants() {
        let plan = parse_grid_generator_source(synthetic_generator(), "ExampleGridGenerator",
            &[], "example", "ported").unwrap();
        assert_eq!(plan.grid_resource, "data/ported/legacy_grid/predefined/rooms.csv");
        assert_eq!(plan.row_offset, -3);
        assert_eq!(plan.column_offset, 12);
        assert_eq!(plan.base_y, 64);
        assert_eq!(plan.chunk_center_offset, 8);
        assert_eq!(plan.pieces["0entry"].alternatives[0][0].templates, vec!["rooms/entry"]);
        assert_eq!(plan.pieces["0hall"].alternatives[0][0].templates,
            vec!["rooms/hall1", "rooms/hall2", "rooms/hall3"]);
    }

    #[test]
    fn parses_random_piece_templates_using_the_helper_index_convention() {
        let source = r#"
        class RandomPieceGridGenerator {
            private GridParse grid = new GridParse("rooms.csv");
            public void generateStructures(int chunkX, int chunkZ) {
                GridNode node = grid.getNodeAtLocation(chunkX, chunkZ, 0, 0);
                new WorldGenStructure(typeToStructureName(node.getPieceType())).generate(world, random,
                    new BlockPos(chunkX * 16 + 8, 64 + node.getHeightDiff(), chunkZ * 16 + 8));
            }
            private String typeToStructureName(String pieceType) {
                switch (0) {
                    case 0: return this.pieces(pieceType);
                    default: return "";
                }
            }
            private String pieces(String pieceType) {
                switch (pieceType) {
                    case "hall": return this.randomPiece("rooms", "hall", 3);
                    case "paired": return this.randomPiece("rooms", "lower", 2) + ",upper";
                    default: return "";
                }
            }
            private String extraStructureDetail(String marker) {
                switch (marker) {
                    case "upper": return this.randomPiece("rooms", "upper", 2) + ",12,1,1,0";
                    default: return "";
                }
            }
            private String randomPiece(String folder, String name, int count) {
                int pick = this.rand.nextInt(count);
                return folder + "/" + name + pick;
            }
            public Chunk generateChunk(int x, int z) {
                ChunkPrimer primer = new ChunkPrimer();
                return new Chunk(world, primer, x, z);
            }
        }
        "#;

        let plan = parse_grid_generator_source(source, "RandomPieceGridGenerator",
            &[], "example", "ported").unwrap();
        assert_eq!(plan.pieces["0hall"].alternatives[0][0].templates,
            vec!["rooms/hall0", "rooms/hall1", "rooms/hall2"]);

        let paired = &plan.pieces["0paired"].alternatives[0];
        assert_eq!(paired[0].templates, vec!["rooms/lower0", "rooms/lower1"]);
        assert_eq!(paired[1].templates, vec!["rooms/upper0", "rooms/upper1"]);
        assert_eq!(paired[1].y_offset, 12);
    }

    #[test]
    fn preserves_one_based_random_piece_helpers_when_the_source_increments() {
        let source = r#"
        class OneBasedGridGenerator {
            private String randomPiece(String folder, String name, int count) {
                int pick = this.rand.nextInt(count);
                ++pick;
                return folder + "/" + name + pick;
            }
        }
        "#;
        assert_eq!(direct_random_piece(source, r#"this.randomPiece("rooms", "hall", 3)"#).unwrap(),
            vec!["rooms/hall1", "rooms/hall2", "rooms/hall3"]);
    }

    #[test]
    fn extracts_literal_paired_template_markers_and_secondary_offsets() {
        let source = r#"
        class PairGridGenerator {
            private GridParse grid = new GridParse("rooms.csv");
            public void generateStructures(int chunkX, int chunkZ) {
                GridNode node = grid.getNodeAtLocation(chunkX, chunkZ, -3, 12);
                new WorldGenStructure(typeToStructureName(node.getPieceType())).generate(world, random,
                    new BlockPos(chunkX * 16 + 8, 64 + node.getHeightDiff(), chunkZ * 16 + 8));
            }
            private String typeToStructureName(String pieceType) {
                switch (3) { case 3: return this.galaxyPieces(pieceType); default: return ""; }
            }
            private String galaxyPieces(String pieceType) {
                switch (pieceType) {
                    case "galaxy3": return "galaxy/lower3,galaxy3";
                    default: return "";
                }
            }
            private String extraStructureDetail(String name) {
                switch (name) {
                    case "galaxy3": return "galaxy/upper3,19,1,1,0";
                    default: return "";
                }
            }
            public Chunk generateChunk(int x, int z) {
                ChunkPrimer primer = new ChunkPrimer();
                return new Chunk(world, primer, x, z);
            }
        }
        "#;
        let plan = parse_grid_generator_source(source, "PairGridGenerator", &[], "example", "ported").unwrap();
        let placements = &plan.pieces["3galaxy3"].alternatives[0];
        assert_eq!(placements.len(), 2);
        assert_eq!(placements[0].templates, vec!["galaxy/lower3"]);
        assert_eq!(placements[1].templates, vec!["galaxy/upper3"]);
        assert_eq!(placements[1].y_offset, 19);
        assert_eq!(placements[1].rotation, 0);
    }

    #[test]
    fn preserves_fallthrough_switch_labels() {
        let source = r#"
        class Example {
            private String rooms(String pieceType) {
                switch (pieceType) {
                    case "hall_a":
                    case "hall_b":
                        return "rooms/hall";
                    default:
                        return "";
                }
            }
        }
        "#;
        let body = java_method_body(source, "rooms").unwrap();
        let cases = switch_cases(body);
        assert_eq!(cases.len(), 2);
        assert_eq!(cases[0].0, "hall_a");
        assert_eq!(cases[1].0, "hall_b");
        assert_eq!(cases[0].1, vec!["\"rooms/hall\""]);
        assert_eq!(cases[1].1, vec!["\"rooms/hall\""]);
    }

    #[test]
    fn rejects_grid_generator_that_also_places_terrain_blocks() {
        let source = synthetic_generator().replace(
            "ChunkPrimer primer = new ChunkPrimer();",
            "ChunkPrimer primer = new ChunkPrimer(); primer.setBlockState(0, 0, 0, Blocks.STONE);"
        );
        assert!(parse_grid_generator_source(&source, "ExampleGridGenerator", &[], "example", "ported").is_none());
    }

    #[test]
    fn emits_registered_native_void_generator_and_template_placement() {
        let source = generate_legacy_grid_generator_java("com.example", "example");
        assert!(source.contains("event.register(Registries.CHUNK_GENERATOR"));
        assert!(source.contains("new NoiseColumn(height.getMinBuildHeight(), states)"));
        assert!(source.contains("manager.get(templateId)"));
        assert!(source.contains("getNodeAtLocation") == false);
        assert!(source.contains("341873128712L"));
    }
    #[test]
    fn emits_chunk_clipped_template_placement_for_neighboring_grid_cells() {
        let source = generate_legacy_grid_generator_java("com.example", "example");
        assert!(source.contains("private void cacheTemplateSearchRadii(StructureTemplateManager manager)"));
        assert!(source.contains("cachedTemplateSearchRadiusBackward"));
        assert!(source.contains("cachedTemplateSearchRadiusForward"));
        assert!(source.contains("this.cellAt(anchorChunkX, anchorChunkZ)"));
        assert!(source.contains("template.getBoundingBox(settings, position)"));
        assert!(!source.contains("setRotationPivot"), "a world-space pivot displaces rotated templates");
        assert!(source.contains("templateBounds.intersects(chunkBounds)"));
        assert!(source.contains("settings.setBoundingBox(chunkBounds)"));
        assert!(source.contains("RandomSource placementRandom = RandomSource.create(random.nextLong())"));
        assert!(source.contains("settings, placementRandom, 2"));
    }

    #[test]
    fn keeps_empty_csv_columns_and_original_grid_coordinates() {
        let source = generate_legacy_grid_generator_java("com.example", "example");
        assert!(source.contains("line.split(\",\", -1)"));
        assert!(source.contains("grid.size() - 1 - chunkX + this.rowOffset"));
        assert!(source.contains("chunkZ + this.columnOffset"));
    }

    #[test]
    fn registers_the_custom_codec_under_the_target_modid() {
        let temp = tempfile::tempdir().unwrap();
        let entrypoint = temp.path().join("src/main/java/com/example/NeoForgeMod.java");
        std::fs::create_dir_all(entrypoint.parent().unwrap()).unwrap();
        std::fs::write(&entrypoint,
            "package com.example;\npublic class NeoForgeMod {\n    public NeoForgeMod(IEventBus modEventBus) {\n    }\n}\n"
        ).unwrap();
        let generated = write_legacy_grid_generator_java(temp.path(), "com.example", "port_target").unwrap();
        assert_eq!(generated.len(), 2);
        let java = std::fs::read_to_string(temp.path().join(
            "src/main/java/com/example/worldgen/LegacyGridChunkGenerator.java"
        )).unwrap();
        assert!(java.contains("fromNamespaceAndPath(\"port_target\", \"legacy_grid\")"));
        let entrypoint = std::fs::read_to_string(entrypoint).unwrap();
        assert!(entrypoint.contains("import com.example.worldgen.LegacyGridChunkGenerator;"));
        assert!(entrypoint.contains("LegacyGridChunkGenerator.register(modEventBus);"));
    }

}
