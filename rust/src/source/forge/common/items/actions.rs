//! Source-driven recovery of legacy item actions that transfer players between
//! registered dimensions. The scanner follows the item's use method, resolves
//! dimension registrations and static BlockPos helpers, and links block-break
//! event handlers back to the registered item field. It intentionally emits
//! only behavior whose trigger and destination can be identified.

use regex::Regex;
use serde::Serialize;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

use crate::source::forge::common::blocks::source::BlockSource;
use crate::source::forge::common::items::source::EquipmentSource;
use crate::source::java::{extract_balanced, split_top_level};

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct LegacyTeleportRoute {
    pub destination_dimension: String,
    pub destination_position: Option<[i32; 3]>,
    pub condition_dimension: Option<String>,
    pub condition_matches_dimension: Option<bool>,
    pub preserve_source_position: bool,
    pub requires_not_sneaking: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct LegacyBlockBreakTeleport {
    pub source_dimension: Option<String>,
    pub required_block: Option<String>,
    pub destination_dimension: String,
    pub destination_position: Option<[i32; 3]>,
    pub cancel_event: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct LegacyFluidContactTeleport {
    pub source_dimension: Option<String>,
    pub fluid: String,
    pub destination_dimension: String,
    pub destination_position: Option<[i32; 3]>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct LegacyItemActionPlan {
    pub registry_name: String,
    pub item_class: String,
    pub source_path: String,
    pub use_routes: Vec<LegacyTeleportRoute>,
    pub block_break: Option<LegacyBlockBreakTeleport>,
    pub fluid_contact_routes: Vec<LegacyFluidContactTeleport>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct LegacyJumpTeleport {
    pub block_below_distance: usize,
    pub route: LegacyTeleportRoute,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct LegacySameDimensionTeleport {
    pub condition_dimension: String,
    pub destination_position: [i32; 3],
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct LegacyRandomDimensionGrid {
    pub portal_location: i32,
    pub mid_dimension: String,
    pub bottom_dimension: String,
    pub random_bound: i32,
    pub coordinate_base: i32,
    pub coordinate_spacing: i32,
    pub equal_y: i32,
    pub unequal_y: i32,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct LegacyRandomSameDimensionGrid {
    pub random_bound_x: i32,
    pub random_bound_z: i32,
    pub coordinate_base_x: i32,
    pub coordinate_spacing_x: i32,
    pub coordinate_base_z: i32,
    pub coordinate_spacing_z: i32,
    pub equal_y: i32,
    pub unequal_y: i32,
    pub requires_not_sneaking: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct LegacyCoordinatorBlock {
    pub registry_name: String,
    pub color: i32,
    pub shape: i32,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct LegacyDimensionalizerPuzzle {
    pub map_items: Vec<String>,
    pub token_item: String,
    pub map_progress_tag: String,
    pub map_progress_value: i32,
    pub goal_tags: Vec<String>,
    pub coordinators: Vec<LegacyCoordinatorBlock>,
    pub destination_dimension: String,
    pub destination_position: [i32; 3],
    pub row_length: usize,
    pub row_half_span: i32,
    pub row_distance: i32,
    pub requires_not_sneaking: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct LegacyTieredGatePlan {
    pub required_level: i32,
    pub qualifying_pass_items: Vec<String>,
    pub effect_registry_name: String,
    pub effect_field_name: String,
    pub effect_duration: u32,
    pub effect_amplifier: i32,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct LegacyBlockActionPlan {
    pub registry_name: String,
    pub block_class: String,
    pub source_path: String,
    pub use_routes: Vec<LegacyTeleportRoute>,
    pub jump_routes: Vec<LegacyJumpTeleport>,
    pub same_dimension_teleport: Option<LegacySameDimensionTeleport>,
    pub random_dimension_grid: Option<LegacyRandomDimensionGrid>,
    pub random_same_dimension_grid: Option<LegacyRandomSameDimensionGrid>,
    pub dimensionalizer_puzzle: Option<LegacyDimensionalizerPuzzle>,
    pub security_gate: Option<LegacyTieredGatePlan>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone)]
struct JavaSource {
    path: PathBuf,
    text: String,
}

fn normalized(value: &str) -> String {
    value.chars().filter(|ch| ch.is_ascii_alphanumeric())
        .flat_map(char::to_lowercase).collect()
}

fn java_sources(roots: &[PathBuf]) -> Vec<JavaSource> {
    let mut paths = Vec::new();
    for root in roots {
        if !root.is_dir() { continue; }
        for entry in WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if entry.file_type().is_file()
                && entry.path().extension().and_then(|value| value.to_str())
                    .is_some_and(|value| value.eq_ignore_ascii_case("java")) {
                paths.push(entry.into_path());
            }
        }
    }
    paths.sort();
    paths.dedup();
    paths.into_iter().filter_map(|path| {
        fs::read_to_string(&path).ok().map(|text| JavaSource { path, text })
    }).collect()
}

fn all_method_bodies(source: &str) -> Vec<String> {
    let Ok(signature) = crate::parsing::regex_cache::cached_regex(
        r"\b(?:public|private|protected)\s+(?:(?:static|final|synchronized|abstract)\s+)*[\w.$<>\[\],?]+\s+[\w$]+\s*\([^)]*\)\s*\{"
    ) else { return Vec::new() };
    signature.find_iter(source).filter_map(|matched| {
        let open = matched.end().checked_sub(1)?;
        extract_balanced(source, open, '{', '}').ok().map(|(body, _)| body)
    }).collect()
}

fn named_method_bodies(source: &str, names: &[&str]) -> Vec<String> {
    let mut output = Vec::new();
    for name in names {
        let Ok(signature) = crate::parsing::regex_cache::cached_regex(&format!(r"\b{}\s*\([^)]*\)\s*\{{", regex::escape(name))) else { continue };
        for matched in signature.find_iter(source) {
            let open = matched.end().saturating_sub(1);
            if let Ok((body, _)) = extract_balanced(source, open, '{', '}') {
                output.push(body);
            }
        }
    }
    output
}

fn calls_named(source: &str, names: &[&str]) -> Vec<(String, Vec<String>)> {
    let mut output = Vec::new();
    for name in names {
        let Ok(call) = crate::parsing::regex_cache::cached_regex(&format!(r"\b{}\s*\(", regex::escape(name))) else { continue };
        for matched in call.find_iter(source) {
            let open = matched.end().saturating_sub(1);
            let Ok((arguments, _)) = extract_balanced(source, open, '(', ')') else { continue };
            output.push(((*name).to_owned(), split_top_level(&arguments, ',')
                .into_iter().map(|argument| argument.trim().to_owned())
                .collect()));
        }
    }
    output
}

fn if_else_bodies(source: &str) -> Vec<(String, String, Option<String>)> {
    let Ok(if_regex) = crate::parsing::regex_cache::cached_regex(r"\bif\s*\(") else { return Vec::new() };
    let mut output = Vec::new();
    for matched in if_regex.find_iter(source) {
        let open = matched.end().saturating_sub(1);
        let Ok((condition, after_condition)) = extract_balanced(source, open, '(', ')') else { continue };
        let mut cursor = after_condition;
        let bytes = source.as_bytes();
        while cursor < bytes.len() && bytes[cursor].is_ascii_whitespace() { cursor += 1; }
        if bytes.get(cursor) != Some(&b'{') { continue; }
        let Ok((if_body, after_if)) = extract_balanced(source, cursor, '{', '}') else { continue };
        cursor = after_if;
        while cursor < bytes.len() && bytes[cursor].is_ascii_whitespace() { cursor += 1; }
        let else_body = if source.get(cursor..).is_some_and(|tail| tail.starts_with("else")) {
            cursor += 4;
            while cursor < bytes.len() && bytes[cursor].is_ascii_whitespace() { cursor += 1; }
            if bytes.get(cursor) == Some(&b'{') {
                extract_balanced(source, cursor, '{', '}').ok().map(|(body, _)| body)
            } else {
                None
            }
        } else {
            None
        };
        output.push((condition, if_body, else_body));
    }
    output
}

fn remap_dimension(value: &str, source_mod_id: &str, target_mod_id: &str) -> String {
    let Some((namespace, path)) = value.split_once(':') else { return value.to_owned() };
    if namespace.eq_ignore_ascii_case(source_mod_id) {
        format!("{target_mod_id}:{path}")
    } else {
        value.to_owned()
    }
}

fn dimension_registrations(sources: &[JavaSource], source_mod_id: &str, target_mod_id: &str) -> BTreeMap<String, String> {
    let mut dimensions = BTreeMap::new();
    let Ok(registration) = crate::parsing::regex_cache::cached_regex(
        r#"(?s)\b([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*DimensionType\s*\.\s*register\s*\(\s*"([^"]+)""#
    ) else { return dimensions };
    for source in sources {
        for capture in registration.captures_iter(&source.text) {
            let (Some(field), Some(id)) = (capture.get(1), capture.get(2)) else { continue };
            dimensions.insert(normalized(field.as_str()), remap_dimension(id.as_str(), source_mod_id, target_mod_id));
        }
    }
    dimensions
}

fn dimension_from_expression(
    expression: &str,
    dimensions: &BTreeMap<String, String>,
    source_mod_id: &str,
    target_mod_id: &str,
) -> Option<String> {
    let text = expression.trim();
    let upper = text.to_ascii_uppercase();
    if upper.contains("DIMENSIONTYPE.OVERWORLD") || upper == "OVERWORLD" {
        return Some("minecraft:overworld".to_owned());
    }
    if upper.contains("DIMENSIONTYPE.NETHER") {
        return Some("minecraft:the_nether".to_owned());
    }
    if upper.contains("DIMENSIONTYPE.THE_END") || upper.contains("DIMENSIONTYPE.END") {
        return Some("minecraft:the_end".to_owned());
    }
    let quoted = crate::parsing::regex_cache::cached_regex(r#"["']([a-z0-9_.-]+:[a-z0-9_./-]+)["']"#).ok()?;
    if let Some(value) = quoted.captures(text).and_then(|capture| capture.get(1)) {
        return Some(remap_dimension(value.as_str(), source_mod_id, target_mod_id));
    }
    let tail = text.rsplit('.').next().unwrap_or(text).trim();
    let field = tail.trim_matches(|ch: char| !ch.is_ascii_alphanumeric() && ch != '_' && ch != '$');
    if field.is_empty() { return None; }
    let field_key = normalized(field);
    if let Some(value) = dimensions.get(&field_key) {
        return Some(value.clone());
    }
    if let Some(biome_field) = field_key.strip_prefix("biome") {
        if let Some(value) = dimensions.get(biome_field) {
            return Some(value.clone());
        }
    }
    if text.contains(':') {
        let value = text.trim_matches(|ch| ch == '"' || ch == '\'');
        if value.contains(':') {
            return Some(remap_dimension(value, source_mod_id, target_mod_id));
        }
    }
    // Keep a source-namespaced field reference when the DimensionType field is
    // not assigned in an available source file. The generated dimension JSON
    // will only exist if the dimension scanner independently recovered it.
    Some(format!("{source_mod_id}:{}", field.trim_start_matches("dimension_").to_ascii_lowercase()))
}

fn dimension_condition(
    condition: &str,
    dimensions: &BTreeMap<String, String>,
    source_mod_id: &str,
    target_mod_id: &str,
) -> Option<(String, bool)> {
    // Multiple predicates in the same Java if-condition are not equivalent to
    // a dimension-only gate. Preserve those checks as unresolved requirements
    // instead of turning a gated entrance into an unconditional transfer.
    if condition.contains("&&") || condition.contains("||") {
        return None;
    }
    if !(condition.contains("func_186058_p")
        || condition.contains("getDimensionType")
        || condition.contains(".dimension()")
        || condition.contains("dimensionType")) {
        return None;
    }
    let reference = crate::parsing::regex_cache::cached_regex(r"\b(DimensionInit|[A-Za-z_$][A-Za-z0-9_$]*Init|DimensionType)\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)").ok()?;
    let capture = reference.captures(condition)?;
    let matched = capture.get(0)?;
    let owner = capture.get(1)?.as_str();
    let field = capture.get(2)?.as_str();
    let before = condition.get(..matched.start())?.trim_end();
    let mut branch_expression = before.rsplit(|character| character == '&' || character == '|')
        .next().unwrap_or(before).trim_start();
    while let Some(rest) = branch_expression.strip_prefix('(') {
        branch_expression = rest.trim_start();
    }
    let equals = !branch_expression.ends_with("!=") && !branch_expression.starts_with('!');
    let expression = if owner == "DimensionType" {
        format!("DimensionType.{field}")
    } else {
        format!("DimensionInit.{field}")
    };
    dimension_from_expression(&expression, dimensions, source_mod_id, target_mod_id)
        .map(|dimension| (dimension, equals))
}



fn is_logical_server_guard(condition: &str) -> bool {
    let lower = condition.to_ascii_lowercase();
    let references_side = lower.contains("isremote")
        || lower.contains("isclientside")
        || lower.contains("field_72995_k");
    references_side
        && (lower.trim_start().starts_with('!')
            || lower.contains("== false")
            || lower.contains("==false")
            || lower.contains("!= true")
            || lower.contains("!=true"))
}

fn dimension_condition_with_server_guard(
    condition: &str,
    dimensions: &BTreeMap<String, String>,
    source_mod_id: &str,
    target_mod_id: &str,
) -> Option<(String, bool)> {
    if let Some(value) = dimension_condition(condition, dimensions, source_mod_id, target_mod_id) {
        return Some(value);
    }
    if condition.contains("||") || !condition.contains("&&") {
        return None;
    }
    let clauses = condition.split("&&").map(str::trim).collect::<Vec<_>>();
    let dimension_clauses = clauses.iter().filter_map(|clause| {
        dimension_condition(clause, dimensions, source_mod_id, target_mod_id)
    }).collect::<Vec<_>>();
    if dimension_clauses.len() != 1 {
        return None;
    }
    if clauses.iter().filter(|clause| {
        dimension_condition(clause, dimensions, source_mod_id, target_mod_id).is_none()
    }).all(|clause| is_logical_server_guard(clause)) {
        dimension_clauses.into_iter().next()
    } else {
        None
    }
}

fn resolve_block_position(
    method_body: &str,
    arguments: &[String],
    sources: &[JavaSource],
) -> Option<[i32; 3]> {
    let variable = crate::parsing::regex_cache::cached_regex(r"\bBlockPos\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*([A-Za-z_$][A-Za-z0-9_$.]*)\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*\(").ok()?;
    let direct = crate::parsing::regex_cache::cached_regex(r"(?s)new\s+BlockPos\s*\(\s*(-?\d+)\s*,\s*(-?\d+)\s*,\s*(-?\d+)\s*\)").ok();
    for capture in variable.captures_iter(method_body) {
        let local_name = capture.get(1)?.as_str();
        if !arguments.iter().any(|argument| argument.contains(&format!("{local_name}.")) || argument.trim() == local_name) {
            continue;
        }
        let owner = capture.get(2)?.as_str().rsplit('.').next().unwrap_or("");
        let method = capture.get(3)?.as_str();
        for helper in sources.iter().filter(|source| {
            source.path.file_stem().and_then(|stem| stem.to_str())
                .is_some_and(|stem| stem.eq_ignore_ascii_case(owner))
        }) {
            for body in named_method_bodies(&helper.text, &[method]) {
                if let Some(coords) = direct.as_ref().and_then(|regex| regex.captures(&body)) {
                    let x = coords.get(1)?.as_str().parse().ok()?;
                    let y = coords.get(2)?.as_str().parse().ok()?;
                    let z = coords.get(3)?.as_str().parse().ok()?;
                    return Some([x, y, z]);
                }
            }
        }
    }
    if arguments.len() >= 5 {
        let mut coords = [0i32; 3];
        for (index, argument) in arguments[2..5].iter().enumerate() {
            let number = crate::parsing::regex_cache::cached_regex(r"^\s*\(?\s*(?:(?:double|float|int)\s*\)?\s*)?(-?\d+)(?:\.0+)?[dDfF]?\s*$").ok()?;
            coords[index] = number.captures(argument)
                .and_then(|capture| capture.get(1))
                .and_then(|value| value.as_str().parse().ok())?;
        }
        return Some(coords);
    }
    None
}

/// A transfer call often passes a local (`DimensionType goTo = DimensionInit.top;`).
/// Resolve a bare identifier to its declared initializer so the destination is the
/// dimension the source names by default, not a dimension named after the variable.
fn resolve_local_initializer(body: &str, expression: &str) -> String {
    let name = expression.trim();
    let is_identifier = !name.is_empty()
        && name.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '$')
        && !name.chars().next().is_some_and(|ch| ch.is_ascii_digit());
    if !is_identifier { return name.to_owned(); }
    let Ok(declaration) = crate::parsing::regex_cache::cached_regex(&format!(
        r"\b[A-Za-z_$][A-Za-z0-9_$.<>]*\s+{}\s*=\s*([^;]+);", regex::escape(name)
    )) else { return name.to_owned() };
    declaration.captures(body)
        .and_then(|capture| capture.get(1))
        .map(|value| value.as_str().trim().to_owned())
        .unwrap_or_else(|| name.to_owned())
}

fn parse_transfer_routes(
    body: &str,
    sources: &[JavaSource],
    dimensions: &BTreeMap<String, String>,
    source_mod_id: &str,
    target_mod_id: &str,
    condition: Option<(String, bool)>,
) -> Vec<LegacyTeleportRoute> {
    let mut routes = Vec::new();
    for (name, arguments) in calls_named(body, &["transferEntityWithCoords", "transferEntity"]) {
        if arguments.len() < 2 { continue; }
        let argument = resolve_local_initializer(body, &arguments[1]);
        let Some(destination) = dimension_from_expression(
            &argument, dimensions, source_mod_id, target_mod_id
        ) else { continue };
        let position = if name == "transferEntityWithCoords" {
            resolve_block_position(body, &arguments, sources)
        } else {
            None
        };
        let preserve_source_position = name == "transferEntityWithCoords"
            && arguments.len() >= 5
            && arguments[2].contains("field_70165_t")
            && arguments[3].contains("field_70163_u")
            && arguments[4].contains("field_70161_v");
        routes.push(LegacyTeleportRoute {
            destination_dimension: destination,
            destination_position: position,
            condition_dimension: condition.as_ref().map(|value| value.0.clone()),
            condition_matches_dimension: condition.as_ref().map(|value| value.1),
            preserve_source_position,
            requires_not_sneaking: false,
        });
    }
    routes
}


/// Recover only transfers whose control-flow guards can be represented by the
/// generated event. Unknown requirements are withheld rather than flattened
/// into unconditional portal activation.
fn guarded_transfer_routes(
    source_text: &str,
    method_names: &[&str],
    sources: &[JavaSource],
    dimensions: &BTreeMap<String, String>,
    source_mod_id: &str,
    target_mod_id: &str,
) -> (Vec<LegacyTeleportRoute>, Vec<String>) {
    let mut routes = Vec::new();
    let mut warnings = Vec::new();
    for method_name in method_names {
        for body in named_method_bodies(source_text, &[*method_name]) {
            let branches = if_else_bodies(&body);
            let route_count_before_method = routes.len();
            let mut guarded_transfer_branch = false;
            let mut unsupported_guard = false;

            for (condition, if_body, else_body) in &branches {
                let if_has_transfer = if_body.contains("transferEntity");
                let else_has_transfer = else_body
                    .as_deref()
                    .is_some_and(|body| body.contains("transferEntity"));
                if !if_has_transfer && !else_has_transfer { continue; }
                guarded_transfer_branch = true;

                let dimension_test = dimension_condition_with_server_guard(
                    condition, dimensions, source_mod_id, target_mod_id
                );
                let lower = condition.to_ascii_lowercase();
                let compound_guard = lower.contains("&&") || lower.contains("||");
                let side_guard = !compound_guard && is_logical_server_guard(condition);
                let sneak_guard = !compound_guard
                    && (lower.contains("func_70093_af")
                        || lower.contains("issneaking")
                        || lower.contains("iscrouching"));
                if let Some(test) = dimension_test {
                    let nested_if = crate::parsing::regex_cache::cached_regex(r"\bif\s*\(").ok();
                    if if_has_transfer {
                        if nested_if.as_ref().is_some_and(|regex| regex.is_match(if_body)) {
                            unsupported_guard = true;
                        } else {
                            routes.extend(parse_transfer_routes(
                                if_body, sources, dimensions, source_mod_id, target_mod_id, Some(test.clone())
                            ));
                        }
                    }
                    if let Some(else_body) = else_body.as_deref().filter(|body| body.contains("transferEntity")) {
                        if nested_if.as_ref().is_some_and(|regex| regex.is_match(else_body)) {
                            unsupported_guard = true;
                        } else {
                            routes.extend(parse_transfer_routes(
                                else_body, sources, dimensions, source_mod_id, target_mod_id,
                                Some((test.0, !test.1))
                            ));
                        }
                    }
                } else if sneak_guard {
                    let if_means_not_sneaking =
                        lower.trim_start().starts_with('!')
                            || lower.contains("== false")
                            || lower.contains("==false");
                    let selected_body = if if_means_not_sneaking {
                        if_has_transfer.then_some(if_body.as_str())
                    } else {
                        else_body.as_deref().filter(|body| body.contains("transferEntity"))
                    };
                    let nested_if = crate::parsing::regex_cache::cached_regex(r"\\bif\\s*\\(").ok();
                    if let Some(selected) = selected_body {
                        if nested_if.as_ref().is_some_and(|regex| regex.is_match(selected)) {
                            // Let nested requirement branches be analyzed on their own.
                        } else {
                            let before = routes.len();
                            routes.extend(parse_transfer_routes(
                                selected, sources, dimensions, source_mod_id, target_mod_id, None
                            ));
                            for route in routes.iter_mut().skip(before) {
                                route.requires_not_sneaking = true;
                            }
                        }
                    } else {
                        unsupported_guard = true;
                        warnings.push(format!(
                            "A transfer in {method_name} is guarded by a sneaking condition whose transfer branch could not be represented."
                        ));
                    }
                } else if side_guard {
                    let positive_is_server = is_logical_server_guard(condition);
                    let nested_if = crate::parsing::regex_cache::cached_regex(r"\bif\s*\(").ok();
                    if if_has_transfer
                        && !nested_if.as_ref().is_some_and(|regex| regex.is_match(if_body))
                        && positive_is_server
                    {
                        routes.extend(parse_transfer_routes(
                            if_body, sources, dimensions, source_mod_id, target_mod_id, None
                        ));
                    }
                    if let Some(else_body) = else_body.as_deref().filter(|body| body.contains("transferEntity")) {
                        if !nested_if.as_ref().is_some_and(|regex| regex.is_match(else_body))
                            && !positive_is_server
                        {
                            routes.extend(parse_transfer_routes(
                                else_body, sources, dimensions, source_mod_id, target_mod_id, None
                            ));
                        }
                    }
                } else {
                    unsupported_guard = true;
                    warnings.push(format!(
                        "A transfer in {method_name} is guarded by a condition that is not mapped to a target-side requirement; the route was withheld to avoid bypassing its activation requirement."
                    ));
                }
            }

            if !guarded_transfer_branch && body.contains("transferEntity") {
                let condition_regex = crate::parsing::regex_cache::cached_regex(r"(?is)\bif\s*\(([^)]*)\)").ok();
                let conditions = condition_regex
                    .as_ref()
                    .map(|regex| {
                        regex
                            .captures_iter(&body)
                            .filter_map(|capture| {
                                capture.get(1).map(|value| value.as_str().to_ascii_lowercase())
                            })
                            .collect::<Vec<_>>()
                    })
                    .unwrap_or_default();
                let only_side_guards = !conditions.is_empty()
                    && conditions.iter().all(|condition| {
                        condition.contains("isremote") || condition.contains("isclientside")
                    });
                if conditions.is_empty() {
                    routes.extend(parse_transfer_routes(
                        &body, sources, dimensions, source_mod_id, target_mod_id, None
                    ));
                } else if only_side_guards {
                    // The emitted listener already runs only on the logical server.
                    routes.extend(parse_transfer_routes(
                        &body, sources, dimensions, source_mod_id, target_mod_id, None
                    ));
                } else {
                    unsupported_guard = true;
                    warnings.push(format!(
                        "A transfer in {method_name} has an unparsed conditional guard; the route was withheld."
                    ));
                }
            }

            // Nested requirements (for example a dimension branch inside a
            // completed-map/coordinator-puzzle check) invalidate the whole
            // method's recovered route set, even if an inner branch looked
            // like a simple dimension switch on its own.
            if unsupported_guard {
                routes.truncate(route_count_before_method);
            }
        }
    }
    routes.sort_by(|a, b| {
        a.condition_dimension.cmp(&b.condition_dimension)
            .then(a.condition_matches_dimension.cmp(&b.condition_matches_dimension))
            .then(a.destination_dimension.cmp(&b.destination_dimension))
            .then(a.destination_position.cmp(&b.destination_position))
    });
    routes.dedup();
    warnings.sort();
    warnings.dedup();
    (routes, warnings)
}

fn parse_item_use_routes(
    item: &EquipmentSource,
    sources: &[JavaSource],
    dimensions: &BTreeMap<String, String>,
    source_mod_id: &str,
    target_mod_id: &str,
) -> (Vec<LegacyTeleportRoute>, Vec<String>) {
    guarded_transfer_routes(
        &item.source_text,
        &[
            "onItemRightClick",
            "func_77659_a",
            "onItemUseFirst",
            "onItemUse",
            "useOn",
            "use",
        ],
        sources,
        dimensions,
        source_mod_id,
        target_mod_id,
    )
}

fn scan_block_use_routes(
    block: &BlockSource,
    sources: &[JavaSource],
    dimensions: &BTreeMap<String, String>,
    source_mod_id: &str,
    target_mod_id: &str,
) -> (Vec<LegacyTeleportRoute>, Vec<String>) {
    guarded_transfer_routes(
        &block.source_text,
        &[
            "onBlockActivated",
            "func_180639_a",
            "use",
            "onUse",
            "useWithoutItem",
        ],
        sources,
        dimensions,
        source_mod_id,
        target_mod_id,
    )
}


fn dimension_from_guard(
    condition: &str,
    dimensions: &BTreeMap<String, String>,
    source_mod_id: &str,
    target_mod_id: &str,
) -> Option<(String, bool)> {
    if let Some(value) = dimension_condition_with_server_guard(
        condition, dimensions, source_mod_id, target_mod_id
    ) {
        return Some(value);
    }
    None
}

fn constructor_integer_for_registry(
    sources: &[JavaSource],
    class_name: &str,
    registry_name: &str,
) -> Option<i32> {
    let pattern = crate::parsing::regex_cache::cached_regex(&format!(
        r#"new\s+{}\s*\(\s*["']{}["']\s*,\s*(-?\d+)"#,
        regex::escape(class_name), regex::escape(registry_name)
    )).ok()?;
    sources.iter().find_map(|source| {
        pattern.captures(&source.text)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse().ok())
    })
}

fn scan_galaxy_portal_position(
    block: &BlockSource,
    sources: &[JavaSource],
    dimensions: &BTreeMap<String, String>,
    source_mod_id: &str,
    target_mod_id: &str,
) -> Option<LegacySameDimensionTeleport> {
    if !block.source_text.contains("getGalaxyTeleporter")
        || !(block.source_text.contains("func_70634_a") || block.source_text.contains("setPos"))
    {
        return None;
    }
    let bodies = named_method_bodies(&block.source_text, &["func_180639_a", "use", "useOn"]);
    let mut dimension = None;
    for method in bodies {
        for (condition, if_body, _) in if_else_bodies(&method) {
            if if_body.contains("getGalaxyTeleporter") {
                dimension = dimension_from_guard(&condition, dimensions, source_mod_id, target_mod_id)
                    .map(|value| value.0);
                break;
            }
        }
        if dimension.is_some() { break; }
    }
    let dimension = dimension?;
    let index = constructor_integer_for_registry(sources, &block.class_name, &block.registry_name)?;
    if index < 0 { return None; }
    let helper = sources.iter().find(|source| {
        source.path.file_stem().and_then(|value| value.to_str())
            .is_some_and(|name| normalized(name) == "galaxycoordinates")
    })?;
    let method = named_method_bodies(&helper.text, &["getGalaxyTeleporter"]).into_iter().next()?;
    let positions = crate::parsing::regex_cache::cached_regex(
        r"new\s+BlockPos\s*\(\s*(-?\d+)\s*,\s*(-?\d+)\s*,\s*(-?\d+)\s*\)"
    ).ok()?;
    let found = positions.captures_iter(&method).collect::<Vec<_>>();
    let selected = found.get(index as usize)?;
    Some(LegacySameDimensionTeleport {
        condition_dimension: dimension,
        destination_position: [
            selected.get(1)?.as_str().parse().ok()?,
            selected.get(2)?.as_str().parse().ok()?,
            selected.get(3)?.as_str().parse().ok()?,
        ],
    })
}

fn scan_labyrinth_grid(
    block: &BlockSource,
    sources: &[JavaSource],
    dimensions: &BTreeMap<String, String>,
    source_mod_id: &str,
    target_mod_id: &str,
) -> Option<LegacyRandomDimensionGrid> {
    let source = &block.source_text;
    if !(source.contains("roomRand_X") && source.contains("roomRand_Z")
        && source.contains("nextInt") && source.contains("transferEntityWithCoords"))
    {
        return None;
    }
    let portal_location = constructor_integer_for_registry(sources, &block.class_name, &block.registry_name)?;
    let bound = crate::parsing::regex_cache::cached_regex(r"\bint\s+bound\s*=\s*(\d+)\s*;").ok()?
        .captures(source)?.get(1)?.as_str().parse().ok()?;
    let base = crate::parsing::regex_cache::cached_regex(r"\(\s*(\d+)\s*\+\s*(\d+)\s*\*\s*roomRand_[XZ]\s*\)").ok()?;
    let base_match = base.captures(source)?;
    let coordinate_base = base_match.get(1)?.as_str().parse().ok()?;
    let coordinate_spacing = base_match.get(2)?.as_str().parse().ok()?;
    let equal_y = crate::parsing::regex_cache::cached_regex(r"roomRand_X\s*==\s*roomRand_Z\s*\)\s*\{\s*yPlace\s*=\s*\(double\)\s*(\d+)").ok()?
        .captures(source)?.get(1)?.as_str().parse().ok()?;
    let unequal_y = crate::parsing::regex_cache::cached_regex(r"else\s*\{\s*yPlace\s*=\s*\(double\)\s*(\d+)").ok()?
        .captures(source)?.get(1)?.as_str().parse().ok()?;
    let mid_dimension = dimension_from_expression(
        "DimensionInit.cartographerRealmMid", dimensions, source_mod_id, target_mod_id
    )?;
    let bottom_dimension = dimension_from_expression(
        "DimensionInit.cartographerRealmBot", dimensions, source_mod_id, target_mod_id
    )?;
    Some(LegacyRandomDimensionGrid {
        portal_location, mid_dimension, bottom_dimension, random_bound: bound,
        coordinate_base, coordinate_spacing, equal_y, unequal_y,
    })
}

fn scan_random_same_dimension_grid(block: &BlockSource) -> Option<LegacyRandomSameDimensionGrid> {
    let position_methods = ["func_70634_a", "setPos", "setPosition"];
    let random_declaration = crate::parsing::regex_cache::cached_regex(
        r"\bint\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*[^;]*?\.nextInt\s*\(\s*(\d+)\s*\)\s*;"
    ).ok()?;
    let equality = crate::parsing::regex_cache::cached_regex(r"\b([A-Za-z_$][A-Za-z0-9_$]*)\s*==\s*([A-Za-z_$][A-Za-z0-9_$]*)").ok()?;

    for method in named_method_bodies(
        &block.source_text,
        &["onBlockActivated", "func_180639_a", "use", "onUse", "useWithoutItem"],
    ) {
        for (condition, activation_body, _) in if_else_bodies(&method) {
            if !position_methods.iter().any(|name| activation_body.contains(name))
                || !activation_body.contains("nextInt")
            {
                continue;
            }
            if condition.contains("||") {
                continue;
            }
            let mut recognized_guard = false;
            let mut requires_not_sneaking = false;
            let mut valid_guard = true;
            for clause in condition.split("&&").map(str::trim) {
                let clause_lower = clause.to_ascii_lowercase();
                if clause_lower.contains("func_70093_af")
                    || clause_lower.contains("issneaking")
                    || clause_lower.contains("iscrouching")
                {
                    recognized_guard = true;
                    let if_branch_is_not_sneaking = clause_lower.trim_start().starts_with('!')
                        || clause_lower.contains("== false")
                        || clause_lower.contains("==false")
                        || clause_lower.contains("!= true")
                        || clause_lower.contains("!=true");
                    if !if_branch_is_not_sneaking {
                        valid_guard = false;
                        break;
                    }
                    requires_not_sneaking = true;
                } else if is_logical_server_guard(clause) {
                    recognized_guard = true;
                } else {
                    valid_guard = false;
                    break;
                }
            }
            if !recognized_guard || !valid_guard {
                continue;
            }

            let randoms = random_declaration.captures_iter(&activation_body)
                .filter_map(|capture| Some((
                    capture.get(1)?.as_str().to_owned(),
                    capture.get(2)?.as_str().parse::<i32>().ok()?,
                )))
                .collect::<Vec<_>>();
            if randoms.len() < 2 {
                continue;
            }

            let position_call = calls_named(&activation_body, &position_methods)
                .into_iter()
                .find(|(_, arguments)| arguments.len() == 3
                    && randoms.iter().any(|(name, _)| arguments[0].contains(name))
                    && randoms.iter().any(|(name, _)| arguments[2].contains(name)));
            let Some((_, arguments)) = position_call else {
                continue;
            };
            let Some((x_name, x_bound)) = randoms.iter()
                .find(|(name, _)| arguments[0].contains(name)).cloned() else {
                continue;
            };
            let Some((z_name, z_bound)) = randoms.iter()
                .find(|(name, _)| name != &x_name && arguments[2].contains(name)).cloned() else {
                continue;
            };
            let coordinate = |expression: &str, variable: &str| -> Option<(i32, i32)> {
                let pattern = crate::parsing::regex_cache::cached_regex(&format!(
                    r"(?is)(-?\d+)(?:\.0+)?[fFdD]?\s*\+\s*(?:\(\s*(?:double|float|int)\s*\)\s*)?\(?\s*(\d+)\s*\*\s*{}\b",
                    regex::escape(variable)
                )).ok()?;
                let capture = pattern.captures(expression)?;
                Some((
                    capture.get(1)?.as_str().parse().ok()?,
                    capture.get(2)?.as_str().parse().ok()?,
                ))
            };
            let Some((coordinate_base_x, coordinate_spacing_x)) =
                coordinate(&arguments[0], &x_name) else { continue };
            let Some((coordinate_base_z, coordinate_spacing_z)) =
                coordinate(&arguments[2], &z_name) else { continue };

            let y_identifier = crate::parsing::regex_cache::cached_regex(r"([A-Za-z_$][A-Za-z0-9_$]*)\s*$").ok()?;
            let Some(y_variable) = y_identifier.captures(&arguments[1])
                .and_then(|capture| capture.get(1)).map(|value| value.as_str()) else {
                continue;
            };
            let y_assignment = |body: &str| -> Option<i32> {
                let pattern = crate::parsing::regex_cache::cached_regex(&format!(
                    r"\b{}\s*=\s*(?:\(\s*(?:double|float|int)\s*\)\s*)?(-?\d+)(?:\.0+)?[fFdD]?",
                    regex::escape(y_variable)
                )).ok()?;
                pattern.captures(body)?.get(1)?.as_str().parse().ok()
            };
            let mut y_values = None;
            for (y_condition, equal_body, unequal_body) in if_else_bodies(&activation_body) {
                let Some(pair) = equality.captures(&y_condition) else { continue };
                let left = pair.get(1)?.as_str();
                let right = pair.get(2)?.as_str();
                if !((left == x_name && right == z_name) || (left == z_name && right == x_name)) {
                    continue;
                }
                let Some(unequal_body) = unequal_body.as_deref() else { continue };
                if let (Some(equal_y), Some(unequal_y)) =
                    (y_assignment(&equal_body), y_assignment(unequal_body))
                {
                    y_values = Some((equal_y, unequal_y));
                    break;
                }
            }
            let Some((equal_y, unequal_y)) = y_values else {
                continue;
            };
            return Some(LegacyRandomSameDimensionGrid {
                random_bound_x: x_bound,
                random_bound_z: z_bound,
                coordinate_base_x,
                coordinate_spacing_x,
                coordinate_base_z,
                coordinate_spacing_z,
                equal_y,
                unequal_y,
                requires_not_sneaking,
            });
        }
    }
    None
}

fn scan_jump_routes(
    block: &BlockSource,
    sources: &[JavaSource],
    dimensions: &BTreeMap<String, String>,
    source_mod_id: &str,
    target_mod_id: &str,
) -> (Vec<LegacyJumpTeleport>, Vec<String>) {
    let mut routes = Vec::new();
    let mut warnings = Vec::new();
    let field_pattern = crate::parsing::regex_cache::cached_regex(r"BlockInit\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)").ok();
    for event_source in sources.iter().filter(|source| source.text.contains("LivingJumpEvent")) {
        for event_body in named_method_bodies(&event_source.text, &["onPlayerJump", "onLivingJump"]) {
            for (trigger_condition, trigger_body, _) in if_else_bodies(&event_body) {
                if !trigger_body.contains("transferEntity") { continue; }
                let fields = field_pattern.as_ref().map(|regex| {
                    regex.captures_iter(&trigger_condition)
                        .filter_map(|capture| capture.get(1).map(|value| normalized(value.as_str())))
                        .collect::<Vec<_>>()
                }).unwrap_or_default();
                if !fields.iter().any(|field| {
                    field == &normalized(&block.registry_name) || field == &normalized(&block.class_name)
                }) { continue; }
                let max_below = trigger_condition.split("||").map(|clause| {
                    clause.matches("func_177977_b()").count().max(clause.matches(".below()").count())
                }).max().unwrap_or(1).max(1);
                for (condition, if_body, else_body) in if_else_bodies(&trigger_body) {
                    let Some(test) = dimension_from_guard(&condition, dimensions, source_mod_id, target_mod_id) else {
                        if if_body.contains("transferEntity")
                            || else_body.as_deref().is_some_and(|body| body.contains("transferEntity"))
                        {
                            warnings.push(format!("A jump-triggered transfer for {} has an unsupported condition and was withheld.", block.registry_name));
                        }
                        continue;
                    };
                    for route in parse_transfer_routes(
                        &if_body, sources, dimensions, source_mod_id, target_mod_id, Some(test.clone())
                    ) {
                        routes.push(LegacyJumpTeleport { block_below_distance: max_below, route });
                    }
                    if let Some(else_body) = else_body.as_deref() {
                        for route in parse_transfer_routes(
                            else_body, sources, dimensions, source_mod_id, target_mod_id,
                            Some((test.0.clone(), !test.1))
                        ) {
                            routes.push(LegacyJumpTeleport { block_below_distance: max_below, route });
                        }
                    }
                }
            }
        }
    }
    routes.sort_by(|a, b| a.block_below_distance.cmp(&b.block_below_distance)
        .then(a.route.destination_dimension.cmp(&b.route.destination_dimension)));
    routes.dedup();
    warnings.sort();
    warnings.dedup();
    (routes, warnings)
}


fn scan_dimensionalizer_puzzle(
    block: &BlockSource,
    sources: &[JavaSource],
    dimensions: &BTreeMap<String, String>,
    source_mod_id: &str,
    target_mod_id: &str,
) -> Option<LegacyDimensionalizerPuzzle> {
    let source = &block.source_text;
    if !source.contains("MapProgress") || !source.contains("BlockLaunchCoordinator")
        || !source.contains("MapSouth") || !source.contains("transferEntityWithCoords")
    {
        return None;
    }
    let item_init = sources.iter().find(|entry| entry.path.file_name()
        .and_then(|value| value.to_str()).is_some_and(|name| name.eq_ignore_ascii_case("ItemInit.java")))?;
    let block_init = sources.iter().find(|entry| entry.path.file_name()
        .and_then(|value| value.to_str()).is_some_and(|name| name.eq_ignore_ascii_case("BlockInit.java")))?;
    let map_pattern = crate::parsing::regex_cache::cached_regex(
        r#"([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*new\s+ItemComplexLostMap\s*\(\s*["']([^"']+)["']"#
    ).ok()?;
    let mut map_items = map_pattern.captures_iter(&item_init.text)
        .filter_map(|capture| capture.get(2).map(|value| value.as_str().to_owned()))
        .collect::<Vec<_>>();
    map_items.sort();
    map_items.dedup();
    if map_items.is_empty() { return None; }
    let token_item = crate::parsing::regex_cache::cached_regex(r#"mazeToken\s*=\s*new\s+\w+\s*\(\s*["']([^"']+)["']"#).ok()?
        .captures(&item_init.text)?.get(1)?.as_str().to_owned();
    let map_progress_value = crate::parsing::regex_cache::cached_regex(r#"MapProgress["']?\s*\)?\s*==\s*(\d+)"#).ok()?
        .captures(source)?.get(1)?.as_str().parse().ok()?;
    let tag_pattern = crate::parsing::regex_cache::cached_regex(r#"["'](Map(?:South|North|East|West))["']"#).ok()?;
    let mut goal_tags = Vec::new();
    for tag in tag_pattern.captures_iter(source).filter_map(|capture| capture.get(1)) {
        let value = tag.as_str().to_owned();
        if !goal_tags.contains(&value) { goal_tags.push(value); }
    }
    let mut ordered = Vec::new();
    for tag in ["MapSouth", "MapNorth", "MapEast", "MapWest"] {
        if goal_tags.iter().any(|value| value == tag) { ordered.push(tag.to_owned()); }
    }
    if ordered.len() != 4 { return None; }

    let coordinator_pattern = crate::parsing::regex_cache::cached_regex(
        r#"new\s+BlockLaunchCoordinator\s*\(\s*["']([^"']+)["']\s*,\s*(-?\d+)\s*,\s*(-?\d+)\s*\)"#
    ).ok()?;
    let mut coordinators = coordinator_pattern.captures_iter(&block_init.text)
        .filter_map(|capture| Some(LegacyCoordinatorBlock {
            registry_name: capture.get(1)?.as_str().to_owned(),
            color: capture.get(2)?.as_str().parse().ok()?,
            shape: capture.get(3)?.as_str().parse().ok()?,
        })).collect::<Vec<_>>();
    coordinators.sort_by(|a,b| a.registry_name.cmp(&b.registry_name));
    coordinators.dedup_by(|a,b| a.registry_name == b.registry_name);
    if coordinators.is_empty() { return None; }

    let row_length = crate::parsing::regex_cache::cached_regex(r"j\s*<\s*(\d+)").ok()?
        .captures(source)?.get(1)?.as_str().parse().ok()?;
    let row_half_span = crate::parsing::regex_cache::cached_regex(r"-\s*(\d+)\s*\+\s*j").ok()?
        .captures(source)?.get(1)?.as_str().parse().ok()?;
    let row_distance = crate::parsing::regex_cache::cached_regex(r"\?\s*(\d+)\s*:\s*-\s*\d+").ok()?
        .captures(source)?.get(1)?.as_str().parse().ok()?;
    let (_, arguments) = calls_named(source, &["transferEntityWithCoords"]).into_iter().next()?;
    if arguments.len() < 5 { return None; }
    let destination_dimension = dimension_from_expression(
        &arguments[1], dimensions, source_mod_id, target_mod_id
    )?;
    let coordinate = |expression: &str| -> Option<i32> {
        crate::parsing::regex_cache::cached_regex(r"-?\d+").ok()?.find(expression)?.as_str().parse().ok()
    };
    let destination_position = [
        coordinate(&arguments[2])?, coordinate(&arguments[3])?, coordinate(&arguments[4])?
    ];
    Some(LegacyDimensionalizerPuzzle {
        map_items,
        token_item,
        map_progress_tag: "MapProgress".to_owned(),
        map_progress_value,
        goal_tags: ordered,
        coordinators,
        destination_dimension,
        destination_position,
        row_length,
        row_half_span,
        row_distance,
        requires_not_sneaking: source.contains("func_70093_af"),
    })
}


fn constructor_argument_lists(sources: &[JavaSource], class_name: &str) -> Vec<Vec<String>> {
    let wanted = normalized(class_name.rsplit('.').next().unwrap_or(class_name));
    let Ok(constructor) = crate::parsing::regex_cache::cached_regex(r"\bnew\s+([A-Za-z_$][A-Za-z0-9_$.]*)\s*\(") else {
        return Vec::new();
    };
    let mut arguments = Vec::new();
    for source in sources {
        let source_text = crate::source::java::strip_java_comments(&source.text);
        for capture in constructor.captures_iter(&source_text) {
            let Some(raw_class) = capture.get(1).map(|value| value.as_str()) else { continue; };
            if normalized(raw_class.rsplit('.').next().unwrap_or(raw_class)) != wanted {
                continue;
            }
            let Some(matched) = capture.get(0) else { continue; };
            let open = matched.end().saturating_sub(1);
            if let Ok((raw_arguments, _)) = extract_balanced(&source_text, open, '(', ')') {
                arguments.push(split_top_level(&raw_arguments, ','));
            }
        }
    }
    arguments
}

fn first_string_literal(expression: &str) -> Option<String> {
    let pattern = crate::parsing::regex_cache::cached_regex(r#""([^"]+)""#).ok()?;
    pattern.captures(expression)?.get(1).map(|value| value.as_str().to_owned())
}

fn integer_literal(expression: &str) -> Option<i32> {
    let pattern = crate::parsing::regex_cache::cached_regex(
        r"^\s*(?:\(\s*(?:int|short|byte|long)\s*\)\s*)?(-?\d+)\s*[lLfFdD]?\s*$"
    ).ok()?;
    pattern.captures(expression)?.get(1)?.as_str().parse().ok()
}

fn scan_tiered_security_gate(
    block: &BlockSource,
    sources: &[JavaSource],
    potion_fields: &BTreeMap<String, String>,
) -> Option<LegacyTieredGatePlan> {
    let source = crate::source::java::strip_java_comments(&block.source_text);
    let pass_type_pattern =
        crate::parsing::regex_cache::cached_regex(r"\binstanceof\s+([A-Za-z_$][A-Za-z0-9_$.]*)").ok()?;
    let pass_type = pass_type_pattern.captures(&source)?.get(1)?.as_str();
    let pass_class = pass_type.rsplit('.').next().unwrap_or(pass_type);

    // Recover the pass-level getter and the gate field it is compared against.
    // The parser deliberately recognizes behavior, not LIS-specific class names.
    let getter_pattern = crate::parsing::regex_cache::cached_regex(
        r"\b([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*\("
    ).ok()?;
    // Do not assume the first method-valued assignment belongs to the pass:
    // decompiled hooks often read the held item before reading the pass tier.
    // Select the getter whose result is actually compared with the gate's tier.
    let (pass_level_variable, level_getter, level_field) = getter_pattern
        .captures_iter(&source)
        .find_map(|getter| {
            let variable = getter.get(1)?.as_str();
            let method = getter.get(2)?.as_str();
            let comparison_pattern = crate::parsing::regex_cache::cached_regex(&format!(
                r"\b{}\s*>=\s*this\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)",
                regex::escape(variable)
            )).ok()?;
            let field = comparison_pattern.captures(&source)?.get(1)?.as_str().to_owned();
            Some((variable.to_owned(), method.to_owned(), field))
        })?;

    let wanted_block_id = block.registry_name.rsplit(':').next().unwrap_or(&block.registry_name);
    let gate_arguments = constructor_argument_lists(sources, &block.class_name)
        .into_iter()
        .find(|arguments| {
            arguments.first()
                .and_then(|value| first_string_literal(value))
                .is_some_and(|registry| normalized(&registry) == normalized(wanted_block_id))
        })?;
    let required_level = integer_literal(gate_arguments.get(1)?)?;

    let mut qualifying_pass_items = Vec::new();
    for arguments in constructor_argument_lists(sources, pass_class) {
        if arguments.len() < 2 { continue; }
        let Some(registry_name) = first_string_literal(&arguments[0]) else { continue; };
        let Some(pass_level) = integer_literal(&arguments[1]) else { continue; };
        if pass_level >= required_level {
            qualifying_pass_items.push(
                registry_name.rsplit(':').next().unwrap_or(&registry_name).to_owned()
            );
        }
    }
    // Also read the common (registry name, numeric tier) constructor form directly.
    // This intentionally avoids parsing the rest of an argument list, which may
    // contain decompiler-specific nested expressions unrelated to the pass level.
    let pass_constructor = crate::parsing::regex_cache::cached_regex(&format!(
        r#"(?is)\bnew\s+(?:[A-Za-z_$][A-Za-z0-9_$.]*\.)?{}\s*\(\s*"([^"]+)"\s*,\s*(-?\d+)\b"#,
        regex::escape(pass_class)
    )).ok()?;
    for source in sources {
        let stripped = crate::source::java::strip_java_comments(&source.text);
        for capture in pass_constructor.captures_iter(&stripped) {
            let Some(registry_name) = capture.get(1).map(|value| value.as_str()) else { continue; };
            let Some(pass_level) = capture.get(2).and_then(|value| value.as_str().parse::<i32>().ok()) else { continue; };
            if pass_level >= required_level {
                qualifying_pass_items.push(
                    registry_name.rsplit(':').next().unwrap_or(registry_name).to_owned()
                );
            }
        }
    }
    qualifying_pass_items.sort();
    qualifying_pass_items.dedup();
    if qualifying_pass_items.is_empty() { return None; }

    let effect_call = calls_named(&source, &["PotionEffect"])
        .into_iter()
        .find(|(_, arguments)| arguments.len() >= 3)?;
    let effect_reference = &effect_call.1[0];
    let field_pattern = crate::parsing::regex_cache::cached_regex(
        r"\b[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)\b"
    ).ok()?;
    let effect_field_name = field_pattern.captures(effect_reference)?
        .get(1)?.as_str().to_owned();
    let effect_registry_name = potion_fields.get(&effect_field_name)?
        .rsplit(':').next()?.to_ascii_lowercase();
    let effect_duration = integer_literal(&effect_call.1[1])?.try_into().ok()?;
    let effect_amplifier = if effect_call.1[2].contains(level_field.as_str()) {
        required_level
    } else {
        integer_literal(&effect_call.1[2])?
    };
    if level_getter.is_empty() { return None; }

    Some(LegacyTieredGatePlan {
        required_level,
        qualifying_pass_items,
        effect_registry_name,
        effect_field_name,
        effect_duration,
        effect_amplifier,
    })
}

pub fn scan_legacy_block_actions(
    roots: &[PathBuf],
    blocks: &[BlockSource],
    source_mod_id: &str,
    target_mod_id: &str,
) -> Vec<LegacyBlockActionPlan> {
    if blocks.is_empty() {
        return Vec::new();
    }
    let sources = java_sources(roots);
    let dimensions = dimension_registrations(&sources, source_mod_id, target_mod_id);
    let potion_fields = crate::conversion::combat::potion_effects::discover_potion_field_registry_names(
        roots, &BTreeMap::new()
    );
    let mut actions = Vec::new();
    for block in blocks {
        let (mut use_routes, mut warnings) = scan_block_use_routes(
            block,
            &sources,
            &dimensions,
            source_mod_id,
            target_mod_id,
        );
        let (jump_routes, jump_warnings) = scan_jump_routes(
            block, &sources, &dimensions, source_mod_id, target_mod_id
        );
        warnings.extend(jump_warnings);
        let same_dimension_teleport = scan_galaxy_portal_position(
            block, &sources, &dimensions, source_mod_id, target_mod_id
        );
        let random_dimension_grid = scan_labyrinth_grid(
            block, &sources, &dimensions, source_mod_id, target_mod_id
        );
        let random_same_dimension_grid = scan_random_same_dimension_grid(block);
        let dimensionalizer_puzzle = scan_dimensionalizer_puzzle(
            block, &sources, &dimensions, source_mod_id, target_mod_id
        );
        let security_gate = scan_tiered_security_gate(block, &sources, &potion_fields);
        use_routes.sort_by(|a, b| {
            a.condition_dimension
                .cmp(&b.condition_dimension)
                .then(a.condition_matches_dimension.cmp(&b.condition_matches_dimension))
                .then(a.destination_dimension.cmp(&b.destination_dimension))
        });
        use_routes.dedup();
        if use_routes.is_empty()
            && jump_routes.is_empty()
            && same_dimension_teleport.is_none()
            && random_dimension_grid.is_none()
            && random_same_dimension_grid.is_none()
            && dimensionalizer_puzzle.is_none()
            && security_gate.is_none()
            && warnings.is_empty()
        {
            continue;
        }
        actions.push(LegacyBlockActionPlan {
            registry_name: block.registry_name.clone(),
            block_class: block.class_name.clone(),
            source_path: block.source_path.clone(),
            use_routes,
            jump_routes,
            same_dimension_teleport,
            random_dimension_grid,
            random_same_dimension_grid,
            dimensionalizer_puzzle,
            security_gate,
            warnings,
        });
    }
    actions.sort_by(|a, b| {
        a.registry_name
            .cmp(&b.registry_name)
            .then(a.block_class.cmp(&b.block_class))
    });
    actions
}

fn source_item_for_field<'a>(
    field: &str,
    equipment: &'a [EquipmentSource],
) -> Option<&'a EquipmentSource> {
    let wanted = normalized(field);
    equipment.iter().find(|item| {
        normalized(&item.registry_name) == wanted
            || normalized(&item.class_name) == wanted
    })
}

fn block_registry_id(field: &str) -> Option<String> {
    let upper = field.to_ascii_uppercase();
    let resolved = match upper.as_str() {
        "FIELD_189877_DF" => "MAGMA",
        "FIELD_150350_A" => "AIR",
        "FIELD_150348_B" => "STONE",
        _ if !upper.starts_with("FIELD_") => upper.as_str(),
        _ => return None,
    };
    Some(format!("minecraft:{}", resolved.to_ascii_lowercase()))
}

fn parse_break_action(
    body: &str,
    sources: &[JavaSource],
    dimensions: &BTreeMap<String, String>,
    source_mod_id: &str,
    target_mod_id: &str,
) -> Option<LegacyBlockBreakTeleport> {
    if !body.contains("setCanceled(true)") && !body.contains("setCanceled (true)") {
        return None;
    }
    let calls = calls_named(body, &["transferEntity", "transferEntityWithCoords"]);
    let (_, arguments) = calls.first()?;
    if arguments.len() < 2 { return None; }
    let destination_dimension = dimension_from_expression(
        &arguments[1], dimensions, source_mod_id, target_mod_id
    )?;
    let source_dimension = dimension_condition(
        body, dimensions, source_mod_id, target_mod_id
    ).map(|value| value.0).or_else(|| {
        let biome = crate::parsing::regex_cache::cached_regex(r"\b(?:DimensionInit|[A-Za-z_$][A-Za-z0-9_$]*Init)\s*\.\s*(biome[A-Za-z_$][A-Za-z0-9_$]*)").ok()?;
        let field = biome.captures(body)?.get(1)?.as_str();
        dimension_from_expression(
            &format!("DimensionInit.{field}"), dimensions, source_mod_id, target_mod_id
        )
    });
    let block = crate::parsing::regex_cache::cached_regex(r"\bBlocks\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)").ok()?
        .captures(body).and_then(|capture| capture.get(1))
        .and_then(|field| block_registry_id(field.as_str()));
    let destination_position = if calls.first().is_some_and(|(name, _)| name == "transferEntityWithCoords") {
        resolve_block_position(body, arguments, sources)
    } else {
        None
    };
    Some(LegacyBlockBreakTeleport {
        source_dimension,
        required_block: block,
        destination_dimension,
        destination_position,
        cancel_event: true,
    })
}

fn contains_lava_contact(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    lower.contains("isinlava")
        || (lower.contains("isinsideofmaterial")
            && (lower.contains("material.lava") || lower.contains("field_151587_i")))
        || (lower.contains("getmaterial")
            && (lower.contains("material.lava") || lower.contains("field_151587_i")))
        || lower.contains("blocks.lava")
        || lower.contains("blocks.flowing_lava")
        || lower.contains("field_150353_l")
        || lower.contains("field_150356_k")
}

fn parse_lava_contact(
    body: &str,
    sources: &[JavaSource],
    dimensions: &BTreeMap<String, String>,
    source_mod_id: &str,
    target_mod_id: &str,
) -> Option<LegacyFluidContactTeleport> {
    if !contains_lava_contact(body) {
        return None;
    }
    let calls = calls_named(body, &["transferEntity", "transferEntityWithCoords"]);
    let (name, arguments) = calls.first()?;
    if arguments.len() < 2 {
        return None;
    }
    let destination_expression = resolve_local_initializer(body, &arguments[1]);
    let destination_dimension = dimension_from_expression(
        &destination_expression, dimensions, source_mod_id, target_mod_id
    )?;
    let source_dimension = if_else_bodies(body).iter().find_map(|(condition, _, _)| {
        if condition.contains("||") {
            return None;
        }
        condition.split("&&").find_map(|clause| {
            dimension_condition(clause, dimensions, source_mod_id, target_mod_id)
                .map(|(dimension, matches)| if matches { Some(dimension) } else { None })
                .flatten()
        })
    });
    let destination_position = if name == "transferEntityWithCoords" {
        resolve_block_position(body, arguments, sources)
    } else {
        None
    };
    Some(LegacyFluidContactTeleport {
        source_dimension,
        fluid: "lava".to_owned(),
        destination_dimension,
        destination_position,
    })
}

fn add_or_merge_action(
    actions: &mut BTreeMap<String, LegacyItemActionPlan>,
    item: &EquipmentSource,
    mut use_routes: Vec<LegacyTeleportRoute>,
    block_break: Option<LegacyBlockBreakTeleport>,
    fluid_contact: Option<LegacyFluidContactTeleport>,
) {
    use_routes.sort_by(|a, b| {
        a.condition_dimension.cmp(&b.condition_dimension)
            .then(a.condition_matches_dimension.cmp(&b.condition_matches_dimension))
            .then(a.destination_dimension.cmp(&b.destination_dimension))
    });
    use_routes.dedup();
    let action = actions.entry(item.registry_name.clone()).or_insert_with(|| LegacyItemActionPlan {
        registry_name: item.registry_name.clone(),
        item_class: item.class_name.clone(),
        source_path: item.source_path.clone(),
        use_routes: Vec::new(),
        block_break: None,
        fluid_contact_routes: Vec::new(),
        warnings: Vec::new(),
    });
    action.use_routes.extend(use_routes);
    action.use_routes.sort_by(|a, b| {
        a.condition_dimension.cmp(&b.condition_dimension)
            .then(a.condition_matches_dimension.cmp(&b.condition_matches_dimension))
            .then(a.destination_dimension.cmp(&b.destination_dimension))
    });
    action.use_routes.dedup();
    if block_break.is_some() { action.block_break = block_break; }
    if let Some(route) = fluid_contact {
        if !action.fluid_contact_routes.contains(&route) {
            action.fluid_contact_routes.push(route);
        }
    }
}

pub fn scan_legacy_item_actions(
    roots: &[PathBuf],
    equipment: &[EquipmentSource],
    source_mod_id: &str,
    target_mod_id: &str,
) -> Vec<LegacyItemActionPlan> {
    if equipment.is_empty() { return Vec::new(); }
    let sources = java_sources(roots);
    let dimensions = dimension_registrations(&sources, source_mod_id, target_mod_id);
    let mut actions = BTreeMap::<String, LegacyItemActionPlan>::new();

    for item in equipment {
        let (use_routes, use_warnings) = parse_item_use_routes(
            item, &sources, &dimensions, source_mod_id, target_mod_id
        );
        if !use_routes.is_empty() || !use_warnings.is_empty() {
            add_or_merge_action(&mut actions, item, use_routes, None, None);
            if let Some(action) = actions.get_mut(&item.registry_name) {
                action.warnings.extend(use_warnings);
                action.warnings.sort();
                action.warnings.dedup();
            }
        }
    }

    // Item update hooks can implement fluid-triggered travel without any block
    // interaction event. Scan the item itself as well as event subscribers.
    for item in equipment {
        for body in all_method_bodies(&item.source_text) {
            if let Some(route) = parse_lava_contact(
                &body, &sources, &dimensions, source_mod_id, target_mod_id
            ) {
                add_or_merge_action(&mut actions, item, Vec::new(), None, Some(route));
            }
        }
    }

    for source in &sources {
        for body in all_method_bodies(&source.text) {
            if let Some(route) = parse_lava_contact(
                &body, &sources, &dimensions, source_mod_id, target_mod_id
            ) {
                let field_re = crate::parsing::regex_cache::cached_regex(
                    r"\b[A-Za-z_$][A-Za-z0-9_$]*Init\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)"
                ).unwrap();
                let mut matched = Vec::new();
                for capture in field_re.captures_iter(&body) {
                    let Some(field) = capture.get(1) else { continue };
                    if let Some(item) = source_item_for_field(field.as_str(), equipment) {
                        matched.push(item);
                    }
                }
                matched.sort_by(|a, b| a.registry_name.cmp(&b.registry_name));
                matched.dedup_by(|a, b| a.registry_name == b.registry_name);
                for item in matched {
                    add_or_merge_action(
                        &mut actions, item, Vec::new(), None, Some(route.clone())
                    );
                }
            }
        }
    }

    for source in &sources {
        let looks_like_break_handler = source.text.contains("BlockEvent.BreakEvent")
            || source.text.contains("BlockEvent$BreakEvent");
        if !looks_like_break_handler { continue; }
        for body in all_method_bodies(&source.text) {
            if !body.contains("transferEntity") || !body.contains("setCanceled") { continue; }
            let Some(block_break) = parse_break_action(
                &body, &sources, &dimensions, source_mod_id, target_mod_id
            ) else { continue };
            let field_re = crate::parsing::regex_cache::cached_regex(r"\b[A-Za-z_$][A-Za-z0-9_$]*Init\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)").unwrap();
            let mut matched = Vec::new();
            for capture in field_re.captures_iter(&body) {
                let Some(field) = capture.get(1) else { continue };
                if let Some(item) = source_item_for_field(field.as_str(), equipment) {
                    matched.push(item);
                }
            }
            matched.sort_by(|a, b| a.registry_name.cmp(&b.registry_name));
            matched.dedup_by(|a, b| a.registry_name == b.registry_name);
            for item in matched {
                add_or_merge_action(
                    &mut actions, item, Vec::new(), Some(block_break.clone()), None
                );
            }
        }
    }

    actions.into_values().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn equipment(class_name: &str, id: &str, source: &str) -> EquipmentSource {
        EquipmentSource {
            class_name: class_name.to_owned(),
            superclass: "Item".to_owned(),
            registry_name: id.to_owned(),
            element_type: "item".to_owned(),
            tool_type: None,
            source_path: format!("{class_name}.java"),
            source_text: source.to_owned(),
        }
    }

    #[test]
    fn recovers_dimension_toggle_and_static_entry_coordinates_from_item_use() {
        let temp = tempdir().unwrap();
        fs::create_dir_all(temp.path()).unwrap();
        fs::write(temp.path().join("DimensionInit.java"), r#"
            class DimensionInit {
                static DimensionType nonexistence;
                static void register() {
                    nonexistence = DimensionType.register("lostinfinity:nonexistence", "_nonexistence", 7, WorldProviderNonexistence.class, false);
                }
            }
        "#).unwrap();
        fs::write(temp.path().join("GalaxyCoordinates.java"), r#"
            class GalaxyCoordinates {
                static BlockPos galaxyDungeonEntry() { return new BlockPos(776, 41, 348); }
            }
        "#).unwrap();
        let item = equipment("ItemGalaxyBeacon", "galaxybeacon", r#"
            class ItemGalaxyBeacon extends Item {
                public ActionResult<ItemStack> func_77659_a(World worldIn, EntityPlayer playerIn, EnumHand handIn) {
                    if (!worldIn.provider.getDimensionType().equals(DimensionInit.nonexistence)) {
                        BlockPos teleport = GalaxyCoordinates.galaxyDungeonEntry();
                        DimensionActivator.transferEntityWithCoords(playerIn, DimensionInit.nonexistence,
                            (double)teleport.getX(), (double)teleport.getY(), (double)teleport.getZ());
                    } else {
                        DimensionActivator.transferEntity(playerIn, DimensionType.OVERWORLD);
                    }
                    return null;
                }
            }
        "#);
        let actions = scan_legacy_item_actions(
            &[temp.path().to_path_buf()], &[item], "lostinfinity", "lostinfinity"
        );
        assert_eq!(actions.len(), 1);
        assert_eq!(actions[0].use_routes.len(), 2);
        assert!(actions[0].use_routes.iter().any(|route| {
            route.destination_dimension == "lostinfinity:nonexistence"
                && route.destination_position == Some([776, 41, 348])
                && route.condition_matches_dimension == Some(false)
        }));
        assert!(actions[0].use_routes.iter().any(|route| {
            route.destination_dimension == "minecraft:overworld"
                && route.destination_position.is_none()
                && route.condition_matches_dimension == Some(true)
        }));
    }

    #[test]
    fn links_break_event_to_registered_tool_and_recovers_block_dimension() {
        let temp = tempdir().unwrap();
        fs::create_dir_all(temp.path()).unwrap();
        fs::write(temp.path().join("DimensionInit.java"), r#"
            class DimensionInit {
                static DimensionType nonexistence;
                static Biome biomeNonexistence;
                static void register() {
                    nonexistence = DimensionType.register("lostinfinity:nonexistence", "_nonexistence", 7, WorldProviderNonexistence.class, false);
                }
            }
        "#).unwrap();
        fs::write(temp.path().join("EventsDimensional.java"), r#"
            class EventsDimensional {
                @SubscribeEvent
                public void celestialArenaProt(BlockEvent.BreakEvent event) {
                    if (event.getWorld().getBiome(event.getPos()).equals(DimensionInit.biomeNonexistence)
                        && event.getState().getBlock().equals(Blocks.field_189877_df)) {
                        ItemStack held = event.getPlayer().getHeldItemMainhand();
                        if (!held.isEmpty() && held.getItem().equals(ItemInit.forgeFirePickaxe)) {
                            DimensionActivator.transferEntity(event.getPlayer(), DimensionType.OVERWORLD);
                            event.setCanceled(true);
                        }
                    }
                }
            }
        "#).unwrap();
        let item = equipment("ItemForgefirePickaxe", "forgefirepickaxe", "class ItemForgefirePickaxe extends ItemPickaxe {}");
        let actions = scan_legacy_item_actions(
            &[temp.path().to_path_buf()], &[item], "lostinfinity", "lostinfinity"
        );
        assert_eq!(actions.len(), 1);
        let action = actions[0].block_break.as_ref().unwrap();
        assert_eq!(action.source_dimension.as_deref(), Some("lostinfinity:nonexistence"));
        assert_eq!(action.required_block.as_deref(), Some("minecraft:magma"));
        assert_eq!(action.destination_dimension, "minecraft:overworld");
        assert!(action.cancel_event);
    }

    #[test]
    fn recovers_lava_contact_transfer_for_held_forgefire_pickaxe() {
        let temp = tempdir().unwrap();
        fs::create_dir_all(temp.path()).unwrap();
        fs::write(temp.path().join("DimensionInit.java"), r#"
            class DimensionInit {
                static DimensionType nonexistence;
                static void register() {
                    nonexistence = DimensionType.register("lostinfinity:nonexistence", "_nonexistence", 7, WorldProviderNonexistence.class, false);
                }
            }
        "#).unwrap();
        fs::write(temp.path().join("EventsDimensional.java"), r#"
            class EventsDimensional {
                @SubscribeEvent
                public void enterNonexistence(LivingEvent.LivingUpdateEvent event) {
                    EntityPlayer player = event.getEntityLiving();
                    if (player.isInLava() && player.world.provider.getDimensionType().equals(DimensionType.OVERWORLD)) {
                        if (player.getHeldItemMainhand().getItem().equals(ItemInit.forgeFirePickaxe)) {
                            DimensionActivator.transferEntity(player, DimensionInit.nonexistence);
                        }
                    }
                }
            }
        "#).unwrap();
        let item = equipment(
            "ItemForgefirePickaxe",
            "forgefirepickaxe",
            "class ItemForgefirePickaxe extends ItemPickaxe {}"
        );
        let actions = scan_legacy_item_actions(
            &[temp.path().to_path_buf()], &[item], "lostinfinity", "lostinfinity"
        );
        assert_eq!(actions.len(), 1);
        let route = actions[0].fluid_contact_routes.first().unwrap();
        assert_eq!(route.fluid, "lava");
        assert_eq!(route.source_dimension.as_deref(), Some("minecraft:overworld"));
        assert_eq!(route.destination_dimension, "lostinfinity:nonexistence");
        assert!(actions[0].block_break.is_none());
    }

    fn block_source(class_name: &str, id: &str, source: &str) -> BlockSource {
        BlockSource {
            class_name: class_name.to_owned(),
            superclass: "Block".to_owned(),
            registry_name: id.to_owned(),
            source_path: format!("{class_name}.java"),
            source_text: source.to_owned(),
        }
    }

    #[test]
    fn recovers_dimension_portal_block_activation_and_static_destination() {
        let temp = tempdir().unwrap();
        fs::create_dir_all(temp.path()).unwrap();
        fs::write(temp.path().join("DimensionInit.java"), r#"
            class DimensionInit {
                static DimensionType nonexistence;
                static void register() {
                    nonexistence = DimensionType.register("lostinfinity:nonexistence", "_nonexistence", 7, WorldProviderNonexistence.class, false);
                }
            }
        "#).unwrap();
        let block = block_source("BlockGalaxyPortal", "galaxy_portal", r#"
            class BlockGalaxyPortal extends Block {
                public boolean onBlockActivated(World world, BlockPos pos, EntityPlayer player) {
                    if (world.provider.getDimensionType().equals(DimensionInit.nonexistence)) {
                        DimensionActivator.transferEntityWithCoords(player, DimensionInit.nonexistence, 776, 41, 348);
                    }
                    return true;
                }
            }
        "#);
        let actions = scan_legacy_block_actions(
            &[temp.path().to_path_buf()],
            &[block],
            "lostinfinity",
            "converted",
        );
        assert_eq!(actions.len(), 1);
        assert_eq!(actions[0].registry_name, "galaxy_portal");
        assert_eq!(actions[0].use_routes.len(), 1);
        assert_eq!(actions[0].use_routes[0].destination_dimension, "converted:nonexistence");
        assert_eq!(actions[0].use_routes[0].destination_position, Some([776, 41, 348]));
        assert_eq!(actions[0].use_routes[0].condition_matches_dimension, Some(true));
    }

    #[test]
    fn recovers_crouch_sensitive_labyrinth_gate_exit_to_overworld() {
        let temp = tempdir().unwrap();
        fs::create_dir_all(temp.path()).unwrap();
        let block = block_source("BlockLabGate", "lab_gate", r#"
            class BlockLabGate extends BlockBasic {
                public boolean func_180639_a(World worldIn, BlockPos pos, IBlockState state,
                    EntityPlayer playerIn, EnumHand hand, EnumFacing facing,
                    float hitX, float hitY, float hitZ) {
                    if (!playerIn.func_70093_af()) {
                        DimensionActivator.transferEntity(playerIn, DimensionType.OVERWORLD);
                    }
                    return true;
                }
            }
        "#);
        let actions = scan_legacy_block_actions(
            &[temp.path().to_path_buf()], &[block], "lostinfinity", "converted"
        );
        assert_eq!(actions.len(), 1);
        assert_eq!(actions[0].use_routes.len(), 1);
        let route = &actions[0].use_routes[0];
        assert_eq!(route.destination_dimension, "minecraft:overworld");
        assert!(route.requires_not_sneaking);
        assert_eq!(route.condition_dimension, None);
    }

    #[test]
    fn recovers_random_same_dimension_labyrinth_room_teleporter() {
        let temp = tempdir().unwrap();
        fs::create_dir_all(temp.path()).unwrap();
        let block = block_source("BlockLabTeleporter", "lab_teleporter", r#"
            class BlockLabTeleporter extends BlockBasic {
                public boolean func_180639_a(World worldIn, BlockPos pos, IBlockState state,
                    EntityPlayer playerIn, EnumHand hand, EnumFacing facing,
                    float hitX, float hitY, float hitZ) {
                    if (!playerIn.func_70093_af() && !worldIn.field_72995_K) {
                        int roomRand_X = worldIn.field_73012_v.nextInt(8);
                        int roomRand_Z = worldIn.field_73012_v.nextInt(8);
                        double yPlace;
                        if (roomRand_X == roomRand_Z) {
                            yPlace = (double)35.0F;
                        } else {
                            yPlace = (double)26.0F;
                        }
                        playerIn.func_70634_a((double)1295.0F + (double)(160 * roomRand_X),
                            yPlace, (double)1295.0F + (double)(160 * roomRand_Z));
                    }
                    return true;
                }
            }
        "#);
        let actions = scan_legacy_block_actions(
            &[temp.path().to_path_buf()], &[block], "lostinfinity", "converted"
        );
        assert_eq!(actions.len(), 1);
        let grid = actions[0].random_same_dimension_grid.as_ref().unwrap();
        assert_eq!(grid.random_bound_x, 8);
        assert_eq!(grid.random_bound_z, 8);
        assert_eq!(grid.coordinate_base_x, 1295);
        assert_eq!(grid.coordinate_spacing_x, 160);
        assert_eq!(grid.coordinate_base_z, 1295);
        assert_eq!(grid.coordinate_spacing_z, 160);
        assert_eq!(grid.equal_y, 35);
        assert_eq!(grid.unequal_y, 26);
        assert!(grid.requires_not_sneaking);
    }

    #[test]
    fn withholds_portal_transfer_when_map_or_puzzle_guard_is_unmapped() {
        let temp = tempdir().unwrap();
        fs::create_dir_all(temp.path()).unwrap();
        fs::write(temp.path().join("DimensionInit.java"), r#"
            class DimensionInit {
                static DimensionType celestialVoid;
                static void register() {
                    celestialVoid = DimensionType.register("lostinfinity:celestial_void", "_celestial_void", 8, WorldProviderVoid.class, false);
                }
            }
        "#).unwrap();
        let block = block_source("BlockDimensionalizer", "dimensionalizer", r#"
            class BlockDimensionalizer extends Block {
                public boolean onBlockActivated(World world, BlockPos pos, EntityPlayer player) {
                    if (hasCompletedMap(player) && coordinatorPuzzleSolved(world, pos)
                        && world.provider.getDimensionType().equals(DimensionInit.celestialVoid)) {
                        DimensionActivator.transferEntity(player, DimensionInit.celestialVoid);
                    }
                    return true;
                }
            }
        "#);
        let actions = scan_legacy_block_actions(
            &[temp.path().to_path_buf()],
            &[block],
            "lostinfinity",
            "converted",
        );
        assert_eq!(actions.len(), 1);
        assert!(actions[0].use_routes.is_empty());
        assert!(actions[0]
            .warnings
            .iter()
            .any(|warning| warning.contains("not mapped")));
    }

    #[test]
    fn recovers_tiered_security_gate_clearance_and_qualifying_passes() {
        let temp = tempdir().unwrap();
        fs::create_dir_all(temp.path()).unwrap();
        fs::write(temp.path().join("BlockSecurityGate.java"), r#"
            class BlockSecurityGate extends BlockBasic {
                private int securityLevel = 0;
                public BlockSecurityGate(String name, int security) {
                    this.securityLevel = security;
                }
                public boolean func_180639_a(World world, BlockPos pos, EntityPlayer player) {
                    if (!world.isRemote) {
                        Item held = player.getHeldItemMainhand().getItem();
                        if (held instanceof ItemSecurityPass) {
                            ItemSecurityPass pass = (ItemSecurityPass) held;
                            int passLevel = pass.getSecurityLevel();
                            if (passLevel >= this.securityLevel) {
                                player.addPotionEffect(new PotionEffect(
                                    PotionInit.SECURITY_CLEARANCE, 300, this.securityLevel));
                            }
                        }
                    }
                    return true;
                }
            }
        "#).unwrap();
        fs::write(temp.path().join("BlockInit.java"), r#"
            class BlockInit {
                static Block securityGate1 = new BlockSecurityGate("security_gate_1", 0);
                static Block securityGate2 = new BlockSecurityGate("security_gate_2", 1);
                static Block securityGate3 = new BlockSecurityGate("security_gate_3", 2);
                static Block securityGate4 = new BlockSecurityGate("security_gate_4", 3);
                static Block securityGate5 = new BlockSecurityGate("security_gate_5", 4);
                static Block securityGate6 = new BlockSecurityGate("security_gate_6", 5);
            }
        "#).unwrap();
        fs::write(temp.path().join("ItemSecurityPass.java"), r#"
            class ItemSecurityPass extends ItemBasic {
                private int security;
                public ItemSecurityPass(String name, int level) { this.security = level; }
                public int getSecurityLevel() { return this.security; }
            }
        "#).unwrap();
        fs::write(temp.path().join("ItemInit.java"), r#"
            class ItemInit {
                static Item pass1 = new ItemSecurityPass("security_pass_1", 0);
                static Item pass2 = new ItemSecurityPass("security_pass_2", 1);
                static Item pass3 = new ItemSecurityPass("security_pass_3", 2);
                static Item pass4 = new ItemSecurityPass("security_pass_4", 3);
                static Item pass5 = new ItemSecurityPass("security_pass_5", 4);
                static Item pass6 = new ItemSecurityPass("security_pass_6", 5);
            }
        "#).unwrap();
        fs::write(temp.path().join("PotionInit.java"), r#"
            class PotionInit {
                public static final Potion SECURITY_CLEARANCE =
                    new PotionBasic("security_clearance", false, 16711757, 0, 0);
            }
        "#).unwrap();

        let gate_source = fs::read_to_string(temp.path().join("BlockSecurityGate.java")).unwrap();
        let blocks = (1..=6).map(|tier| block_source(
            "BlockSecurityGate",
            &format!("security_gate_{tier}"),
            &gate_source,
        )).collect::<Vec<_>>();
        let actions = scan_legacy_block_actions(
            &[temp.path().to_path_buf()], &blocks, "legacy", "ported"
        );
        assert_eq!(actions.len(), 6);
        let first = actions.iter().find(|action| action.registry_name == "security_gate_1")
            .unwrap().security_gate.as_ref().unwrap();
        assert_eq!(first.required_level, 0);
        assert_eq!(first.qualifying_pass_items.len(), 6);
        assert_eq!(first.effect_registry_name, "security_clearance");
        assert_eq!(first.effect_field_name, "SECURITY_CLEARANCE");
        assert_eq!(first.effect_duration, 300);
        assert_eq!(first.effect_amplifier, 0);

        let final_gate = actions.iter().find(|action| action.registry_name == "security_gate_6")
            .unwrap().security_gate.as_ref().unwrap();
        assert_eq!(final_gate.required_level, 5);
        assert_eq!(final_gate.qualifying_pass_items, vec!["security_pass_6"]);
        assert_eq!(final_gate.effect_amplifier, 5);
    }


}
