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

use crate::discovery::compiled_registry::CompiledRegistryIndex;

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
pub struct LegacyCartographerRoomPair {
    pub top: Vec<String>,
    pub bottom: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LegacyCartographerPlan {
    pub generator_class: String,
    pub top_y: i32,
    pub bottom_y: i32,
    pub tele_rooms: Vec<String>,
    pub gate_rooms: Vec<String>,
    pub connector_rooms: Vec<String>,
    pub cross_rooms: Vec<String>,
    pub game_rooms: Vec<String>,
    pub portal_rooms: Vec<String>,
    pub stairs: Vec<LegacyCartographerRoomPair>,
    pub two_level: Vec<LegacyCartographerRoomPair>,
    pub fixed_placements: Vec<crate::source::forge::common::worldgen::fixed_placements::FixedPlacement>,
}


#[derive(Debug, Clone, PartialEq)]
pub struct LegacyRandomTemplatePlacement {
    pub templates: Vec<String>,
    pub chunk_x: i32,
    pub chunk_z: i32,
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub rotation: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LegacyRandomTemplatePlan {
    pub generator_class: String,
    pub placements: Vec<LegacyRandomTemplatePlacement>,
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
    let signature = crate::parsing::regex_cache::cached_regex(&format!(r"\b{}\s*\([^;{{}}]*\)\s*\{{", regex::escape(method_name))).ok()?;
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
    let case_re = crate::parsing::regex_cache::cached_regex(r#"case\s+"([^"]+)"\s*:"#).unwrap();
    let return_re = crate::parsing::regex_cache::cached_regex(r"return\s+(.+?);").unwrap();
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
    let method_re = crate::parsing::regex_cache::cached_regex(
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
    let area_re = crate::parsing::regex_cache::cached_regex(r"case\s+(-?\d+)\s*:\s*return\s+(?:this\.)?(\w+)\s*\(\s*pieceType\s*\)").unwrap();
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
    let assignment = crate::parsing::regex_cache::cached_regex(
        r"(?:int|long)\s+([A-Za-z_$][\w$]*)\s*=\s*(?:this\.)?rand\.nextInt\s*\("
    ).unwrap();
    if let Some(variable) = assignment.captures(body).and_then(|capture| capture.get(1)) {
        let name = regex::escape(variable.as_str());
        let increment = crate::parsing::regex_cache::cached_regex(&format!(
            r"(?:\+\+\s*{name}\b|\b{name}\s*\+\+|\b{name}\s*\+=\s*1\b|\b{name}\s*=\s*(?:{name}\s*\+\s*1|1\s*\+\s*{name}))"
        )).unwrap();
        if increment.is_match(body) { return 1; }
    }
    let inline_increment = crate::parsing::regex_cache::cached_regex(
        r"(?:this\.)?rand\.nextInt\s*\([^)]*\)\s*\+\s*1\b"
    ).unwrap();
    if inline_increment.is_match(body) { 1 } else { 0 }
}

fn direct_random_piece(source: &str, expression: &str) -> Option<Vec<String>> {
    let call = crate::parsing::regex_cache::cached_regex(r#"randomPiece\s*\(\s*"([^"]+)"\s*,\s*"([^"]+)"\s*,\s*(\d+)\s*\)"#).unwrap();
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
    let call_re = crate::parsing::regex_cache::cached_regex(r"(?:this\.)?([A-Za-z_$][A-Za-z0-9_$]*)\s*\(\s*\)").unwrap();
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
    let random_piece_re = crate::parsing::regex_cache::cached_regex(r#"randomPiece\s*\(\s*"([^"]+)"\s*,\s*"([^"]+)"\s*,\s*(\d+)\s*\)"#).unwrap();
    for capture in random_piece_re.captures_iter(body) {
        if let Some(call) = capture.get(0) {
            if let Some(templates) = direct_random_piece(source, call.as_str()) {
                output.extend(templates);
            }
        }
    }
    let return_re = crate::parsing::regex_cache::cached_regex(r"return\s+(.+?);").unwrap();
    let dynamic_re = crate::parsing::regex_cache::cached_regex(r#"^"([^"]*)"\s*\+\s*([A-Za-z_$][A-Za-z0-9_$]*)$"#).unwrap();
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
            let count_re = crate::parsing::regex_cache::cached_regex(&format!(r"(?:int|long)\s+{}\s*=\s*this\.rand\.nextInt\s*\(\s*(\d+)\s*\)", regex::escape(variable))).unwrap();
            let increment_re = crate::parsing::regex_cache::cached_regex(&format!(r"(?:\+\+{}|{}\+\+|{}\s*\+=\s*1)", regex::escape(variable), regex::escape(variable), regex::escape(variable))).unwrap();
            if let Some(range) = count_re.captures(body).and_then(|c| c.get(1)).and_then(|v| v.as_str().parse::<usize>().ok()) {
                let start = if increment_re.is_match(body) { 1 } else { 0 };
                for number in start..(start + range.min(512)) { output.push(format!("{prefix}{number}")); }
            } else {
                output.push(prefix);
            }
            continue;
        }
        if let Some(values) = direct_random_piece(source, expression) { output.extend(values); continue; }
        let call_re = crate::parsing::regex_cache::cached_regex(r"(?:this\.)?([A-Za-z_$][A-Za-z0-9_$]*)\s*\(\s*\)").unwrap();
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
    let literal = crate::parsing::regex_cache::cached_regex(r#"^"([^"]+),(-?\d+),(-?\d+),(-?\d+),(-?\d+)"$"#).unwrap();
    let suffix = crate::parsing::regex_cache::cached_regex(r#"^(.+?)\s*\+\s*",(-?\d+),(-?\d+),(-?\d+),(-?\d+)"$"#).unwrap();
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
    let marker_re = crate::parsing::regex_cache::cached_regex(r#"^(.+?)\s*\+\s*",([^"]+)"$"#).unwrap();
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
    let grid_file_re = crate::parsing::regex_cache::cached_regex(r#"new\s+(?:[A-Za-z_$][A-Za-z0-9_$.]*\.)?(?:GridParse|GridParser|GridReader)\s*\(\s*"([^"]+)"\s*\)"#).ok()?;
    let grid_file = grid_file_re.captures(source)?.get(1)?.as_str().to_owned();
    let grid_relative = find_csv_relative_path(roots, source_modid, &grid_file)
        .unwrap_or_else(|| format!("predefined/{grid_file}"));
    let node_re = crate::parsing::regex_cache::cached_regex(r"getNodeAtLocation\s*\([^,]+,\s*[^,]+,\s*(-?\d+)\s*,\s*(-?\d+)\s*\)").ok()?;
    let node = node_re.captures(source)?;
    let row_offset = node[1].parse().ok()?;
    let column_offset = node[2].parse().ok()?;

    let base_y_from_node = crate::parsing::regex_cache::cached_regex(r"int\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*node\.get(?:HeightDiff|HeightOffset)\s*\(\s*\)").ok()?;
    let direct_base_y = crate::parsing::regex_cache::cached_regex(r"new\s+BlockPos\s*\([^,]+,\s*(-?\d+)\s*\+\s*node\.get(?:HeightDiff|HeightOffset)\s*\(\s*\)").ok()?;
    let base_y = if let Some(variable) = base_y_from_node.captures(source).and_then(|c| c.get(1)) {
        let expression = crate::parsing::regex_cache::cached_regex(&format!(r"new\s+BlockPos\s*\(\s*posX\s*,\s*(-?\d+)\s*\+\s*{}\b", regex::escape(variable.as_str()))).ok()?;
        expression.captures(source).and_then(|c| c[1].parse().ok()).unwrap_or(0)
    } else {
        direct_base_y.captures(source).and_then(|c| c[1].parse().ok()).unwrap_or(0)
    };
    let center_re = crate::parsing::regex_cache::cached_regex(r"chunk[XYZ]\s*\*\s*16\s*\+\s*(\d+)").ok()?;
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
    dimensions: &[crate::source::forge::common::dimensions::providers::LegacyDimension],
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
            if let Some(plan) = crate::source::forge::common::worldgen::grid_bytecode::plan_from_bytecode(index, &class_name, roots, source_modid, target_modid) {
                plans.push(plan);
            }
        }
    }
    plans.sort_by(|a, b| a.generator_class.cmp(&b.generator_class));
    plans
}


fn cartographer_method_body<'a>(source: &'a str, method_name: &str) -> Option<&'a str> {
    let signature = crate::parsing::regex_cache::cached_regex(&format!(r"\b{}\s*\([^;{{}}]*\)\s*\{{", regex::escape(method_name))).ok()?;
    let matched = signature.find(source)?;
    let open = matched.end().checked_sub(1)?;
    let bytes = source.as_bytes();
    let mut depth = 0usize;
    let mut in_string = false;
    let mut in_char = false;
    let mut escaped = false;
    let mut index = open;
    while index < bytes.len() {
        let byte = bytes[index];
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

fn cartographer_expand_expression(
    class_source: &str,
    scope_source: &str,
    expression: &str,
    visited: &mut BTreeSet<String>,
) -> Vec<String> {
    let expression = strip_outer_parentheses(expression).trim();
    if expression.starts_with('"') && expression.ends_with('"') && expression.len() >= 2 {
        return vec![expression[1..expression.len() - 1].to_owned()];
    }

    let dynamic = crate::parsing::regex_cache::cached_regex(r#"^"([^"]*)"\s*\+\s*([A-Za-z_$][A-Za-z0-9_$]*)$"#).unwrap();
    if let Some(capture) = dynamic.captures(expression) {
        let prefix = capture[1].to_owned();
        let variable = regex::escape(&capture[2]);
        let declaration = crate::parsing::regex_cache::cached_regex(&format!(
            r"(?:int|long)\s+{}\s*=\s*(?:this\.)?rand\.nextInt\s*\(\s*(\d+)\s*\)\s*(?:\+\s*(\d+))?",
            variable
        )).unwrap();
        let declaration = declaration.captures(scope_source);
        let count = declaration.as_ref().and_then(|c| c[1].parse::<usize>().ok());
        if let Some(count) = count {
            let base = declaration.as_ref().and_then(|c| c.get(2))
                .and_then(|m| m.as_str().parse::<usize>().ok()).unwrap_or(0);
            let increment = crate::parsing::regex_cache::cached_regex(&format!(
                r"(?:\+\+\s*{0}\b|\b{0}\s*\+\+|\b{0}\s*\+=\s*1\b|\b{0}\s*=\s*{0}\s*\+\s*1)",
                variable
            )).unwrap();
            let start = base + usize::from(increment.is_match(scope_source));
            return (start..start + count.min(512)).map(|n| format!("{prefix}{n}")).collect();
        }
        return vec![prefix];
    }

    let call = crate::parsing::regex_cache::cached_regex(r"(?:this\.)?([A-Za-z_$][A-Za-z0-9_$]*)\s*\(\s*\)").unwrap();
    if let Some(capture) = call.captures(expression) {
        let method = capture[1].to_owned();
        if !visited.insert(method.clone()) { return Vec::new(); }
        let values = cartographer_expand_method(class_source, &method, visited);
        visited.remove(&method);
        return values;
    }
    Vec::new()
}

fn cartographer_expand_method(
    source: &str,
    method_name: &str,
    visited: &mut BTreeSet<String>,
) -> Vec<String> {
    let Some(body) = cartographer_method_body(source, method_name) else { return Vec::new() };
    let returns = crate::parsing::regex_cache::cached_regex(r"return\s+(.+?);").unwrap();
    let mut output = Vec::new();
    for capture in returns.captures_iter(body) {
        for value in cartographer_expand_expression(source, body, capture[1].trim(), visited) {
            if !output.contains(&value) { output.push(value); }
        }
    }
    output
}

fn cartographer_room_pairs(source: &str, method_name: &str) -> Vec<LegacyCartographerRoomPair> {
    let Some(body) = cartographer_method_body(source, method_name) else { return Vec::new() };
    let assignment = crate::parsing::regex_cache::cached_regex(
        r"([A-Za-z_$][A-Za-z0-9_$]*)\s*\[\s*([01])\s*\]\s*=\s*(.+?);"
    ).unwrap();
    let mut pending = BTreeMap::<String, Vec<String>>::new();
    let mut output = Vec::new();
    for capture in assignment.captures_iter(body) {
        let array = capture[1].to_owned();
        let index = &capture[2];
        let values = cartographer_expand_expression(source, body, capture[3].trim(), &mut BTreeSet::new());
        if values.is_empty() { continue; }
        if index == "0" {
            pending.insert(array, values);
        } else if let Some(top) = pending.remove(&array) {
            output.push(LegacyCartographerRoomPair { top, bottom: values });
        }
    }
    output
}

fn cartographer_fixed_placements(source: &str) -> Vec<crate::source::forge::common::worldgen::fixed_placements::FixedPlacement> {
    let Some(body) = cartographer_method_body(source, "func_185931_b")
        .or_else(|| cartographer_method_body(source, "populate")) else { return Vec::new() };
    let condition = crate::parsing::regex_cache::cached_regex(
        r"if\s*\(\s*chunkX\s*==\s*(-?\d+)\s*&&\s*chunkZ\s*==\s*(-?\d+)\s*\)\s*\{"
    ).unwrap();
    let placement = crate::parsing::regex_cache::cached_regex(
        r#"new\s+WorldGenStructure\s*\(\s*"([^"]+)"\s*\)\s*\)*\s*\.\s*(?:func_180709_b|generateStructure|generateWithRotation)\s*\([^;]*?new\s+BlockPos\s*\(\s*([^,]+),\s*([^,]+),\s*([^)]+)\)"#
    ).unwrap();
    let number = crate::parsing::regex_cache::cached_regex(r"[+-]?\d+").unwrap();
    let mut output = BTreeSet::new();
    for capture in condition.captures_iter(body) {
        let Some(open) = capture.get(0).map(|m| m.end() - 1) else { continue };
        let bytes = body.as_bytes();
        let mut depth = 0usize;
        let mut close = None;
        for (offset, byte) in bytes.iter().copied().enumerate().skip(open) {
            if byte == b'{' { depth += 1; }
            if byte == b'}' {
                depth = depth.saturating_sub(1);
                if depth == 0 { close = Some(offset); break; }
            }
        }
        let Some(close) = close else { continue };
        let block = &body[open + 1..close];
        let chunk_x = capture[1].parse::<i32>().unwrap_or(0);
        let chunk_z = capture[2].parse::<i32>().unwrap_or(0);
        let resolve_axis = |expression: &str| -> Option<i32> {
            let expanded = expression.replace("posX", &(chunk_x * 16).to_string())
                .replace("posZ", &(chunk_z * 16).to_string())
                .replace('(', "").replace(')', "").replace(' ', "");
            if expanded.is_empty() { return None; }
            Some(number.find_iter(&expanded).filter_map(|m| m.as_str().parse::<i32>().ok()).sum())
        };
        for placement_capture in placement.captures_iter(block) {
            let (Some(x), Some(y), Some(z)) = (
                resolve_axis(&placement_capture[2]),
                resolve_axis(&placement_capture[3]),
                resolve_axis(&placement_capture[4]),
            ) else { continue };
            output.insert(crate::source::forge::common::worldgen::fixed_placements::FixedPlacement {
                template: placement_capture[1].to_owned(),
                x, y, z, rotation: 0,
            });
        }
    }
    output.into_iter().collect()
}

fn parse_cartographer_generator_source(
    source: &str,
    interface_source: &str,
    generator_class: &str,
) -> Option<LegacyCartographerPlan> {
    if !source.contains("ICartographerRealm") || !source.contains("doGeneration(") {
        return None;
    }
    let rooms = |name: &str| cartographer_expand_method(source, name, &mut BTreeSet::new());
    let tele_rooms = rooms("teleRoom");
    let gate_rooms = rooms("gateRoom");
    let connector_rooms = rooms("connectorRoom");
    let cross_rooms = rooms("crossRoom");
    let game_rooms = rooms("gameRoom");
    let portal_rooms = rooms("portalRoom");
    let stairs = cartographer_room_pairs(source, "stairsRoom");
    let two_level = cartographer_room_pairs(source, "twoLevelRoom");
    if tele_rooms.is_empty() || gate_rooms.is_empty() || connector_rooms.is_empty()
        || cross_rooms.is_empty() || game_rooms.is_empty() || portal_rooms.is_empty()
        || stairs.is_empty() || two_level.is_empty() {
        return None;
    }
    let body = cartographer_method_body(interface_source, "doGeneration")?;
    let y_values = crate::parsing::regex_cache::cached_regex(r"new\s+BlockPos\s*\([^,]+,\s*(-?\d+)\s*,").ok()?
        .captures_iter(body).filter_map(|c| c[1].parse::<i32>().ok()).collect::<Vec<_>>();
    if y_values.len() < 2 { return None; }
    Some(LegacyCartographerPlan {
        generator_class: generator_class.to_owned(),
        top_y: y_values[0],
        bottom_y: y_values[1],
        tele_rooms, gate_rooms, connector_rooms, cross_rooms, game_rooms, portal_rooms,
        stairs, two_level,
        fixed_placements: cartographer_fixed_placements(source),
    })
}

pub fn scan_legacy_cartographer_generators(
    roots: &[PathBuf],
    dimensions: &[crate::source::forge::common::dimensions::providers::LegacyDimension],
) -> Vec<LegacyCartographerPlan> {
    let mut output = Vec::new();
    let mut classes = BTreeSet::new();
    for dimension in dimensions {
        let Some(class_name) = dimension.chunk_generator.as_deref() else { continue };
        if !classes.insert(class_name.to_owned()) { continue; }
        let mut generator_paths = Vec::new();
        let mut interface_paths = Vec::new();
        for root in roots {
            for entry in WalkDir::new(root).follow_links(false).into_iter().filter_map(|e| e.ok()) {
                if !entry.file_type().is_file()
                    || !entry.path().extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("java")) {
                    continue;
                }
                let name = entry.path().file_stem().and_then(|n| n.to_str()).unwrap_or_default();
                if name.eq_ignore_ascii_case(class_name) {
                    generator_paths.push(entry.path().to_path_buf());
                } else if name.eq_ignore_ascii_case("ICartographerRealm") {
                    interface_paths.push(entry.path().to_path_buf());
                }
            }
        }
        generator_paths.sort();
        interface_paths.sort();
        let Some(interface_source) = interface_paths.first().and_then(|path| fs::read_to_string(path).ok()) else { continue };
        for path in generator_paths {
            let Ok(source) = fs::read_to_string(path) else { continue };
            if let Some(plan) = parse_cartographer_generator_source(&source, &interface_source, class_name) {
                output.push(plan);
                break;
            }
        }
    }
    output.sort_by(|a, b| a.generator_class.cmp(&b.generator_class));
    output
}


fn source_coordinate_pair(source: &str, helper: &str) -> Option<(i32, i32)> {
    let body = cartographer_method_body(source, helper)?;
    let pair = crate::parsing::regex_cache::cached_regex(r"new\s+ChunkPairing\s*\(\s*(-?\d+)\s*,\s*(-?\d+)\s*\)").ok()?;
    let capture = pair.captures(body)?;
    Some((capture[1].parse().ok()?, capture[2].parse().ok()?))
}

fn source_integer_expression(expression: &str, chunk_x: i32, chunk_z: i32) -> Option<i32> {
    let expanded = expression.replace("chunkX", &chunk_x.to_string())
        .replace("chunkZ", &chunk_z.to_string())
        .replace("posX", &(chunk_x * 16).to_string())
        .replace("posZ", &(chunk_z * 16).to_string())
        .replace('(', "").replace(')', "").replace(' ', "");
    if expanded.is_empty() { return None; }
    let terms = crate::parsing::regex_cache::cached_regex(r"[+-]?\d+").ok()?;
    let mut total = 0i32;
    let mut matched = false;
    for term in terms.find_iter(&expanded) {
        total = total.checked_add(term.as_str().parse::<i32>().ok()?)?;
        matched = true;
    }
    matched.then_some(total)
}

fn source_rotation_code(rotation: Option<&str>) -> i32 {
    match rotation.unwrap_or("NONE") {
        "CLOCKWISE_90" => 1,
        "CLOCKWISE_180" => 3,
        "COUNTERCLOCKWISE_90" => 2,
        _ => 0,
    }
}

fn parse_outpost_random_placements(
    source: &str,
    coordinates: &str,
    generator_class: &str,
) -> Option<LegacyRandomTemplatePlan> {
    let mut placements = Vec::new();
    for (method, coordinate_method, pool_method) in [
        ("generateRedlight", "redlightGenLoc", "randomRedlightGame"),
        ("generateHunters", "huntersGenLoc", "randomHuntersGame"),
    ] {
        let Some((chunk_x, chunk_z)) = source_coordinate_pair(coordinates, coordinate_method) else { continue };
        let Some(pool_body) = cartographer_method_body(source, pool_method) else { continue };
        let mut templates = cartographer_expand_method(source, pool_method, &mut BTreeSet::new());
        if templates.is_empty() {
            let returns = crate::parsing::regex_cache::cached_regex(r#"return\s+"([^"]+)"\s*;"#).ok()?;
            templates = returns.captures_iter(pool_body).map(|c| c[1].to_owned()).collect();
        }
        if templates.is_empty() { continue; }

        let Some(body) = cartographer_method_body(source, method) else { continue };
        let call = crate::parsing::regex_cache::cached_regex(
            r#"new\s+WorldGenStructure\s*\(\s*(?:this\.)?([A-Za-z_$][A-Za-z0-9_$]*)\s*\(\s*\)\s*\)\s*\)*\s*\.\s*(?:func_180709_b|generateWithRotation)\s*\([^;]*?new\s+BlockPos\s*\(\s*([^,]+)\s*,\s*([^,]+)\s*,\s*([^)]+)\)\s*(?:,\s*Rotation\.([A-Z0-9_]+))?"#
        ).ok()?;
        for capture in call.captures_iter(body) {
            if capture.get(1).map(|value| value.as_str()) != Some(pool_method) { continue; }
            let (Some(x), Some(y), Some(z)) = (
                source_integer_expression(&capture[2], chunk_x, chunk_z),
                source_integer_expression(&capture[3], chunk_x, chunk_z),
                source_integer_expression(&capture[4], chunk_x, chunk_z),
            ) else { continue };
            placements.push(LegacyRandomTemplatePlacement {
                templates: templates.clone(),
                chunk_x, chunk_z, x, y, z,
                rotation: source_rotation_code(capture.get(5).map(|m| m.as_str())),
            });
        }
    }
    (!placements.is_empty()).then_some(LegacyRandomTemplatePlan {
        generator_class: generator_class.to_owned(),
        placements,
    })
}

pub fn scan_legacy_outpost_random_generators(
    roots: &[PathBuf],
    dimensions: &[crate::source::forge::common::dimensions::providers::LegacyDimension],
) -> Vec<LegacyRandomTemplatePlan> {
    let mut output = Vec::new();
    let mut classes = BTreeSet::new();
    for dimension in dimensions {
        let Some(class_name) = dimension.chunk_generator.as_deref() else { continue };
        if !class_name.eq_ignore_ascii_case("ChunkGeneratorGrandmasterOutpost")
            || !classes.insert(class_name.to_owned()) { continue; }
        let mut generator_paths = Vec::new();
        let mut coordinate_paths = Vec::new();
        for root in roots {
            for entry in WalkDir::new(root).follow_links(false).into_iter().filter_map(|e| e.ok()) {
                if !entry.file_type().is_file()
                    || !entry.path().extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("java")) {
                    continue;
                }
                let name = entry.path().file_stem().and_then(|n| n.to_str()).unwrap_or_default();
                if name.eq_ignore_ascii_case(class_name) {
                    generator_paths.push(entry.path().to_path_buf());
                } else if name.eq_ignore_ascii_case("ContestCoordinates") {
                    coordinate_paths.push(entry.path().to_path_buf());
                }
            }
        }
        generator_paths.sort();
        coordinate_paths.sort();
        let Some(coordinates) = coordinate_paths.first().and_then(|p| fs::read_to_string(p).ok()) else { continue };
        for path in generator_paths {
            let Ok(source) = fs::read_to_string(path) else { continue };
            if let Some(plan) = parse_outpost_random_placements(&source, &coordinates, class_name) {
                output.push(plan);
                break;
            }
        }
    }
    output.sort_by(|a, b| a.generator_class.cmp(&b.generator_class));
    output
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
import java.util.Random;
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

    public record RoomPairSpec(List<String> top, List<String> bottom) {{
        static final Codec<RoomPairSpec> CODEC = RecordCodecBuilder.create(instance -> instance.group(
            Codec.STRING.listOf().fieldOf("top").forGetter(RoomPairSpec::top),
            Codec.STRING.listOf().fieldOf("bottom").forGetter(RoomPairSpec::bottom)
        ).apply(instance, RoomPairSpec::new));
    }}

    public record CartographerSpec(List<String> teleRooms, List<String> gateRooms,
            List<String> connectorRooms, List<String> crossRooms, List<String> gameRooms,
            List<String> portalRooms, List<RoomPairSpec> stairs, List<RoomPairSpec> twoLevel,
            int topY, int bottomY) {{
        static final Codec<CartographerSpec> CODEC = RecordCodecBuilder.create(instance -> instance.group(
            Codec.STRING.listOf().optionalFieldOf("tele_rooms", List.of()).forGetter(CartographerSpec::teleRooms),
            Codec.STRING.listOf().optionalFieldOf("gate_rooms", List.of()).forGetter(CartographerSpec::gateRooms),
            Codec.STRING.listOf().optionalFieldOf("connector_rooms", List.of()).forGetter(CartographerSpec::connectorRooms),
            Codec.STRING.listOf().optionalFieldOf("cross_rooms", List.of()).forGetter(CartographerSpec::crossRooms),
            Codec.STRING.listOf().optionalFieldOf("game_rooms", List.of()).forGetter(CartographerSpec::gameRooms),
            Codec.STRING.listOf().optionalFieldOf("portal_rooms", List.of()).forGetter(CartographerSpec::portalRooms),
            RoomPairSpec.CODEC.listOf().optionalFieldOf("stairs", List.of()).forGetter(CartographerSpec::stairs),
            RoomPairSpec.CODEC.listOf().optionalFieldOf("two_level", List.of()).forGetter(CartographerSpec::twoLevel),
            Codec.INT.optionalFieldOf("top_y", 20).forGetter(CartographerSpec::topY),
            Codec.INT.optionalFieldOf("bottom_y", 11).forGetter(CartographerSpec::bottomY)
        ).apply(instance, CartographerSpec::new));
    }}

    public record RandomTemplateSpec(List<String> templates, int x, int y, int z, int rotation) {{
        static final Codec<RandomTemplateSpec> CODEC = RecordCodecBuilder.create(instance -> instance.group(
            Codec.STRING.listOf().fieldOf("templates").forGetter(RandomTemplateSpec::templates),
            Codec.INT.fieldOf("x").forGetter(RandomTemplateSpec::x),
            Codec.INT.fieldOf("y").forGetter(RandomTemplateSpec::y),
            Codec.INT.fieldOf("z").forGetter(RandomTemplateSpec::z),
            Codec.INT.optionalFieldOf("rotation", 0).forGetter(RandomTemplateSpec::rotation)
        ).apply(instance, RandomTemplateSpec::new));
    }}

    public record RandomTemplateMapSpec(int chunkX, int chunkZ, List<RandomTemplateSpec> placements) {{
        static final Codec<RandomTemplateMapSpec> CODEC = RecordCodecBuilder.create(instance -> instance.group(
            Codec.INT.fieldOf("chunk_x").forGetter(RandomTemplateMapSpec::chunkX),
            Codec.INT.fieldOf("chunk_z").forGetter(RandomTemplateMapSpec::chunkZ),
            RandomTemplateSpec.CODEC.listOf().fieldOf("placements").forGetter(RandomTemplateMapSpec::placements)
        ).apply(instance, RandomTemplateMapSpec::new));
    }}

    public static final MapCodec<LegacyGridChunkGenerator> CODEC = RecordCodecBuilder.mapCodec(instance -> instance.group(
        BiomeSource.CODEC.fieldOf("biome_source").forGetter(LegacyGridChunkGenerator::getBiomeSource),
        Codec.STRING.optionalFieldOf("grid", "").forGetter(generator -> generator.gridResource),
        Codec.INT.optionalFieldOf("row_offset", 0).forGetter(generator -> generator.rowOffset),
        Codec.INT.optionalFieldOf("column_offset", 0).forGetter(generator -> generator.columnOffset),
        Codec.INT.optionalFieldOf("base_y", 0).forGetter(generator -> generator.baseY),
        Codec.INT.optionalFieldOf("chunk_center_offset", 8).forGetter(generator -> generator.chunkCenterOffset),
        Codec.unboundedMap(Codec.STRING, CellSpec.CODEC).optionalFieldOf("pieces", Map.of()).forGetter(generator -> generator.pieces),
        FixedSpec.CODEC.listOf().optionalFieldOf("placements", List.of()).forGetter(generator -> generator.fixedPlacements),
        CartographerSpec.CODEC.optionalFieldOf("cartographer").forGetter(generator -> Optional.ofNullable(generator.cartographer)),
        RandomTemplateMapSpec.CODEC.listOf().optionalFieldOf("random_template_maps", List.of()).forGetter(generator -> generator.randomTemplateMaps)
    ).apply(instance, (biomeSource, grid, row, column, baseY, center, pieces, placements, cartographer, randomMaps) ->
        new LegacyGridChunkGenerator(biomeSource, grid, row, column, baseY, center, pieces, placements, cartographer.orElse(null), randomMaps)));

    private final String gridResource;
    private final int rowOffset;
    private final int columnOffset;
    private final int baseY;
    private final int chunkCenterOffset;
    private final Map<String, CellSpec> pieces;
    private final List<FixedSpec> fixedPlacements;
    private final CartographerSpec cartographer;
    private final List<RandomTemplateMapSpec> randomTemplateMaps;
    private volatile List<String[]> cachedGrid;
    private volatile int cachedTemplateSearchRadiusBackward = -1;
    private volatile int cachedTemplateSearchRadiusForward = -1;
    private volatile int cachedCartographerSearchRadius = -1;

    public LegacyGridChunkGenerator(BiomeSource biomeSource, String gridResource, int rowOffset,
            int columnOffset, int baseY, int chunkCenterOffset, Map<String, CellSpec> pieces,
            List<FixedSpec> fixedPlacements, CartographerSpec cartographer,
            List<RandomTemplateMapSpec> randomTemplateMaps) {{
        super(biomeSource, biome -> BiomeGenerationSettings.EMPTY);
        this.gridResource = gridResource;
        this.rowOffset = rowOffset;
        this.columnOffset = columnOffset;
        this.baseY = baseY;
        this.chunkCenterOffset = chunkCenterOffset;
        this.pieces = Map.copyOf(pieces);
        this.fixedPlacements = List.copyOf(fixedPlacements);
        this.cartographer = cartographer;
        this.randomTemplateMaps = List.copyOf(randomTemplateMaps);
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
        if (this.cartographer != null) {{
            this.placeCartographer(level, manager, chunkBounds, targetChunkPos);
        }}
        if (!this.randomTemplateMaps.isEmpty()) {{
            this.placeRandomTemplateMaps(level, manager, chunkBounds);
        }}
        if (!this.gridResource.isEmpty() && !this.pieces.isEmpty()) {{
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
        }}
        for (FixedSpec spec : this.fixedPlacements) {{
            this.placeFixed(level, manager, chunkBounds, spec);
        }}
    }}

    private void placeRandomTemplateMaps(WorldGenLevel level, StructureTemplateManager manager,
            BoundingBox chunkBounds) {{
        long worldSeed = level.getSeed();
        for (RandomTemplateMapSpec map : this.randomTemplateMaps) {{
            Random random = new Random(worldSeed);
            long multiplierX = random.nextLong() / 2L * 2L + 1L;
            long multiplierZ = random.nextLong() / 2L * 2L + 1L;
            random.setSeed((long) map.chunkX() * multiplierX
                + (long) map.chunkZ() * multiplierZ ^ worldSeed);
            List<String> selected = new ArrayList<>();
            for (RandomTemplateSpec placement : map.placements()) {{
                if (placement.templates().isEmpty()) {{
                    selected.add(null);
                }} else if (placement.templates().size() == 1) {{
                    selected.add(placement.templates().get(0));
                }} else {{
                    selected.add(placement.templates().get(random.nextInt(placement.templates().size())));
                }}
            }}
            for (int i = 0; i < map.placements().size(); i++) {{
                RandomTemplateSpec placement = map.placements().get(i);
                String template = selected.get(i);
                if (template == null) continue;
                long placementSeed = worldSeed
                    ^ ((long) map.chunkX() * 341873128712L)
                    ^ ((long) map.chunkZ() * 132897987541L)
                    ^ ((long) placement.x() * 31L + placement.y() * 17L + placement.z() * 13L);
                this.placeCartographerTemplate(level, manager, chunkBounds, template,
                    placement.x(), placement.y(), placement.z(), placement.rotation(), placementSeed);
            }}
        }}
    }}

    private void placeCartographer(WorldGenLevel level, StructureTemplateManager manager,
            BoundingBox chunkBounds, ChunkPos targetChunkPos) {{
        int searchRadius = this.cartographerSearchRadius(manager);
        for (int anchorChunkX = targetChunkPos.x - searchRadius;
                anchorChunkX <= targetChunkPos.x + searchRadius; anchorChunkX++) {{
            for (int anchorChunkZ = targetChunkPos.z - searchRadius;
                    anchorChunkZ <= targetChunkPos.z + searchRadius; anchorChunkZ++) {{
                Random random = new Random(level.getSeed());
                long multiplierX = random.nextLong() / 2L * 2L + 1L;
                long multiplierZ = random.nextLong() / 2L * 2L + 1L;
                random.setSeed((long) anchorChunkX * multiplierX + (long) anchorChunkZ * multiplierZ ^ level.getSeed());

                int topRotation = random.nextInt(4);
                int bottomRotation = random.nextInt(4);
                String topName;
                String bottomName;
                if (Math.abs(anchorChunkX % 10) == 0 && Math.abs(anchorChunkZ % 10) == 0) {{
                    if (anchorChunkX == anchorChunkZ) {{
                        topName = chooseRoom(this.cartographer.teleRooms(), random);
                        bottomName = chooseRoom(this.cartographer.gateRooms(), random);
                    }} else {{
                        topName = chooseRoom(this.cartographer.gateRooms(), random);
                        bottomName = chooseRoom(this.cartographer.teleRooms(), random);
                    }}
                }} else {{
                    int style = random.nextInt(20);
                    if (style == 0) {{
                        topName = chooseRoom(this.cartographer.crossRooms(), random);
                        bottomName = chooseRoom(this.cartographer.portalRooms(), random);
                    }} else if (style == 2) {{
                        topName = chooseRoom(this.cartographer.crossRooms(), random);
                        bottomName = chooseRoom(this.cartographer.gameRooms(), random);
                    }} else if (style == 3) {{
                        topName = chooseRoom(this.cartographer.gameRooms(), random);
                        bottomName = chooseRoom(this.cartographer.crossRooms(), random);
                    }} else if (style == 4 || style == 5) {{
                        topName = chooseRoom(this.cartographer.crossRooms(), random);
                        bottomName = chooseRoom(this.cartographer.crossRooms(), random);
                    }} else if (style == 6 || style == 7) {{
                        String[] pair = chooseRoomPair(this.cartographer.stairs(), random, true);
                        topName = pair[0];
                        bottomName = pair[1];
                    }} else if (style == 8) {{
                        String[] pair = chooseRoomPair(this.cartographer.twoLevel(), random, false);
                        topName = pair[0];
                        bottomName = pair[1];
                    }} else {{
                        topName = chooseRoom(this.cartographer.connectorRooms(), random);
                        bottomName = chooseRoom(this.cartographer.connectorRooms(), random);
                    }}
                }}

                int x = anchorChunkX * 16 + 8;
                int z = anchorChunkZ * 16 + 8;
                if (topName != null) {{
                    this.placeCartographerTemplate(level, manager, chunkBounds, topName,
                        x, this.cartographer.topY(), z, topRotation, random.nextLong());
                }}
                if (bottomName != null) {{
                    this.placeCartographerTemplate(level, manager, chunkBounds, bottomName,
                        x, this.cartographer.bottomY(), z, bottomRotation, random.nextLong());
                }}
            }}
        }}
    }}

    private static String chooseRoom(List<String> rooms, Random random) {{
        if (rooms == null || rooms.isEmpty()) return null;
        return rooms.size() == 1 ? rooms.get(0) : rooms.get(random.nextInt(rooms.size()));
    }}

    private static String[] chooseRoomPair(List<RoomPairSpec> pairs, Random random, boolean sharedVariant) {{
        if (pairs == null || pairs.isEmpty()) return new String[] {{null, null}};
        int pairIndex = pairs.size() == 2
            ? (random.nextBoolean() ? 0 : 1)
            : (pairs.size() == 1 ? 0 : random.nextInt(pairs.size()));
        RoomPairSpec pair = pairs.get(pairIndex);
        List<String> top = pair.top();
        List<String> bottom = pair.bottom();
        if (top.isEmpty() || bottom.isEmpty()) return new String[] {{null, null}};
        if (sharedVariant && top.size() == bottom.size() && top.size() > 1) {{
            int variant = random.nextInt(top.size());
            return new String[] {{top.get(variant), bottom.get(variant)}};
        }}
        String topRoom = top.size() == 1 ? top.get(0) : top.get(random.nextInt(top.size()));
        String bottomRoom = bottom.size() == 1 ? bottom.get(0) : bottom.get(random.nextInt(bottom.size()));
        return new String[] {{topRoom, bottomRoom}};
    }}

    private void placeCartographerTemplate(WorldGenLevel level, StructureTemplateManager manager,
            BoundingBox chunkBounds, String templateName, int x, int y, int z,
            int rotationCode, long placementSeed) {{
        ResourceLocation templateId = ResourceLocation.tryParse(templateName);
        if (templateId == null) return;
        Optional<StructureTemplate> templateOptional = manager.get(templateId);
        if (templateOptional.isEmpty()) {{
            this.warnOnce("cartographer:" + templateName,
                "Cartographer room template '" + templateName + "' failed to load");
            return;
        }}
        StructureTemplate template = templateOptional.get();
        Rotation rotation = switch (rotationCode) {{
            case 1 -> Rotation.CLOCKWISE_90;
            case -1, 2 -> Rotation.COUNTERCLOCKWISE_90;
            case 3 -> Rotation.CLOCKWISE_180;
            default -> Rotation.NONE;
        }};
        BlockPos position = rotatedOrigin(new BlockPos(x, y, z), template.getSize(), rotation);
        StructurePlaceSettings settings = new StructurePlaceSettings().setRotation(rotation);
        if (!template.getBoundingBox(settings, position).intersects(chunkBounds)) return;
        settings.setBoundingBox(chunkBounds);
        template.placeInWorld(level, position, position, settings, RandomSource.create(placementSeed), 2);
    }}

    private int cartographerSearchRadius(StructureTemplateManager manager) {{
        if (this.cachedCartographerSearchRadius >= 0) return this.cachedCartographerSearchRadius;
        synchronized (this) {{
            if (this.cachedCartographerSearchRadius >= 0) return this.cachedCartographerSearchRadius;
            int maxDimension = 16;
            List<String> rooms = new ArrayList<>();
            rooms.addAll(this.cartographer.teleRooms());
            rooms.addAll(this.cartographer.gateRooms());
            rooms.addAll(this.cartographer.connectorRooms());
            rooms.addAll(this.cartographer.crossRooms());
            rooms.addAll(this.cartographer.gameRooms());
            rooms.addAll(this.cartographer.portalRooms());
            for (RoomPairSpec pair : this.cartographer.stairs()) {{
                rooms.addAll(pair.top());
                rooms.addAll(pair.bottom());
            }}
            for (RoomPairSpec pair : this.cartographer.twoLevel()) {{
                rooms.addAll(pair.top());
                rooms.addAll(pair.bottom());
            }}
            for (String name : rooms) {{
                ResourceLocation id = ResourceLocation.tryParse(name);
                if (id == null) continue;
                Optional<StructureTemplate> template = manager.get(id);
                if (template.isPresent()) {{
                    Vec3i size = template.get().getSize();
                    maxDimension = Math.max(maxDimension, Math.max(size.getX(), size.getZ()));
                }}
            }}
            this.cachedCartographerSearchRadius = Math.max(1, (maxDimension + 15) / 16 + 1);
            return this.cachedCartographerSearchRadius;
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
    fn recovers_outpost_redlight_and_hunters_random_template_pools() {
        let coordinates = r#"
            class ContestCoordinates {
                static ChunkPairing redlightGenLoc() { return new ChunkPairing(5, -5); }
                static ChunkPairing huntersGenLoc() { return new ChunkPairing(5, 10); }
            }
        "#;
        let source = r#"
            class ChunkGeneratorGrandmasterOutpost {
                private String randomRedlightGame() {
                    int game_pick = this.rand.nextInt(3);
                    ++game_pick;
                    return "contest/contest_redlight_arena_" + game_pick;
                }
                private String randomHuntersGame() {
                    int game_pick = this.rand.nextInt(2);
                    ++game_pick;
                    return "contest/contest_hunters_game" + game_pick;
                }
                private void generateRedlight(ChunkPairing chunkIn) {
                    int chunkX = chunkIn.chunkX();
                    int chunkZ = chunkIn.chunkZ();
                    int posX = chunkX * 16;
                    int posZ = chunkZ * 16;
                    (new WorldGenStructure(this.randomRedlightGame())).func_180709_b(
                        this.world, this.rand, new BlockPos(posX, 24, posZ));
                    (new WorldGenStructure(this.randomRedlightGame())).generateWithRotation(
                        this.world, this.rand, new BlockPos(posX + 32, 24, posZ), Rotation.CLOCKWISE_90);
                    (new WorldGenStructure(this.randomRedlightGame())).generateWithRotation(
                        this.world, this.rand, new BlockPos(posX + 32, 24, posZ + 32), Rotation.CLOCKWISE_180);
                    (new WorldGenStructure(this.randomRedlightGame())).generateWithRotation(
                        this.world, this.rand, new BlockPos(posX, 24, posZ + 32), Rotation.COUNTERCLOCKWISE_90);
                }
                private void generateHunters(ChunkPairing chunkIn) {
                    int chunkX = chunkIn.chunkX();
                    int chunkZ = chunkIn.chunkZ();
                    int posX = chunkX * 16;
                    int posZ = chunkZ * 16;
                    (new WorldGenStructure(this.randomHuntersGame())).func_180709_b(
                        this.world, this.rand, new BlockPos(posX, 22, posZ));
                    (new WorldGenStructure(this.randomHuntersGame())).generateWithRotation(
                        this.world, this.rand, new BlockPos(posX + 32, 22, posZ), Rotation.CLOCKWISE_90);
                }
            }
        "#;
        let plan = parse_outpost_random_placements(
            source, coordinates, "ChunkGeneratorGrandmasterOutpost"
        ).unwrap();
        assert_eq!(plan.placements.len(), 6);
        let redlight = plan.placements.iter().filter(|p| p.templates[0].contains("redlight")).collect::<Vec<_>>();
        assert_eq!(redlight.len(), 4);
        assert_eq!(redlight[0].templates, vec![
            "contest/contest_redlight_arena_1",
            "contest/contest_redlight_arena_2",
            "contest/contest_redlight_arena_3"
        ]);
        assert_eq!((redlight[0].chunk_x, redlight[0].chunk_z, redlight[0].x, redlight[0].y, redlight[0].z), (5, -5, 80, 24, -80));
        assert_eq!((redlight[1].x, redlight[1].z, redlight[1].rotation), (112, -80, 1));
        assert_eq!((redlight[2].x, redlight[2].z, redlight[2].rotation), (112, -48, 3));
        assert_eq!((redlight[3].x, redlight[3].z, redlight[3].rotation), (80, -48, 2));
        let hunters = plan.placements.iter().filter(|p| p.templates[0].contains("hunters")).collect::<Vec<_>>();
        assert_eq!(hunters.len(), 2);
        assert_eq!(hunters[0].templates, vec![
            "contest/contest_hunters_game1",
            "contest/contest_hunters_game2"
        ]);
        assert_eq!((hunters[0].chunk_x, hunters[0].chunk_z, hunters[0].x, hunters[0].y, hunters[0].z), (5, 10, 80, 22, 160));
    }

    #[test]
    fn recovers_cartographer_room_pools_and_fixed_bot_structures_from_source() {
        let interface = r#"
            interface ICartographerRealm {
                default void doGeneration(World world, Random rand, int chunkX, int chunkZ) {
                    int posX = chunkX * 16;
                    int posZ = chunkZ * 16;
                    new WorldGenStructure("x").generateWithRotation(world, rand,
                        new BlockPos(posX + 8, 20, posZ + 8), Rotation.NONE);
                    new WorldGenStructure("y").generateWithRotation(world, rand,
                        new BlockPos(posX + 8, 11, posZ + 8), Rotation.NONE);
                }
            }
        "#;
        let source = r#"
            class ChunkGeneratorCartographerBot implements ICartographerRealm {
                public void func_185931_b(int chunkX, int chunkZ) {
                    this.doGeneration(this.world, this.rand, chunkX, chunkZ);
                    if (chunkX == -1 && chunkZ == -1) {
                        int posX = chunkX * 16;
                        int posZ = chunkZ * 16;
                        new WorldGenStructure("labyrinth/puzzle")
                            .func_180709_b(this.world, this.rand, new BlockPos(posX + 8, 30, posZ + 8));
                    }
                }
                public String teleRoom() { return "labyrinth/tele"; }
                public String gateRoom() { return "labyrinth/gate"; }
                public String[] stairsRoom() {
                    String[] stairs = new String[2];
                    int style = this.rand.nextInt(2);
                    ++style;
                    stairs[0] = "labyrinth/top" + style;
                    stairs[1] = "labyrinth/bottom" + style;
                    return stairs;
                }
                public String[] twoLevelRoom() {
                    String[] room = new String[2];
                    room[0] = "labyrinth/upper";
                    room[1] = "labyrinth/lower";
                    return room;
                }
                public String connectorRoom() {
                    int pick = this.rand.nextInt(3);
                    ++pick;
                    return "labyrinth/connector" + pick;
                }
                public String crossRoom() { return "labyrinth/cross"; }
                public String gameRoom() { return "labyrinth/game"; }
                public String portalRoom() { return "labyrinth/portal"; }
            }
        "#;
        let plan = parse_cartographer_generator_source(
            source, interface, "ChunkGeneratorCartographerBot"
        ).unwrap();
        assert_eq!(plan.top_y, 20);
        assert_eq!(plan.bottom_y, 11);
        assert_eq!(plan.tele_rooms, vec!["labyrinth/tele"]);
        assert_eq!(plan.connector_rooms, vec![
            "labyrinth/connector1", "labyrinth/connector2", "labyrinth/connector3"
        ]);
        assert_eq!(plan.stairs[0].top, vec!["labyrinth/top1", "labyrinth/top2"]);
        assert_eq!(plan.stairs[0].bottom, vec!["labyrinth/bottom1", "labyrinth/bottom2"]);
        assert_eq!(plan.fixed_placements, vec![
            crate::source::forge::common::worldgen::fixed_placements::FixedPlacement {
                template: "labyrinth/puzzle".into(),
                x: -8, y: 30, z: -8, rotation: 0
            }
        ]);
    }


    #[test]
    fn recovers_all_three_cartographer_layers_from_lis_source_and_class_fixtures() {
        let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/lis_fixed_worldgen");
        let index = crate::discovery::compiled_registry::scan_compiled_registrations(&[fixture.clone()]).unwrap();
        let dimensions = crate::source::forge::common::dimensions::providers::scan_legacy_dimensions(&index);
        let biomes = crate::source::forge::common::worldgen::biomes::scan_legacy_biomes(&index);
        assert_eq!(
            crate::source::forge::common::worldgen::biomes::biome_for_provider(&index, "BiomeProviderCartographerRealm", &biomes).as_deref(),
            Some("cartographerrealm")
        );
        let plans = scan_legacy_cartographer_generators(&[fixture.join("source")], &dimensions);

        assert_eq!(
            plans.len(), 3,
            "expected Top/Mid/Bot Cartographer generators, got {:?}",
            plans.iter().map(|plan| &plan.generator_class).collect::<Vec<_>>()
        );
        for plan in &plans {
            assert_eq!((plan.top_y, plan.bottom_y), (20, 11));
            assert!(!plan.tele_rooms.is_empty());
            assert!(!plan.gate_rooms.is_empty());
            assert_eq!(plan.connector_rooms.len(), 16);
            assert!(!plan.cross_rooms.is_empty());
            assert!(!plan.game_rooms.is_empty());
            assert!(!plan.portal_rooms.is_empty());
            assert!(!plan.stairs.is_empty());
            assert!(!plan.two_level.is_empty());
        }
        let bot = plans.iter().find(|plan| plan.generator_class == "ChunkGeneratorCartographerBot").unwrap();
        assert_eq!(bot.fixed_placements.len(), 4);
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
