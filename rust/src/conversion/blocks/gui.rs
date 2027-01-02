//! Legacy GUI discovery for block-backed Forge containers.
//!
//! The scanner follows the old block -> openGui(id) -> IGuiHandler -> client
//! screen/server container chain. It records only explicit links; registry-name
//! similarity is never used to attach a GUI to a block.

use anyhow::Result;
use regex::Regex;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;
use walkdir::WalkDir;

use crate::source::java::extract_balanced;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct NativeGuiSlot {
    pub index: usize,
    pub x: i32,
    pub y: i32,
    pub is_output: bool,
    pub is_fuel: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct NativeGuiButton {
    pub id: i32,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub packet_class: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct NativeGuiItemPotionEffectsPlan {
    pub effect_list_tag: String,
    pub capacity_tag: String,
    pub default_capacity: usize,
    pub upgraded_capacity: usize,
    pub capacity_upgrade_item_id: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct NativeGuiShapeSpritePlan {
    pub id: i32,
    pub texture_x: i32,
    pub texture_y: i32,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct NativeGuiGridCompletionPlan {
    pub progress_goal: i32,
    pub input_slots: [usize; 2],
    pub output_slot: usize,
    pub accepted_input_item_ids: Vec<String>,
    pub output_item_id: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct NativeGuiIntegerGridSyncPlan {
    pub data_count: usize,
    pub completion: Option<NativeGuiGridCompletionPlan>,

    pub board_rows: usize,
    pub board_columns: usize,
    pub board_field_start: usize,
    pub next_piece_fields: [usize; 2],
    pub progress_field: usize,
    pub progress_field_name: String,
    pub progress_goal: i32,
    pub random_piece_min: i32,
    pub random_board_min: i32,
    pub random_board_max_exclusive: i32,
    pub positive_shape_max_exclusive: i32,
    pub target_board_weight: i32,
    pub random_piece_max_exclusive: i32,
    pub board_x: i32,
    pub board_y: i32,
    pub cell_width: i32,
    pub cell_height: i32,
    pub cell_gap_x: i32,
    pub cell_gap_y: i32,
    pub next_piece_positions: [(i32, i32); 2],
    pub progress_position: (i32, i32),
    pub progress_size: (i32, i32),
    pub progress_gap: i32,
    pub progress_texture: (i32, i32),
    pub shapes: Vec<NativeGuiShapeSpritePlan>,
}

#[derive(Debug, Clone, Serialize)]
pub struct NativeGuiPlan {
    pub key: String,
    pub source_gui_id: String,
    pub source_handler_class: String,
    pub source_screen_class: String,
    pub source_menu_class: String,
    pub source_path: String,
    pub texture_path: Option<String>,
    pub image_width: u32,
    pub image_height: u32,
    pub slots: Vec<NativeGuiSlot>,
    pub buttons: Vec<NativeGuiButton>,
    pub associated_blocks: Vec<String>,
    pub associated_items: Vec<String>,
    pub requires_sneaking: bool,
    pub requires_not_sneaking: bool,
    /// Source-discovered item menu that edits a serialized PotionEffect list and its capacity.
    pub item_potion_effects: Option<NativeGuiItemPotionEffectsPlan>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone)]
struct JavaSource {
    class_name: String,
    path: PathBuf,
    text: String,
}

#[derive(Debug, Clone, Default)]
struct HandlerGui {
    screen: Option<String>,
    menu: Option<String>,
}

fn java_sources(roots: &[PathBuf]) -> Vec<JavaSource> {
    let mut paths = Vec::new();
    for root in roots {
        if !root.is_dir() { continue; }
        for entry in WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if entry.file_type().is_file()
                && entry.path().extension().and_then(|value| value.to_str())
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("java")) {
                paths.push(entry.into_path());
            }
        }
    }
    paths.sort();
    paths.dedup();
    let class_pattern = crate::parsing::regex_cache::cached_regex(r"\b(?:class|record)\s+([A-Za-z_$][A-Za-z0-9_$]*)")
        .expect("static class-name regex");
    let mut output = Vec::new();
    for path in paths {
        let Ok(text) = fs::read_to_string(&path) else { continue };
        for capture in class_pattern.captures_iter(&text) {
            if let Some(name) = capture.get(1).map(|value| value.as_str().to_owned()) {
                output.push(JavaSource { class_name: name, path: path.clone(), text: text.clone() });
            }
        }
    }
    output.sort_by(|a, b| a.class_name.cmp(&b.class_name).then(a.path.cmp(&b.path)));
    output
}

fn simple_class(value: &str) -> String {
    value.rsplit('.').next().unwrap_or(value).rsplit('$').next().unwrap_or(value).to_owned()
}

fn snake(value: &str) -> String {
    let chars: Vec<char> = value.chars().collect();
    let mut result = String::new();
    for (index, ch) in chars.iter().copied().enumerate() {
        if ch.is_ascii_uppercase() && index > 0 {
            let previous = chars[index - 1];
            let next_lower = chars.get(index + 1).is_some_and(|next| next.is_ascii_lowercase());
            if previous.is_ascii_lowercase() || previous.is_ascii_digit()
                || (previous.is_ascii_uppercase() && next_lower) {
                result.push('_');
            }
        }
        if ch.is_ascii_alphanumeric() {
            result.push(ch.to_ascii_lowercase());
        } else if !result.is_empty() && !result.ends_with('_') {
            result.push('_');
        }
    }
    let value = result.trim_matches('_').to_owned();
    if value.is_empty() { "converted_gui".to_owned() } else { value }
}

fn method_body(source: &str, method_name: &str) -> Option<(String, String)> {
    let pattern = crate::parsing::regex_cache::cached_regex(&format!(
        r"(?s)\b{}\s*\(\s*int\s+([A-Za-z_$][A-Za-z0-9_$]*)[^)]*\)\s*\{{",
        regex::escape(method_name)
    )).ok()?;
    for capture in pattern.captures_iter(source) {
        let full = capture.get(0)?;
        let parameter = capture.get(1)?.as_str().to_owned();
        let open = full.end().checked_sub(1)?;
        if let Ok((body, _)) = extract_balanced(source, open, '{', '}') {
            return Some((parameter, body));
        }
    }
    None
}

fn gui_ids_from_method(source: &str, method_name: &str) -> BTreeMap<String, String> {
    let mut found = BTreeMap::new();
    let Some((parameter, body)) = method_body(source, method_name) else { return found };
    let returns = crate::parsing::regex_cache::cached_regex(r"\breturn\s+new\s+([A-Za-z_$][A-Za-z0-9_$.]*)\s*\(")
        .expect("static GUI return regex");
    let equal_left = crate::parsing::regex_cache::cached_regex(&format!(r"\b{}\s*==\s*(-?\d+)", regex::escape(&parameter)))
        .expect("static GUI id regex");
    let equal_right = crate::parsing::regex_cache::cached_regex(&format!(r"(-?\d+)\s*==\s*\b{}", regex::escape(&parameter)))
        .expect("static GUI id regex");
    let switch_case = crate::parsing::regex_cache::cached_regex(r"\bcase\s+(-?\d+)\s*:")
        .expect("static GUI case regex");
    for capture in returns.captures_iter(&body) {
        let Some(class_name) = capture.get(1).map(|value| simple_class(value.as_str())) else { continue };
        let end = capture.get(0).map(|value| value.start()).unwrap_or(0);
        let prefix = &body[..end];
        let id = equal_left.captures_iter(prefix).last().and_then(|value| value.get(1).map(|m| m.as_str().to_owned()))
            .or_else(|| equal_right.captures_iter(prefix).last().and_then(|value| value.get(1).map(|m| m.as_str().to_owned())))
            .or_else(|| switch_case.captures_iter(prefix).last().and_then(|value| value.get(1).map(|m| m.as_str().to_owned())));
        if let Some(id) = id { found.entry(id).or_insert(class_name); }
    }
    found
}

fn numeric_gui_id(expression: &str, all_sources: &[JavaSource]) -> Option<String> {
    let expression = expression.trim();
    if expression.parse::<i64>().is_ok() { return Some(expression.to_owned()); }
    let identifier = crate::parsing::regex_cache::cached_regex(r"^[A-Za-z_$][A-Za-z0-9_$.]*$")
        .expect("static GUI identifier regex");
    if !identifier.is_match(expression) { return None; }
    let leaf = expression.rsplit('.').next().unwrap_or(expression);
    let assignment = crate::parsing::regex_cache::cached_regex(&format!(r"(?s)\b{}\s*=\s*(-?\d+)\b", regex::escape(leaf)))
        .expect("static GUI constant regex");
    all_sources.iter().find_map(|source| assignment.captures(&source.text)
        .and_then(|capture| capture.get(1).map(|value| value.as_str().to_owned())))
}

fn gui_call_ids(block_source: &str, all_sources: &[JavaSource]) -> BTreeSet<String> {
    let open_gui = crate::parsing::regex_cache::cached_regex(r"(?s)\bopenGui\s*\(\s*[^,]+,\s*([^,\)]+)")
        .expect("static openGui regex");
    open_gui.captures_iter(block_source).filter_map(|capture| {
        numeric_gui_id(capture.get(1)?.as_str(), all_sources)
    }).collect()
}

fn texture_path(source: &str) -> Option<String> {
    let patterns = [
        crate::parsing::regex_cache::cached_regex(r#"(?s)new\s+ResourceLocation\s*\(\s*"[^"]+"\s*,\s*"([^"]+)"\s*\)"#).unwrap(),
        crate::parsing::regex_cache::cached_regex(r#"(?s)new\s+ResourceLocation\s*\(\s*"[^"]*:([^"]+)"\s*\)"#).unwrap(),
        crate::parsing::regex_cache::cached_regex(r#"(?s)new\s+ResourceLocation\s*\(\s*"(textures/[^"]+)"\s*\)"#).unwrap(),
        crate::parsing::regex_cache::cached_regex(r#"(?s)(?:ResourceLocation\.parse|ResourceLocation\.tryParse)\s*\(\s*"[^"]*:([^"]+)"\s*\)"#).unwrap(),
    ];
    for pattern in patterns {
        if let Some(value) = pattern.captures(source).and_then(|capture| capture.get(1)) {
            let mut path = value.as_str().replace('\\', "/");
            if let Some(index) = path.find("textures/") { path = path[index..].to_owned(); }
            if !path.starts_with("textures/") { path = format!("textures/gui/{path}"); }
            return Some(path);
        }
    }
    None
}

fn dimension(source: &str, names: &[&str], fallback: u32) -> u32 {
    for name in names {
        let pattern = crate::parsing::regex_cache::cached_regex(&format!(r"\b{}\s*=\s*(\d+)", regex::escape(name)))
            .expect("static GUI dimension regex");
        if let Some(value) = pattern.captures(source).and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<u32>().ok()) {
            if (16..=1024).contains(&value) { return value; }
        }
    }
    fallback
}

fn is_player_inventory_owner(owner: &str) -> bool {
    let owner = owner.to_ascii_lowercase().replace(' ', "");
    owner == "player"
        || owner == "playerin"
        || owner.contains("playerinventory")
        || owner.contains("inventoryplayer")
        || owner.contains("invplayer")
        || owner.contains("field_71071_by")
}

fn flatten_inventory_slots(raw_slots: Vec<(String, usize, i32, i32, bool, bool)>) -> Vec<NativeGuiSlot> {
    let mut seen = BTreeSet::<(String, usize)>::new();
    let mut inventory_order = Vec::<String>::new();
    let mut maximum_index = BTreeMap::<String, usize>::new();
    let mut unique_slots = Vec::<(String, usize, i32, i32, bool, bool)>::new();

    for (owner, index, x, y, is_output, is_fuel) in raw_slots {
        let mut owner = owner.to_ascii_lowercase().replace(' ', "");
        let is_output = is_output || owner.contains("output") || owner.contains("result");
        let is_fuel = is_fuel || owner.contains("fuel");
        if is_output && !owner.contains("output") && !owner.contains("result") {
            owner.push_str("#output_slot");
        }
        if owner.is_empty() || is_player_inventory_owner(&owner)
            || !seen.insert((owner.clone(), index))
        {
            continue;
        }
        if !maximum_index.contains_key(&owner) {
            inventory_order.push(owner.clone());
        }
        maximum_index.entry(owner.clone())
            .and_modify(|maximum| *maximum = (*maximum).max(index))
            .or_insert(index);
        unique_slots.push((owner, index, x, y, is_output, is_fuel));
    }

    // The generated machine block entity uses one flattened inventory. Preserve
    // each legacy backing inventory's own indices, then place the next backing
    // inventory after the previous one's highest slot instead of merging equal
    // indices from (for example) inputSlots[0] and outputSlot[0].
    // Output inventories are always flattened after the machine's input
    // inventories even if a menu constructor adds the result slot early.
    inventory_order.sort_by_key(|owner| owner.contains("output") || owner.contains("result"));

    let mut minimum_index = BTreeMap::<String, usize>::new();
    for (owner, index, _, _, _, _) in &unique_slots {
        minimum_index.entry(owner.clone())
            .and_modify(|minimum| *minimum = (*minimum).min(*index))
            .or_insert(*index);
    }

    let mut offsets = BTreeMap::<String, usize>::new();
    let mut next_index = 0usize;
    for (group_index, owner) in inventory_order.into_iter().enumerate() {
        let minimum = minimum_index[&owner];
        let maximum = maximum_index[&owner];
        let offset = next_index;
        offsets.insert(owner.clone(), offset);
        let span = maximum.saturating_sub(minimum).saturating_add(1);
        // Preserve leading empty slots in the primary machine inventory. Other
        // backing inventories (usually InventoryCraftResult) are rebased because
        // their source slot index is a menu-global/output marker, not an index
        // into the synthetic flattened inventory.
        next_index = next_index.saturating_add(if group_index == 0 {
            maximum.saturating_add(1)
        } else {
            span
        });
    }

    let mut result = unique_slots.into_iter().map(|(owner, index, x, y, is_output, is_fuel)| {
        let relative_index = if offsets[&owner] == 0 {
            index
        } else {
            index.saturating_sub(minimum_index[&owner])
        };
        NativeGuiSlot {
            index: offsets[&owner].saturating_add(relative_index),
            x,
            y,
            is_output,
            is_fuel,
        }
    }).collect::<Vec<_>>();
    result.sort_by_key(|slot| slot.index);
    result
}

fn slots(source: &str) -> Vec<NativeGuiSlot> {
    let source = crate::source::java::strip_java_comments(source);
    let pattern = crate::parsing::regex_cache::cached_regex(
        r"new\s+(?:[A-Za-z_$][A-Za-z0-9_$]*Slot|Slot)[A-Za-z0-9_$]*\s*\("
    ).expect("static GUI slot-constructor regex");
    let mut raw_slots = Vec::new();
    for matched in pattern.find_iter(&source) {
        let open = matched.end().saturating_sub(1);
        let Ok((arguments, _)) = extract_balanced(&source, open, '(', ')') else { continue };
        let args = crate::source::java::split_top_level(&arguments, ',');
        if args.len() < 4 { continue; }

        // Vanilla Slot takes (inventory, index, x, y). Custom output/fuel slots
        // commonly take (player, inventory, index, x, y), so the inventory is
        // always the argument four places from the end, just before the slot
        // index and GUI coordinates.
        let inventory = args[args.len() - 4].trim().to_owned();
        let constructor = matched.as_str().strip_prefix("new").unwrap_or(matched.as_str())
            .split('(').next().unwrap_or("").trim().to_ascii_lowercase();
        let is_output = constructor.contains("output") || constructor.contains("result")
            || inventory.to_ascii_lowercase().contains("output")
            || inventory.to_ascii_lowercase().contains("result");
        let is_fuel = constructor.contains("fuel") || inventory.to_ascii_lowercase().contains("fuel");
        let inventory = if is_output && !inventory.to_ascii_lowercase().contains("output")
            && !inventory.to_ascii_lowercase().contains("result") {
            format!("{inventory}#output_slot")
        } else { inventory };
        let tail = &args[args.len() - 3..];
        let Some(index) = tail[0].trim().parse::<usize>().ok() else { continue };
        let Some(x) = tail[1].trim().parse::<i32>().ok() else { continue };
        let Some(y) = tail[2].trim().parse::<i32>().ok() else { continue };
        raw_slots.push((inventory, index, x, y, is_output, is_fuel));
    }
    flatten_inventory_slots(raw_slots)
}

fn gui_coordinate_offset(source: &str, variable: &str, gui_axis: &str) -> Option<i32> {
    let pattern = crate::parsing::regex_cache::cached_regex(&format!(
        r"\b{}\s*=\s*this\.[A-Za-z_$][A-Za-z0-9_$]*\s*\+\s*(-?\d+)",
        regex::escape(variable)
    )).ok()?;
    let _ = gui_axis;
    pattern.captures(source)?.get(1)?.as_str().parse().ok()
}

/// Recover simple click targets which send a packet with a constant final
/// integer argument. This covers legacy GUI button patterns without assuming
/// a specific packet or screen class.
fn gui_buttons(source: &str) -> Vec<NativeGuiButton> {
    if source.is_empty() { return Vec::new(); }
    let source = crate::source::java::strip_java_comments(source);
    let rect_pattern = crate::parsing::regex_cache::cached_regex(
        r"\bisInRect\s*\(\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*,\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*,\s*(\d+)\s*,\s*(\d+)\s*,"
    ).expect("static GUI click-rectangle regex");
    let packet_pattern = crate::parsing::regex_cache::cached_regex(
        r"new\s+(Packet[A-Za-z_$][A-Za-z0-9_$]*)\s*\("
    ).expect("static GUI packet-constructor regex");
    let mut result = Vec::new();
    let mut seen = BTreeSet::new();
    for rect in rect_pattern.captures_iter(&source) {
        let Some(matched) = rect.get(0) else { continue };
        let Some(x_name) = rect.get(1).map(|value| value.as_str()) else { continue };
        let Some(y_name) = rect.get(2).map(|value| value.as_str()) else { continue };
        let Some(x) = gui_coordinate_offset(&source, x_name, "x") else { continue };
        let Some(y) = gui_coordinate_offset(&source, y_name, "y") else { continue };
        let Some(width) = rect.get(3).and_then(|value| value.as_str().parse::<i32>().ok()) else { continue };
        let Some(height) = rect.get(4).and_then(|value| value.as_str().parse::<i32>().ok()) else { continue };
        let tail = &source[matched.end()..];
        let branch_end = ["else if", "else"].iter()
            .filter_map(|needle| tail.find(needle))
            .min().unwrap_or(tail.len());
        let branch = &tail[..branch_end];
        let Some(packet) = packet_pattern.captures(branch) else { continue };
        let Some(packet_class) = packet.get(1).map(|value| value.as_str().to_owned()) else { continue };
        let Some(packet_match) = packet.get(0) else { continue };
        let open = packet_match.end().saturating_sub(1);
        let Ok((args, _)) = extract_balanced(branch, open, '(', ')') else { continue };
        let args = crate::source::java::split_top_level(&args, ',');
        let Some(id) = args.last().and_then(|value| value.trim().parse::<i32>().ok()) else { continue };
        let key = (id, x, y, width, height, packet_class.clone());
        if seen.insert(key) {
            result.push(NativeGuiButton { id, x, y, width, height, packet_class });
        }
    }
    result.sort_by_key(|button| (button.id, button.y, button.x));
    result
}

fn gui_integer_constant(source: &str, name: &str) -> Option<usize> {
    let pattern = crate::parsing::regex_cache::cached_regex(&format!(
        r"\b{}\s*=\s*(\d+)\s*;",
        regex::escape(name)
    )).ok()?;
    pattern.captures(source)?.get(1)?.as_str().parse().ok()
}

fn gui_coordinate_constant(source: &str, name: &str) -> Option<i32> {
    let pattern = crate::parsing::regex_cache::cached_regex(&format!(
        r"\b{}\s*=\s*[^;\n]*?\+\s*(-?\d+)\s*;",
        regex::escape(name)
    )).ok()?;
    pattern.captures(source)?.get(1)?.as_str().parse().ok()
}

pub fn discover_gui_integer_grid_sync(
    roots: &[PathBuf],
    tile_entity_class: &str,
    screen_class: &str,
    menu_class: &str,
    item_registry_ids: &[String],
) -> Option<NativeGuiIntegerGridSyncPlan> {
    let sources = java_sources(roots);
    let tile = sources.iter().find(|source| source.class_name == simple_class(tile_entity_class))?;
    let screen = sources.iter().find(|source| source.class_name == simple_class(screen_class))?;
    let menu = sources.iter().find(|source| source.class_name == simple_class(menu_class))?;
    let tile_source = crate::source::java::strip_java_comments(&tile.text);
    let screen_source = crate::source::java::strip_java_comments(&screen.text);
    let menu_source = crate::source::java::strip_java_comments(&menu.text);

    // Require the complete legacy data path: indexed tile fields, a container
    // update hook, and a screen click that sends a block-position packet.
    if !tile_source.contains("upcomingPieces") || !tile_source.contains("BOARD_SIZE")
        || !tile_source.contains("getShapeId") || !tile_source.contains("setShapeId")
    {
        return None;
    }
    let setter_hook = crate::parsing::regex_cache::cached_regex(
        r"(?s)\b(?:func_75137_b|updateProgressBar)\s*\(\s*int\s+[A-Za-z_$][A-Za-z0-9_$]*\s*,\s*int\s+[A-Za-z_$][A-Za-z0-9_$]*\s*\)\s*\{[^}]*\.\s*(?:func_174885_b|setField)\s*\("
    ).ok()?;
    if !setter_hook.is_match(&menu_source) { return None; }
    let packet_in_grid = crate::parsing::regex_cache::cached_regex(
        r"(?s)\bisInRect\s*\(\s*offsetX\s*,\s*offsetY\s*,\s*\d+\s*,\s*\d+\s*,[\s\S]{0,1200}?new\s+Packet[A-Za-z_$][A-Za-z0-9_$]*\s*\("
    ).ok()?;
    if !packet_in_grid.is_match(&screen_source) { return None; }

    let rows = gui_integer_constant(&tile_source, "BOARD_ROWS")?;
    let columns = gui_integer_constant(&tile_source, "BOARD_COLUMNS")?;
    let board_size = gui_integer_constant(&tile_source, "BOARD_SIZE")?;
    if rows == 0 || columns == 0 || rows.checked_mul(columns)? != board_size { return None; }

    let getter = crate::parsing::regex_cache::cached_regex(
        r"(?s)\b(?:func_174887_a_|getField)\s*\(\s*int\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*\)[^{]*\{"
    ).ok()?;
    let getter_body = getter.captures(&tile_source).and_then(|capture| {
        let full = capture.get(0)?;
        let open = full.end().checked_sub(1)?;
        extract_balanced(&tile_source, open, '{', '}').ok().map(|(body, _)| body)
    })?;
    let field_branch = crate::parsing::regex_cache::cached_regex(
        r"(?s)\b([A-Za-z_$][A-Za-z0-9_$]*)\s*==\s*(\d+)\s*\)\s*\{?\s*return\s+(?:\([A-Za-z_$][A-Za-z0-9_$.]*\)\s*)?(?:this\.)?upcomingPieces\.get\((0|1)\)"
    ).ok()?;
    let mut next_fields = [None, None];
    for capture in field_branch.captures_iter(&getter_body) {
        let id = capture.get(2)?.as_str().parse::<usize>().ok()?;
        let ordinal = capture.get(3)?.as_str().parse::<usize>().ok()?;
        if ordinal < 2 { next_fields[ordinal] = Some(id); }
    }
    let next_piece_fields = [next_fields[0]?, next_fields[1]?];
    let progress_pattern = crate::parsing::regex_cache::cached_regex(
        r"(?s)\b([A-Za-z_$][A-Za-z0-9_$]*)\s*==\s*(\d+)\s*\)\s*\{\s*return\s+this\.progress\b"
    ).ok()?;
    let progress_ternary = crate::parsing::regex_cache::cached_regex(
        r"\b[A-Za-z_$][A-Za-z0-9_$]*\s*==\s*(\d+)\s*\?\s*this\.progress\b"
    ).ok()?;
    let progress_capture = progress_pattern.captures(&getter_body);
    let progress_ternary_capture = progress_ternary.captures(&getter_body);
    let progress_field = progress_capture.as_ref().and_then(|capture| capture.get(2))
        .or_else(|| progress_ternary_capture.as_ref().and_then(|capture| capture.get(1)))?
        .as_str().parse::<usize>().ok()?;
    let progress_name_pattern = crate::parsing::regex_cache::cached_regex(
        r"(?s)\b[A-Za-z_$][A-Za-z0-9_$]*\s*==\s*\d+\s*\)\s*\{\s*return\s+this\.([A-Za-z_$][A-Za-z0-9_$]*)"
    ).ok()?;
    let progress_ternary_name = crate::parsing::regex_cache::cached_regex(
        r"\b[A-Za-z_$][A-Za-z0-9_$]*\s*==\s*\d+\s*\?\s*this\.([A-Za-z_$][A-Za-z0-9_$]*)"
    ).ok()?;
    let progress_field_name = progress_name_pattern.captures(&getter_body).and_then(|capture| capture.get(1))
        .or_else(|| progress_ternary_name.captures(&getter_body).and_then(|capture| capture.get(1)))?
        .as_str().to_owned();
    // Recover the client-side click payload and its subsequent preview rotation.
    let packet_pattern = crate::parsing::regex_cache::cached_regex(
        r"new\s+Packet[A-Za-z_$][A-Za-z0-9_$]*\s*\("
    ).ok()?;
    let packet_match = packet_pattern.find(&screen_source)?;
    let packet_open = packet_match.end().checked_sub(1)?;
    let (packet_arguments, _) = extract_balanced(&screen_source, packet_open, '(', ')').ok()?;
    let packet_arguments = crate::source::java::split_top_level(&packet_arguments, ',');
    if packet_arguments.len() < 3 { return None; }
    let payload = packet_arguments.get(packet_arguments.len() - 2)?;
    let payload_field_pattern = crate::parsing::regex_cache::cached_regex(
        r"(?:func_174887_a_|getField)\s*\(\s*(\d+)\s*\)"
    ).ok()?;
    let payload_field = payload_field_pattern.captures(payload)?.get(1)?.as_str().parse::<usize>().ok()?;
    if payload_field != next_piece_fields[0] { return None; }

    let roll_forward = crate::parsing::regex_cache::cached_regex(
        r"(?s)\b(?:func_174885_b|setField)\s*\(\s*(\d+)\s*,\s*[^;]*?(?:func_174887_a_|getField)\s*\(\s*(\d+)\s*\)"
    ).ok()?;
    let roll_forward_matches = roll_forward.captures_iter(&screen_source).filter_map(|capture| {
        Some((
            capture.get(1)?.as_str().parse::<usize>().ok()?,
            capture.get(2)?.as_str().parse::<usize>().ok()?,
        ))
    }).collect::<BTreeSet<_>>();
    if !roll_forward_matches.contains(&(next_piece_fields[0], next_piece_fields[1])) {
        return None;
    }
    let random_range = crate::parsing::regex_cache::cached_regex(
        r"(?s)\b(?:func_174885_b|setField)\s*\(\s*(\d+)\s*,\s*[^;]*?\.nextInt\s*\(\s*(\d+)\s*,\s*(\d+)\s*\)"
    ).ok()?;
    let random_bounds = random_range.captures_iter(&screen_source).find_map(|capture| {
        let field = capture.get(1)?.as_str().parse::<usize>().ok()?;
        (field == next_piece_fields[1]).then(|| Some((
            capture.get(2)?.as_str().parse::<i32>().ok()?,
            capture.get(3)?.as_str().parse::<i32>().ok()?,
        )))?
    })?;
    if random_bounds.0 >= random_bounds.1 { return None; }

    // Recover the source board shuffle and match-completion rules. This only
    // activates when the tile source has the same 2x2 equal-piece test and a
    // bounded random-board regeneration loop.
    let fill_board_pattern = crate::parsing::regex_cache::cached_regex(
        r"(?s)\bfillBoard\s*\(\s*\)\s*\{"
    ).ok()?;
    let fill_board_match = fill_board_pattern.find(&tile_source)?;
    let fill_board_open = fill_board_match.end().checked_sub(1)?;
    let (fill_board_body, _) = extract_balanced(&tile_source, fill_board_open, '{', '}').ok()?;
    let board_random_pattern = crate::parsing::regex_cache::cached_regex(
        r"\.nextInt\s*\(\s*(\d+)\s*\)\s*\+\s*(\d+)"
    ).ok()?;
    let board_random = board_random_pattern.captures(&fill_board_body)?;
    let board_random_bound = board_random.get(1)?.as_str().parse::<i32>().ok()?;
    let board_random_offset = board_random.get(2)?.as_str().parse::<i32>().ok()?;
    let random_board_min = board_random_offset;
    let random_board_max_exclusive = board_random_offset.checked_add(board_random_bound)?;
    if random_board_min >= random_board_max_exclusive { return None; }
    let positive_shape_pattern = crate::parsing::regex_cache::cached_regex(
        r"\bshapeId\s*>\s*0\s*&&\s*shapeId\s*<\s*(\d+)"
    ).ok()?;
    let positive_shape_max_exclusive = positive_shape_pattern.captures(&fill_board_body)?
        .get(1)?.as_str().parse::<i32>().ok()?;
    let target_weight_pattern = crate::parsing::regex_cache::cached_regex(
        r"\bweight\s*!=\s*(-?\d+)"
    ).ok()?;
    let target_board_weight = target_weight_pattern.captures(&fill_board_body)?
        .get(1)?.as_str().parse::<i32>().ok()?;
    let match_pattern = crate::parsing::regex_cache::cached_regex(
        r"(?s)\bcurrentPiece\s*==\s*nextPiece\s*&&\s*currentPiece\s*==\s*pieceBelow\s*&&\s*currentPiece\s*==\s*pieceBelowNext\s*&&\s*currentPiece\s*!=\s*0"
    ).ok()?;
    if !match_pattern.is_match(&tile_source) { return None; }
    let progress_goal_pattern = crate::parsing::regex_cache::cached_regex(
        r"\bthis\.progress\s*==\s*(\d+)"
    ).ok()?;
    let progress_goal = progress_goal_pattern.captures(&tile_source)?.get(1)?
        .as_str().parse::<i32>().ok()?;

    let board_field_start = 0usize;
    let data_count = board_size.max(next_piece_fields[0] + 1)
        .max(next_piece_fields[1] + 1).max(progress_field + 1);

    let compact_id = |value: &str| -> String {
        value.rsplit_once(':').map(|(_, path)| path).unwrap_or(value)
            .chars().filter(|ch| ch.is_ascii_alphanumeric())
            .map(|ch| ch.to_ascii_lowercase()).collect()
    };
    let completion = (|| {
        let method_pattern = crate::parsing::regex_cache::cached_regex(
            r"(?s)\bfuseCraft\s*\(\s*\)\s*\{"
        ).ok()?;
        let method_match = method_pattern.find(&tile_source)?;
        let method_open = method_match.end().checked_sub(1)?;
        let (method_body, _) = extract_balanced(&tile_source, method_open, '{', '}').ok()?;

        let input_slot_pattern = crate::parsing::regex_cache::cached_regex(
            r"\binput([12])\s*=\s*\(ItemStack\)\s*this\.inventory\.get\(\s*(\d+)\s*\)"
        ).ok()?;
        let mut input_slots = [None, None];
        for capture in input_slot_pattern.captures_iter(&method_body) {
            let ordinal = capture.get(1)?.as_str().parse::<usize>().ok()?.saturating_sub(1);
            if ordinal < 2 { input_slots[ordinal] = Some(capture.get(2)?.as_str().parse::<usize>().ok()?); }
        }
        let input_slots = [input_slots[0]?, input_slots[1]?];

        let output_slot_pattern = crate::parsing::regex_cache::cached_regex(
            r"\bthis\.inventory\.set\(\s*(\d+)\s*,\s*output\s*\)"
        ).ok()?;
        let output_slot = output_slot_pattern.captures(&method_body)?.get(1)?.as_str().parse::<usize>().ok()?;

        let output_item_pattern = crate::parsing::regex_cache::cached_regex(
            r"\bnew\s+ItemStack\s*\(\s*ItemInit\.([A-Za-z_$][A-Za-z0-9_$]*)\s*,\s*1\s*\)"
        ).ok()?;
        let output_field = output_item_pattern.captures(&method_body)?.get(1)?.as_str();
        let output_item_id = item_registry_ids.iter().find(|id| compact_id(id) == compact_id(output_field))?.clone();

        let input_item_pattern = crate::parsing::regex_cache::cached_regex(
            r"(?s)inventory\s*\.\s*get\(\s*(\d+)\s*\)[\s\S]{0,220}?\.equals\(\s*ItemInit\.([A-Za-z_$][A-Za-z0-9_$]*)\s*\)"
        ).ok()?;
        let mut accepted_input_item_ids = BTreeSet::new();
        for capture in input_item_pattern.captures_iter(&tile_source) {
            let slot = capture.get(1)?.as_str().parse::<usize>().ok()?;
            if !input_slots.contains(&slot) { continue; }
            let field = capture.get(2)?.as_str();
            if let Some(id) = item_registry_ids.iter().find(|id| compact_id(id) == compact_id(field)) {
                accepted_input_item_ids.insert(id.clone());
            }
        }
        if accepted_input_item_ids.is_empty() { return None; }

        Some(NativeGuiGridCompletionPlan {
            progress_goal,
            input_slots,
            output_slot,
            accepted_input_item_ids: accepted_input_item_ids.into_iter().collect(),
            output_item_id,
        })
    })();

    let board_x = gui_coordinate_constant(&screen_source, "boardX")?;
    let board_y = gui_coordinate_constant(&screen_source, "boardY")?;
    let gap_x = gui_integer_constant(&screen_source, "gap")? as i32;
    let cell_rect = crate::parsing::regex_cache::cached_regex(
        r"\bisInRect\s*\(\s*offsetX\s*,\s*offsetY\s*,\s*(\d+)\s*,\s*(\d+)\s*,"
    ).ok()?;
    let cell_capture = cell_rect.captures(&screen_source)?;
    let cell_width = cell_capture.get(1)?.as_str().parse::<i32>().ok()?;
    let cell_height = cell_capture.get(2)?.as_str().parse::<i32>().ok()?;

    let next_piece_positions = [
        (
            gui_coordinate_constant(&screen_source, "upcomingX1")?,
            gui_coordinate_constant(&screen_source, "upcomingY1")?,
        ),
        (
            gui_coordinate_constant(&screen_source, "upcomingX2")?,
            gui_coordinate_constant(&screen_source, "upcomingY2")?,
        ),
    ];
    let progress_position = (
        gui_coordinate_constant(&screen_source, "progressX")?,
        gui_coordinate_constant(&screen_source, "progressY")?,
    );
    let progress_size = (
        gui_integer_constant(&screen_source, "progressWidth")? as i32,
        gui_integer_constant(&screen_source, "progressHeight")? as i32,
    );
    let progress_gap = gui_integer_constant(&screen_source, "gap3")? as i32;
    let progress_sprite_pattern = crate::parsing::regex_cache::cached_regex(
        r"\b(?:func_73729_b|blit)\s*\(\s*[^,]+,\s*[^,]+,\s*(\d+)\s*,\s*(\d+)\s*,\s*progressWidth\s*,\s*progressHeight"
    ).ok()?;
    let progress_sprite = progress_sprite_pattern.captures(&screen_source)?;
    let progress_texture = (
        progress_sprite.get(1)?.as_str().parse::<i32>().ok()?,
        progress_sprite.get(2)?.as_str().parse::<i32>().ok()?,
    );

    let enum_pattern = crate::parsing::regex_cache::cached_regex(r"\benum\s+Shapes\b[^{]*\{").ok()?;
    let enum_capture = enum_pattern.find(&tile_source)?;
    let enum_open = enum_capture.end().checked_sub(1)?;
    let (enum_body, _) = extract_balanced(&tile_source, enum_open, '{', '}').ok()?;
    let sprite_pattern = crate::parsing::regex_cache::cached_regex(
        r"\b[A-Z][A-Z0-9_]*\s*\(\s*(\d+)\s*,\s*(-?\d+)\s*,\s*(-?\d+)\s*\)"
    ).ok()?;
    let mut shapes = sprite_pattern.captures_iter(&enum_body).filter_map(|capture| {
        Some(NativeGuiShapeSpritePlan {
            id: capture.get(1)?.as_str().parse().ok()?,
            texture_x: capture.get(2)?.as_str().parse().ok()?,
            texture_y: capture.get(3)?.as_str().parse().ok()?,
        })
    }).collect::<Vec<_>>();
    shapes.sort_by_key(|shape| shape.id);
    if shapes.is_empty() { return None; }

    Some(NativeGuiIntegerGridSyncPlan {
        data_count,
        completion,
        board_rows: rows,
        board_columns: columns,
        board_field_start,
        next_piece_fields,
        progress_field,
        progress_field_name,
        progress_goal,
        random_piece_min: random_bounds.0,
        random_piece_max_exclusive: random_bounds.1,
        random_board_min,
        random_board_max_exclusive,
        positive_shape_max_exclusive,
        target_board_weight,
        board_x,
        board_y,
        cell_width,
        cell_height,
        cell_gap_x: gap_x,
        cell_gap_y: gap_x,
        next_piece_positions,
        progress_position,
        progress_size,
        progress_gap,
        progress_texture,
        shapes,
    })
}

/// True when a GUI exposes the three ordered ingredient-selection actions
/// used by legacy recipe-sequence machines.
pub fn has_selection_sequence_buttons(gui: &NativeGuiPlan) -> bool {
    let mut packet = None::<&str>;
    let mut ids = BTreeSet::new();
    for button in &gui.buttons {
        if let Some(existing) = packet {
            if existing != button.packet_class { return false; }
        } else {
            packet = Some(&button.packet_class);
        }
        ids.insert(button.id);
    }
    [0, 1, 2].iter().all(|id| ids.contains(id))
}

fn linked_block_key(block_id: &str, gui_id: &str) -> String {
    format!("{}_{}", snake(block_id), snake(gui_id))
}

/// Recover simple sneaking conditions which directly guard this GUI's openGui call.
/// Ambiguous layouts are left unrestricted rather than guessed.
fn gui_activation_requirements(source: &str, gui_id: &str, all_sources: &[JavaSource]) -> (bool, bool) {
    let source = crate::source::java::strip_java_comments(source);
    let method_pattern = crate::parsing::regex_cache::cached_regex(r"(?s)\b(?:onBlockActivated|onItemRightClick|onItemUse|onItemUseFirst)\s*\([^)]*\)\s*\{").expect("static block activation method regex");
    let open_gui_pattern = crate::parsing::regex_cache::cached_regex(r"(?s)\bopenGui\s*\(\s*[^,]+,\s*([^,\)]+)").expect("static block GUI call regex");
    let sneaking_if_pattern = crate::parsing::regex_cache::cached_regex(r"(?s)\bif\s*\(\s*(!\s*)?[A-Za-z_$][A-Za-z0-9_$.]*\s*\.\s*(?:isSneaking|func_70093_af)\s*\(\s*\)\s*\)\s*\{").expect("static sneaking guard regex");
    let sneaking_return_pattern = crate::parsing::regex_cache::cached_regex(r"(?s)\bif\s*\(\s*(!\s*)?[A-Za-z_$][A-Za-z0-9_$.]*\s*\.\s*(?:isSneaking|func_70093_af)\s*\(\s*\)\s*\)\s*return\s+[^;]*;").expect("static sneaking early-return regex");
    let mut recovered = BTreeSet::<(bool, bool)>::new();
    for method in method_pattern.find_iter(&source) {
        let method_open = method.end().saturating_sub(1);
        let Ok((body, _)) = extract_balanced(&source, method_open, '{', '}') else { continue };
        let calls = open_gui_pattern.captures_iter(&body).filter_map(|capture| {
            let id = numeric_gui_id(capture.get(1)?.as_str(), all_sources)?;
            (id == gui_id).then(|| capture.get(0).map(|found| found.start())).flatten()
        }).collect::<Vec<_>>();
        if calls.is_empty() { continue; }
        for condition in sneaking_if_pattern.find_iter(&body) {
            let condition_open = condition.end().saturating_sub(1);
            let Ok((branch, branch_end)) = extract_balanced(&body, condition_open, '{', '}') else { continue };
            let branch_start = condition.end();
            let is_negated = condition.as_str().contains('!');
            let opens_inside = calls.iter().any(|call| *call >= branch_start && *call < branch_end);
            let opens_after_early_return = branch.contains("return") && calls.iter().any(|call| *call >= branch_end);
            if opens_inside { recovered.insert(if is_negated { (false, true) } else { (true, false) }); }
            else if opens_after_early_return { recovered.insert(if is_negated { (true, false) } else { (false, true) }); }
        }
        for guard in sneaking_return_pattern.find_iter(&body) {
            let opens_after_return = calls.iter().any(|call| *call >= guard.end());
            if opens_after_return {
                let is_negated = guard.as_str().contains('!');
                recovered.insert(if is_negated { (true, false) } else { (false, true) });
            }
        }
    }
    if recovered.len() == 1 { recovered.into_iter().next().unwrap_or((false, false)) } else { (false, false) }
}

pub fn discover_block_guis(
    roots: &[PathBuf],
    block_bindings: &[(String, String)],
) -> Result<Vec<NativeGuiPlan>> {
    let sources = java_sources(roots);
    let mut handlers = BTreeMap::<String, HandlerGui>::new();
    let mut handler_paths = BTreeMap::<String, String>::new();
    let mut handler_names = BTreeMap::<String, String>::new();

    for source in &sources {
        if !source.text.contains("IGuiHandler")
            && !source.text.contains("getClientGuiElement")
            && !source.text.contains("getServerGuiElement") {
            continue;
        }
        let client = gui_ids_from_method(&source.text, "getClientGuiElement");
        let server = gui_ids_from_method(&source.text, "getServerGuiElement");
        for gui_id in client.keys().chain(server.keys()) {
            let entry = handlers.entry(gui_id.clone()).or_default();
            if let Some(screen) = client.get(gui_id) { entry.screen = Some(screen.clone()); }
            if let Some(menu) = server.get(gui_id) { entry.menu = Some(menu.clone()); }
            handler_paths.entry(gui_id.clone()).or_insert_with(|| source.path.to_string_lossy().to_string());
            handler_names.entry(gui_id.clone()).or_insert_with(|| source.class_name.clone());
        }
    }

    let source_by_class: BTreeMap<String, &JavaSource> = sources.iter()
        .map(|source| (source.class_name.clone(), source)).collect();
    let mut output = Vec::new();
    let mut seen = BTreeSet::new();

    for (block_id, block_class) in block_bindings {
        let Some(block_source) = source_by_class.get(block_class) else { continue };
        for gui_id in gui_call_ids(&block_source.text, &sources) {
            let Some(handler) = handlers.get(&gui_id) else { continue };
            let key = linked_block_key(block_id, &gui_id);
            if !seen.insert(key.clone()) { continue; }
            let screen_source = handler.screen.as_ref().and_then(|class| source_by_class.get(class).copied());
            let menu_source = handler.menu.as_ref().and_then(|class| source_by_class.get(class).copied());
            let source_screen_class = handler.screen.clone().unwrap_or_default();
            let source_menu_class = handler.menu.clone().unwrap_or_default();
            let mut warnings = Vec::new();
            if handler.screen.is_none() {
                warnings.push(format!("GUI id {gui_id} has no client screen return from its IGuiHandler."));
            }
            if handler.menu.is_none() {
                warnings.push(format!("GUI id {gui_id} has no server container return from its IGuiHandler."));
            }
            let screen_text = screen_source.map(|source| source.text.as_str()).unwrap_or("");
            let menu_text = menu_source.map(|source| source.text.as_str()).unwrap_or("");
            let texture = texture_path(screen_text);
            if texture.is_none() && handler.screen.is_some() {
                warnings.push(format!("Could not resolve a static texture for GUI screen {}.", source_screen_class));
            }
            let slots = slots(menu_text);
            let buttons = gui_buttons(screen_text);
            if slots.is_empty() && handler.menu.is_some() {
                warnings.push(format!("No legacy Slot positions were recovered from container {}.", source_menu_class));
            }
            if buttons.is_empty() {
                warnings.push(
                    "Packet actions outside recovered grid/selection patterns, dynamic widgets, container predicates, recipes and machine-specific transfer logic still require adapters.".to_owned()
                );
            } else {
                warnings.push(format!("Recovered {} packet-backed GUI click target(s); only recognized ingredient-selection sequences are wired to native machine recipes.", buttons.len()));
            }
            warnings.push(
                "The generated GUI still uses a generic inventory: original TileEntity item-slot semantics, capabilities, custom ticking and non-primitive NBT behavior require separate adapters.".to_owned()
            );
            let width = dimension(screen_text, &["xSize", "imageWidth"], 176);
            let height = dimension(screen_text, &["ySize", "imageHeight"], 166);
            let source_path = screen_source.or(menu_source).map(|source| {
                source.path.to_string_lossy().to_string()
            }).or_else(|| handler_paths.get(&gui_id).cloned()).unwrap_or_default();

            let (requires_sneaking, requires_not_sneaking) = gui_activation_requirements(&block_source.text, &gui_id, &sources);
            output.push(NativeGuiPlan {
                key,
                source_gui_id: gui_id.clone(),
                source_handler_class: handler_names.get(&gui_id).cloned().unwrap_or_default(),
                source_screen_class,
                source_menu_class,
                source_path,
                texture_path: texture,
                image_width: width,
                image_height: height,
                slots,
                buttons,
                associated_blocks: vec![block_id.clone()],
                associated_items: Vec::new(),
                requires_sneaking,
                requires_not_sneaking,
                item_potion_effects: None,
                warnings,
            });
        }
    }

    let existing: BTreeSet<String> = output.iter().map(|gui| gui.key.clone()).collect();
    output.extend(discover_source_enum_registered_guis(&sources, block_bindings, &existing));
    output.sort_by(|a, b| a.associated_blocks.cmp(&b.associated_blocks)
        .then(a.source_gui_id.cmp(&b.source_gui_id))
        .then(a.key.cmp(&b.key)));
    Ok(output)
}

fn source_item_potion_effect_menu_plan(
    item_source: &str,
    menu_source: &str,
) -> Option<NativeGuiItemPotionEffectsPlan> {
    let item_source = crate::source::java::strip_java_comments(item_source);
    let menu_source = crate::source::java::strip_java_comments(menu_source);
    for required in ["PotionEffects", "Capacity", "getPotionEffects", "getLimit", "setNewLimit"] {
        if !item_source.contains(required) { return None; }
    }
    for required in ["isValidInput", "updateBeaconGui", "getPotionEffects", "getLimit", "setNewLimit"] {
        if !menu_source.contains(required) { return None; }
    }

    let list_tag = crate::parsing::regex_cache::cached_regex(
        r#"(?is)(?:func_150295_c|getList|getTagList)\s*\(\s*"([^"]+)"\s*,"#
    ).ok()?.captures(&item_source)?.get(1)?.as_str().to_owned();
    let capacity_set = crate::parsing::regex_cache::cached_regex(
        r#"(?is)(?:func_74768_a|putInt|setInteger)\s*\(\s*"Capacity"\s*,\s*(\d+)\s*\)"#
    ).ok()?;
    let default_capacity = capacity_set.captures(&item_source)?
        .get(1)?.as_str().parse::<usize>().ok()?;
    let capacity_upgrade = crate::parsing::regex_cache::cached_regex(
        r#"(?is)setNewLimit\s*\(\s*this\.beacon\s*,\s*(\d+)\s*\)"#
    ).ok()?;
    let upgraded_capacity = capacity_upgrade.captures(&menu_source)?
        .get(1)?.as_str().parse::<usize>().ok()?;
    let upgrade_field = crate::parsing::regex_cache::cached_regex(
        r"(?is)ItemInit\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)"
    ).ok()?.captures(&menu_source)?.get(1)?.as_str().to_owned();
    let capacity_upgrade_item_id = snake(&upgrade_field);
    if list_tag.is_empty() || default_capacity == 0 || upgraded_capacity <= default_capacity
        || capacity_upgrade_item_id.is_empty()
    {
        return None;
    }
    Some(NativeGuiItemPotionEffectsPlan {
        effect_list_tag: list_tag,
        capacity_tag: "Capacity".to_owned(),
        default_capacity,
        upgraded_capacity,
        capacity_upgrade_item_id,
    })
}

/// Recover GUI calls made by registered item classes and keep them separate
/// from block-backed screens so they open through the item-use path.
pub fn discover_item_guis(roots: &[PathBuf], item_bindings: &[(String, String)]) -> Result<Vec<NativeGuiPlan>> {
    let mut guis = discover_block_guis(roots, item_bindings)?;
    guis.retain(|gui| !gui.associated_blocks.is_empty());
    let sources = java_sources(roots);
    for gui in &mut guis {
        let item_class = gui.associated_blocks.first().and_then(|item_id| {
            item_bindings.iter().find(|(candidate, _)| candidate == item_id)
                .map(|(_, class_name)| simple_class(class_name))
        });
        let item_source = item_class.as_deref()
            .and_then(|name| sources.iter().find(|source| source.class_name == name));
        let menu_source = sources.iter().find(|source| source.class_name == simple_class(&gui.source_menu_class));
        gui.item_potion_effects = item_source.zip(menu_source)
            .and_then(|(item, menu)| source_item_potion_effect_menu_plan(&item.text, &menu.text));
    }
    for gui in &mut guis {
        let Some(item_id) = gui.associated_blocks.first().cloned() else { continue };
        gui.associated_blocks.clear();
        gui.associated_items = vec![item_id.clone()];
        gui.key = format!("item_{}_{}", snake(&item_id), snake(&gui.source_gui_id));
        gui.warnings.retain(|warning| !warning.contains("generic block inventory") && !warning.contains("source TileEntity"));
        gui.warnings.push("Recovered an item-backed menu opening path. The original item NBT/state and custom packet behavior still require a source-specific adapter.".to_owned());
    }
    Ok(guis)
}
fn discover_source_enum_registered_guis(
    sources: &[JavaSource],
    block_bindings: &[(String, String)],
    existing: &BTreeSet<String>,
) -> Vec<NativeGuiPlan> {
    let class_sources: BTreeMap<String, &JavaSource> =
        sources.iter().map(|source| (source.class_name.clone(), source)).collect();
    let mut containers = BTreeMap::<String, String>::new();
    let mut screens = BTreeMap::<String, String>::new();
    let case_pattern = crate::parsing::regex_cache::cached_regex(r"\bcase\s+([A-Z][A-Z0-9_]*)\s*:")
        .expect("static enum GUI switch-case regex");
    let container_pattern = crate::parsing::regex_cache::cached_regex(r"\bnew\s+(Container[A-Za-z0-9_$]*)\s*\(")
        .expect("static enum GUI container regex");
    let screen_pattern = crate::parsing::regex_cache::cached_regex(r"\bnew\s+(Gui[A-Za-z0-9_$]*)\s*\(")
        .expect("static enum GUI screen regex");

    for handler in sources.iter().filter(|source| source.text.contains("RegisteredGuis")
        && (source.text.contains("getServerGuiElement") || source.text.contains("getClientGuiElement"))) {
        let handler_text = crate::source::java::strip_java_comments(&handler.text);
        let cases: Vec<_> = case_pattern.captures_iter(&handler_text).filter_map(|capture| {
            let whole = capture.get(0)?;
            let name = capture.get(1)?.as_str().to_owned();
            Some((whole.start(), whole.end(), name))
        }).collect();
        for (index, (_, body_start, enum_name)) in cases.iter().enumerate() {
            let body_end = cases.get(index + 1).map(|next| next.0).unwrap_or(handler_text.len());
            let body = &handler_text[*body_start..body_end];
            if let Some(class) = container_pattern.captures(body).and_then(|capture| capture.get(1)) {
                containers.insert(enum_name.clone(), class.as_str().to_owned());
            }
            if let Some(class) = screen_pattern.captures(body).and_then(|capture| capture.get(1)) {
                screens.insert(enum_name.clone(), class.as_str().to_owned());
            }
        }
    }

    let enum_pattern = crate::parsing::regex_cache::cached_regex(
        r"(?s)enum\s+RegisteredGuis\s*\{(?P<body>.*?)\}"
    ).expect("static RegisteredGuis enum regex");
    let entry_pattern = crate::parsing::regex_cache::cached_regex(
        r"\b([A-Z][A-Z0-9_]*)\s*\(\s*(\d+)\s*,\s*(?:true|false)\s*\)"
    ).expect("static registered GUI enum entry regex");
    let mut entries = BTreeMap::<String, String>::new();
    for source in sources {
        let enum_source = crate::source::java::strip_java_comments(&source.text);
        let Some(enum_body) = enum_pattern.captures(&enum_source).and_then(|capture| capture.name("body")) else { continue };
        for capture in entry_pattern.captures_iter(enum_body.as_str()) {
            let Some(name) = capture.get(1) else { continue };
            let Some(id) = capture.get(2) else { continue };
            entries.insert(name.as_str().to_owned(), id.as_str().to_owned());
        }
    }

    let normalize = |value: &str| value.chars()
        .filter(|ch| ch.is_ascii_alphanumeric()).collect::<String>().to_ascii_lowercase();
    let mut output = Vec::new();
    let mut emitted = BTreeSet::new();
    for (enum_name, gui_id) in entries {
        let (Some(menu_name), Some(screen_name)) =
            (containers.get(&enum_name), screens.get(&enum_name)) else { continue };
        let (Some(menu_source), Some(screen_source)) =
            (class_sources.get(menu_name).copied(), class_sources.get(screen_name).copied()) else { continue };

        let wanted = normalize(&enum_name);
        let mut associated_blocks: Vec<String> = block_bindings.iter()
            .filter(|(block_id, _)| normalize(block_id) == wanted)
            .map(|(block_id, _)| block_id.clone()).collect();
        if associated_blocks.is_empty() {
            let loose: Vec<String> = block_bindings.iter()
                .filter(|(block_id, _)| {
                    let id = normalize(block_id);
                    id.len() >= 6 && (id.contains(&wanted) || wanted.contains(&id))
                })
                .map(|(block_id, _)| block_id.clone()).collect();
            if loose.len() == 1 { associated_blocks = loose; }
        }
        for block_id in associated_blocks {
            let key = linked_block_key(&block_id, &enum_name.to_ascii_lowercase());
            if existing.contains(&key) || !emitted.insert(key.clone()) { continue; }
            let slots = slots(&menu_source.text);
            let buttons = gui_buttons(&screen_source.text);
            let texture = texture_path(&screen_source.text);
            let width = dimension(&screen_source.text, &["xSize", "imageWidth"], 176);
            let height = dimension(&screen_source.text, &["ySize", "imageHeight"], 166);
            let mut warnings = Vec::new();
            if slots.is_empty() {
                warnings.push(format!("No legacy Slot positions were recovered from container {menu_name}."));
            }
            if texture.is_none() {
                warnings.push(format!("Could not resolve a static texture for GUI screen {screen_name}."));
            }
            if buttons.is_empty() {
                warnings.push("Custom button actions and machine-specific GUI behavior still require an adapter.".to_owned());
            } else {
                warnings.push(format!("Recovered {} packet-backed GUI click target(s).", buttons.len()));
            }
            let block_source = block_bindings.iter().find(|(candidate_id, _)| candidate_id == &block_id)
                .and_then(|(_, class_name)| class_sources.get(class_name).copied());
            let (requires_sneaking, requires_not_sneaking) = block_source
                .map(|source| gui_activation_requirements(&source.text, &gui_id, sources))
                .unwrap_or((false, false));
            output.push(NativeGuiPlan {
                key,
                source_gui_id: gui_id.clone(),
                source_handler_class: "GuiHandler".to_owned(),
                source_screen_class: screen_name.clone(),
                source_menu_class: menu_name.clone(),
                source_path: screen_source.path.to_string_lossy().to_string(),
                texture_path: texture,
                image_width: width,
                image_height: height,
                slots,
                buttons,
                associated_blocks: vec![block_id],
                associated_items: Vec::new(),
                requires_sneaking,
                requires_not_sneaking,
                item_potion_effects: None,
                warnings,
            });
        }
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;
    #[test]
    fn compiled_gui_activation_requirements_preserve_direct_sneaking_guards() {
        fn compiled_block_class(branch_opcode: u8) -> Vec<u8> {
            fn u16_bytes(bytes: &mut Vec<u8>, value: u16) {
                bytes.extend_from_slice(&value.to_be_bytes());
            }
            fn u32_bytes(bytes: &mut Vec<u8>, value: u32) {
                bytes.extend_from_slice(&value.to_be_bytes());
            }
            fn utf8(bytes: &mut Vec<u8>, value: &str) {
                bytes.push(1);
                u16_bytes(bytes, value.len() as u16);
                bytes.extend_from_slice(value.as_bytes());
            }

            let mut bytes = Vec::new();
            u32_bytes(&mut bytes, 0xCAFEBABE);
            u16_bytes(&mut bytes, 0);
            u16_bytes(&mut bytes, 52);
            u16_bytes(&mut bytes, 16);
            utf8(&mut bytes, "CompiledBlock"); // #1
            bytes.push(7); u16_bytes(&mut bytes, 1); // #2 Class
            utf8(&mut bytes, "java/lang/Object"); // #3
            bytes.push(7); u16_bytes(&mut bytes, 3); // #4 Class
            utf8(&mut bytes, "onBlockActivated"); // #5
            utf8(&mut bytes, "()V"); // #6
            utf8(&mut bytes, "Code"); // #7
            utf8(&mut bytes, "isSneaking"); // #8
            utf8(&mut bytes, "()Z"); // #9
            bytes.push(12); u16_bytes(&mut bytes, 8); u16_bytes(&mut bytes, 9); // #10 NameAndType
            bytes.push(10); u16_bytes(&mut bytes, 4); u16_bytes(&mut bytes, 10); // #11 Methodref
            utf8(&mut bytes, "openGui"); // #12
            utf8(&mut bytes, "()V"); // #13
            bytes.push(12); u16_bytes(&mut bytes, 12); u16_bytes(&mut bytes, 13); // #14 NameAndType
            bytes.push(10); u16_bytes(&mut bytes, 4); u16_bytes(&mut bytes, 14); // #15 Methodref

            u16_bytes(&mut bytes, 0x0021);
            u16_bytes(&mut bytes, 2);
            u16_bytes(&mut bytes, 4);
            u16_bytes(&mut bytes, 0); // interfaces
            u16_bytes(&mut bytes, 0); // fields
            u16_bytes(&mut bytes, 1); // methods
            u16_bytes(&mut bytes, 0x0001);
            u16_bytes(&mut bytes, 5);
            u16_bytes(&mut bytes, 6);
            u16_bytes(&mut bytes, 1); // method attributes
            u16_bytes(&mut bytes, 7);
            u32_bytes(&mut bytes, 31); // Code attribute length (12 + 19 byte code)
            u16_bytes(&mut bytes, 6); // max stack
            u16_bytes(&mut bytes, 2); // max locals
            u32_bytes(&mut bytes, 19);
            bytes.extend_from_slice(&[
                0x2b,                   // aload_1 (player)
                0xb6, 0x00, 0x0b,       // invokevirtual isSneaking
                branch_opcode, 0x00, 0x0e, // conditional branch to return
                0x01,                   // aconst_null
                0x11, 0x00, 0x2a,       // sipush GUI id 42
                0x01,                   // aconst_null
                0x03, 0x03, 0x03,       // three int arguments
                0xb6, 0x00, 0x0f,       // invokevirtual openGui
                0xb1,                   // return
            ]);
            u16_bytes(&mut bytes, 0); // exception table
            u16_bytes(&mut bytes, 0); // code attributes
            u16_bytes(&mut bytes, 0); // class attributes
            bytes
        }

        let sneaking_class = ClassFile::parse(&compiled_block_class(0x99)).unwrap();
        let not_sneaking_class = ClassFile::parse(&compiled_block_class(0x9a)).unwrap();
        assert_eq!(
            compiled_gui_activation_requirements(&sneaking_class, Some(42)),
            (true, false)
        );
        assert_eq!(
            compiled_gui_activation_requirements(&not_sneaking_class, Some(42)),
            (false, true)
        );
        assert_eq!(
            compiled_gui_activation_requirements(&not_sneaking_class, None),
            (false, true)
        );
    }

    #[test]
    fn recovers_packet_backed_integer_grid_gui_state_and_geometry() {
        let temp = tempdir().unwrap();
        let root = temp.path().join("src");
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("TileEntityFusionTable.java"), r#"
            import java.util.List;
            class TileEntityFusionTable {
                public static final int BOARD_ROWS = 4;
                public static final int BOARD_COLUMNS = 6;
                public static final int BOARD_SIZE = 24;
                private List<BoardPiece> board;
                private List<Integer> upcomingPieces;
                private int progress;
                public int func_174887_a_(int id) {
                    if (!upcomingPieces.isEmpty() && !board.isEmpty()) {
                        if (id >= 0 && id < 24) return board.get(id).getShapeId();
                        else if (id == 24) return (Integer)upcomingPieces.get(0);
                        else if (id == 25) return (Integer)upcomingPieces.get(1);
                        else return id == 27 ? this.progress : 0;
                    }
                    return 0;
                }
                public void func_174885_b(int id, int value) {
                    if (id >= 0 && id < 24) board.get(id).setShapeId(value);
                    else if (id == 24) upcomingPieces.set(0, value);
                    else if (id == 25) upcomingPieces.set(1, value);
                    else if (id == 27) this.progress = value;
                }
                private void fillBoard() {
                    int weight = 0;
                    for (int i = 0; i < 24; ++i) {
                        int shapeId = (new Random()).nextInt(12) + 1;
                        if (shapeId > 0 && shapeId < 6) ++weight;
                        else --weight;
                    }
                    if (weight != -4) fillBoard();
                }
                private void checkMatches() {
                    int currentPiece = 1, nextPiece = 1, pieceBelow = 1, pieceBelowNext = 1;
                    if (currentPiece == nextPiece && currentPiece == pieceBelow
                            && currentPiece == pieceBelowNext && currentPiece != 0) {}
                }
                private void tick() {
                    boolean firstValid = inventory.get(0).getItem().equals(ItemInit.ioniteBar)
                        || inventory.get(0).getItem().equals(ItemInit.inverseMagnecronite);
                    boolean secondValid = inventory.get(1).getItem().equals(ItemInit.ioniteBar)
                        || inventory.get(1).getItem().equals(ItemInit.inverseMagnecronite);
                    if (firstValid && secondValid && this.progress == 6) this.fuseCraft();
                }
                private void fuseCraft() {
                    ItemStack input1 = (ItemStack)this.inventory.get(0);
                    ItemStack input2 = (ItemStack)this.inventory.get(1);
                    this.progress = 0;
                    ItemStack output;
                    if (((ItemStack)this.inventory.get(2)).isEmpty()) {
                        output = new ItemStack(ItemInit.polyionite, 1);
                    } else {
                        output = (ItemStack)this.inventory.get(2);
                        output.grow(1);
                    }
                    input1.shrink(1);
                    input2.shrink(1);
                    this.inventory.set(0, input1);
                    this.inventory.set(1, input2);
                    this.inventory.set(2, output);
                }
                public enum Shapes {
                    SQUARE(1, 0, 166), VERTICAL_RECTANGLE(2, 12, 166),
                    DIAGONAL_RECTANGLE(3, 24, 166), TRIANGLE(4, 36, 166),
                    HORIZONTAL_RECTANGLE(5, 48, 166);
                    private Shapes(int id, int x, int y) {}
                }
            }
        "#).unwrap();
        fs::write(root.join("ContainerFusionTable.java"), r#"
            class ContainerFusionTable {
                private TileEntityFusionTable tileEntity;
                public void func_75137_b(int id, int data) {
                    this.tileEntity.func_174885_b(id, data);
                }
            }
        "#).unwrap();
        fs::write(root.join("GuiFusionTable.java"), r#"
            class GuiFusionTable {
                private TileEntityFusionTable tileEntity;
                void renderAndClick(int mouseX, int mouseY) {
                    int boardX = this.left + 40;
                    int boardY = this.top + 16;
                    int gap = 5;
                    for (int i = 0; i < 4; ++i) {
                        for (int j = 0; j < 6; ++j) {
                            int offsetX = boardX + 12 * j + gap * j;
                            int offsetY = boardY + 12 * i + gap * i;
                            int boardIndex = i * 6 + j;
                            if (isInRect(offsetX, offsetY, 12, 12, mouseX, mouseY)) {
                                send(new PacketFusionTable(pos, this.tileEntity.func_174887_a_(24), boardIndex));
                            }
                        }
                    }
                    this.tileEntity.func_174885_b(24, this.tileEntity.func_174887_a_(25));
                    this.tileEntity.func_174885_b(25, ThreadLocalRandom.current().nextInt(1, 6));
                    int upcomingX1 = this.left + 21;
                    int upcomingY1 = this.top + 65;
                    int upcomingX2 = this.left + 21;
                    int upcomingY2 = this.top + 50;
                    int progressX = this.left + 39;
                    int progressY = this.top + 5;
                    int progressWidth = 14;
                    int progressHeight = 8;
                    int gap3 = 3;
                    func_73729_b(offsetX, progressY, 0, 178, progressWidth, progressHeight);
                }
            }
        "#).unwrap();

        let plan = discover_gui_integer_grid_sync(
            &[root], "TileEntityFusionTable", "GuiFusionTable", "ContainerFusionTable",
            &["ionite_bar".to_owned(), "inverse_magnecronite".to_owned(), "polyionite".to_owned()]
        ).expect("integer-grid GUI sync should be recovered");
        assert_eq!(plan.data_count, 28);
        assert_eq!(plan.board_rows, 4);
        assert_eq!(plan.board_columns, 6);
        assert_eq!(plan.next_piece_fields, [24, 25]);
        assert_eq!(plan.random_piece_min, 1);
        assert_eq!(plan.random_piece_max_exclusive, 6);
        assert_eq!(plan.progress_goal, 6);
        let completion = plan.completion.as_ref().expect("grid completion adapter");
        assert_eq!(completion.input_slots, [0, 1]);
        assert_eq!(completion.output_slot, 2);
        assert_eq!(completion.accepted_input_item_ids, vec!["inverse_magnecronite", "ionite_bar"]);
        assert_eq!(completion.output_item_id, "polyionite");
        assert_eq!(plan.random_board_min, 1);
        assert_eq!(plan.random_board_max_exclusive, 13);
        assert_eq!(plan.positive_shape_max_exclusive, 6);
        assert_eq!(plan.target_board_weight, -4);
        assert_eq!(plan.progress_field, 27);
        assert_eq!((plan.board_x, plan.board_y), (40, 16));
        assert_eq!((plan.cell_width, plan.cell_height), (12, 12));
        assert_eq!((plan.cell_gap_x, plan.cell_gap_y), (5, 5));
        assert_eq!(plan.next_piece_positions, [(21, 65), (21, 50)]);
        assert_eq!(plan.progress_position, (39, 5));
        assert_eq!(plan.progress_size, (14, 8));
        assert_eq!(plan.progress_gap, 3);
        assert_eq!(plan.progress_texture, (0, 178));
        assert_eq!(plan.shapes.len(), 5);
    }

    #[test]
    fn recognizes_portable_beacon_potion_storage_and_capacity_upgrade_menu() {
        let item = r#"
            class ItemPortableBeacon {
                public Collection<PotionEffect> getPotionEffects(ItemStack stack) {
                    NBTTagList effects = stack.getTagCompound().getTagList("PotionEffects", 10);
                    return effects;
                }
                public int getLimit(ItemStack stack) {
                    if (!stack.getTagCompound().hasKey("Capacity")) stack.getTagCompound().setInteger("Capacity", 5);
                    return stack.getTagCompound().getInteger("Capacity");
                }
                public void setNewLimit(ItemStack stack, int limit) {
                    stack.getTagCompound().setInteger("Capacity", limit);
                }
            }
        "#;
        let menu = r#"
            class ContainerPortableBeacon {
                boolean isValidInput(ItemStack input) {
                    return input.getItem() == Items.POTION && getLimit(beacon) > getPotionEffects(beacon).size();
                }
                void updateBeaconGui() {
                    for (PotionEffect effect : getPotionEffects(input)) updatePotionEffects(beacon, effect, false);
                    if (input.getItem() == Items.MILK_BUCKET) clearEffects(beacon);
                    else if (input.getItem() == ItemInit.ultrapoweredCapacitor) setNewLimit(this.beacon, 10);
                }
                Collection<PotionEffect> getPotionEffects(ItemStack stack) { return null; }
                int getLimit(ItemStack stack) { return 5; }
            }
        "#;
        let plan = source_item_potion_effect_menu_plan(item, menu)
            .expect("portable beacon item-backed potion menu should be recognized");
        assert_eq!(plan.effect_list_tag, "PotionEffects");
        assert_eq!(plan.capacity_tag, "Capacity");
        assert_eq!(plan.default_capacity, 5);
        assert_eq!(plan.upgraded_capacity, 10);
        assert_eq!(plan.capacity_upgrade_item_id, "ultrapowered_capacitor");
    }

    #[test]
    fn recovers_non_sneaking_gui_activation_guard() {
        let temp = tempdir().unwrap(); let root = temp.path().join("src"); fs::create_dir_all(&root).unwrap();
        let source = r#"class BlockFusionTable { public boolean onBlockActivated(World world, BlockPos pos, EntityPlayer player) { if (player.isSneaking()) return false; player.openGui(Main.instance, 7, player.world, 0, 0, 0); return true; } }"#;
        fs::write(root.join("BlockFusionTable.java"), source).unwrap();
        let sources = java_sources(&[root]);
        assert_eq!(gui_activation_requirements(source, "7", &sources), (false, true));
    }
    #[test]
    fn recovers_sneaking_gui_activation_branch() {
        let temp = tempdir().unwrap(); let root = temp.path().join("src"); fs::create_dir_all(&root).unwrap();
        let source = r#"class BlockFusionTable { public boolean onBlockActivated(World world, BlockPos pos, EntityPlayer player) { if (!player.isSneaking()) { player.openGui(Main.instance, 7, player.world, 0, 0, 0); return true; } return false; } }"#;
        fs::write(root.join("BlockFusionTable.java"), source).unwrap();
        let sources = java_sources(&[root]);
        assert_eq!(gui_activation_requirements(source, "7", &sources), (false, true));
    }


    #[test]
    fn recovers_item_backed_menu_opening_and_sneak_gate() {
        let temp = tempdir().unwrap();
        fs::write(temp.path().join("GuiHandler.java"), r#"
            class GuiHandler implements IGuiHandler {
                Object getServerGuiElement(int guiId, EntityPlayer player) { if (guiId == 85) return new ContainerPortableBeacon(); return null; }
                Object getClientGuiElement(int guiId, EntityPlayer player) { if (guiId == 85) return new GuiPortableBeacon(); return null; }
            }
        "#).unwrap();
        fs::write(temp.path().join("ContainerPortableBeacon.java"), r#"class ContainerPortableBeacon { void setup() { addSlotToContainer(new Slot(tile, 0, 18, 12)); } }"#).unwrap();
        fs::write(temp.path().join("GuiPortableBeacon.java"), r#"class GuiPortableBeacon { int xSize = 176, ySize = 166; }"#).unwrap();
        fs::write(temp.path().join("ItemPortableBeacon.java"), r#"
            class ItemPortableBeacon {
                ItemStack onItemRightClick(World world, EntityPlayer player, EnumHand hand) {
                    if (player.isSneaking()) return ItemStack.EMPTY;
                    player.openGui(Main.instance, 85, world, 0, 0, 0);
                    return ItemStack.EMPTY;
                }
            }
        "#).unwrap();
        let guis = discover_item_guis(
            &[temp.path().to_path_buf()],
            &[("portable_beacon".to_owned(), "ItemPortableBeacon".to_owned())],
        ).unwrap();
        assert_eq!(guis.len(), 1);
        assert_eq!(guis[0].associated_items, vec!["portable_beacon"]);
        assert!(guis[0].associated_blocks.is_empty());
        assert!(guis[0].key.starts_with("item_portable_beacon_"));
        assert_eq!(guis[0].source_menu_class, "ContainerPortableBeacon");
        assert_eq!(guis[0].source_screen_class, "GuiPortableBeacon");
        assert!(guis[0].requires_not_sneaking);
        assert_eq!(guis[0].slots.len(), 1);
    }
    #[test]
    fn decodes_lookupswitch_gui_handler_and_open_gui_ids_from_bytecode() {
        // lookupswitch at offset 0: 2 pairs; keys 0,1 -> offsets 40,65 (relative to the opcode).
        let mut code = vec![0xab, 0, 0, 0];
        code.extend(84i32.to_be_bytes());
        code.extend(2i32.to_be_bytes());
        for (key, off) in [(0i32, 40i32), (1, 65)] {
            code.extend(key.to_be_bytes());
            code.extend(off.to_be_bytes());
        }
        code.resize(100, 0);
        let instructions = vec![Instruction { offset: 0, opcode: 0xab, mnemonic: "lookupswitch", operands: Vec::new() }];
        assert_eq!(switch_targets(&code, &instructions), vec![(0, 40), (1, 65)]);
    }

    #[test]
    fn recovers_enum_dispatched_source_gui_handlers_and_packet_buttons() {
        let temp = tempdir().unwrap();
        fs::create_dir_all(temp.path()).unwrap();
        fs::write(temp.path().join("GuiHandler.java"), r#"
            class GuiHandler implements IGuiHandler {
                Object getServerGuiElement() {
                    switch (gui) {
                        case CHEMISTRY_TABLE:
                            result = new ContainerChemistryTable();
                            break;
                    }
                    return result;
                }
                Object getClientGuiElement() {
                    switch (gui) {
                        case CHEMISTRY_TABLE:
                            result = new GuiChemistryTable();
                            break;
                    }
                    return result;
                }
                enum RegisteredGuis {
                    CHEMISTRY_TABLE(85, true);
                    private final int id;
                    private final boolean requiresBlock;
                }
            }
        "#).unwrap();
        fs::write(temp.path().join("ContainerChemistryTable.java"), r#"
            class ContainerChemistryTable {
                void slots() {
                    addSlotToContainer(new Slot(tile, 0, 18, 12));
                    addSlotToContainer(new Slot(tile, 1, 18, 34));
                    addSlotToContainer(new Slot(tile, 2, 18, 56));
                    addSlotToContainer(new Slot(tile, 3, 142, 35));
                }
            }
        "#).unwrap();
        fs::write(temp.path().join("GuiChemistryTable.java"), r#"
            class GuiChemistryTable {
                ResourceLocation texture = new ResourceLocation("lostinfinity", "textures/gui/chemistry_table.png");
                int xSize = 176, ySize = 166;
                void mouseClicked(int mouseX, int mouseY) {
                    int buttonX = this.guiLeft + 43;
                    int button0Y = this.guiTop + 11;
                    int button1Y = this.guiTop + 33;
                    int button2Y = this.guiTop + 55;
                    if (GuiUtil.isInRect(buttonX, button0Y, 14, 17, mouseX, mouseY)) {
                        send(new PacketChemistryTable(pos, level, 0));
                    } else if (GuiUtil.isInRect(buttonX, button1Y, 14, 17, mouseX, mouseY)) {
                        send(new PacketChemistryTable(pos, level, 1));
                    } else if (GuiUtil.isInRect(buttonX, button2Y, 14, 17, mouseX, mouseY)) {
                        send(new PacketChemistryTable(pos, level, 2));
                    }
                }
            }
        "#).unwrap();

        let plans = discover_block_guis(
            &[temp.path().to_path_buf()],
            &[("chemistry_table".to_owned(), "BlockChemistryTable".to_owned())],
        ).unwrap();
        assert_eq!(plans.len(), 1);
        assert_eq!(plans[0].source_menu_class, "ContainerChemistryTable");
        assert_eq!(plans[0].source_screen_class, "GuiChemistryTable");
        assert_eq!(plans[0].source_gui_id, "85");
        assert_eq!(plans[0].slots.len(), 4);
        assert_eq!(plans[0].buttons.len(), 3);
        assert!(has_selection_sequence_buttons(&plans[0]));
    }

    #[test]
    fn preserves_all_twenty_four_cells_in_a_legacy_machine_gui() {
        let slot_lines = (0..24).map(|index| {
            let x = 18 + (index % 6) * 18;
            let y = 18 + (index / 6) * 18;
            format!("addSlotToContainer(new Slot(this.fusionSlots, {index}, {x}, {y}));")
        }).collect::<Vec<_>>().join("\n");
        let source = format!("class ContainerFusionTable {{ void setup() {{ {slot_lines} }} }}");
        let recovered = slots(&source);
        assert_eq!(recovered.len(), 24);
        assert_eq!(recovered.iter().map(|slot| slot.index).collect::<Vec<_>>(), (0..24).collect::<Vec<_>>());
    }
    #[test]
    fn recovers_packet_backed_gui_selection_buttons() {
        let source = r#"
            class ExampleScreen {
                void mouseClicked(int mouseX, int mouseY) {
                    int buttonX = this.leftPos + 43;
                    int button0Y = this.topPos + 11;
                    if (GuiUtil.isInRect(buttonX, button0Y, 14, 17, mouseX, mouseY)) {
                        send(new PacketMixTable(pos, currentMixLevel, 0));
                    } else if (GuiUtil.isInRect(buttonX, button1Y, 14, 17, mouseX, mouseY)) {
                        send(new PacketMixTable(pos, currentMixLevel, 1));
                    } else if (GuiUtil.isInRect(buttonX, button2Y, 14, 17, mouseX, mouseY)) {
                        send(new PacketMixTable(pos, currentMixLevel, 2));
                    }
                }
                int button1Y = this.topPos + 33;
                int button2Y = this.topPos + 55;
            }
        "#;
        let buttons = gui_buttons(source);
        assert_eq!(buttons.len(), 3);
        assert_eq!(buttons[0].id, 0);
        assert_eq!(buttons[0].x, 43);
        assert_eq!(buttons[0].y, 11);
        assert_eq!(buttons[1].id, 1);
        assert_eq!(buttons[1].y, 33);
        assert_eq!(buttons[2].id, 2);
        assert_eq!(buttons[2].y, 55);
        assert!(buttons.iter().all(|button| button.packet_class == "PacketMixTable"));
    }

    #[test]
    fn excludes_player_inventory_slots_from_machine_inventory_layout() {
        let source = r#"
            class ContainerExample {
                void setup() {
                    addSlotToContainer(new Slot(this.inputSlots, 0, 17, 17));
                    addSlotToContainer(new Slot(this.outputSlot, 4, 134, 35));
                    addSlotToContainer(new Slot(player, 9, 8, 84));
                    addSlotToContainer(new Slot(player, 0, 8, 142));
                    addSlotToContainer(new Slot(this.invPlayer, 18, 8, 102));
                    addSlotToContainer(new SlotExampleOutput(player, tileEntity, 5, 142, 35));
                }
            }
        "#;
        assert_eq!(slots(source), vec![
            NativeGuiSlot { index: 0, x: 17, y: 17, is_output: false, is_fuel: false },
            NativeGuiSlot { index: 1, x: 134, y: 35, is_output: true, is_fuel: false },
            NativeGuiSlot { index: 2, x: 142, y: 35, is_output: true, is_fuel: false },
        ]);
    }

    #[test]
    fn keeps_overlapping_indices_from_separate_machine_and_output_inventories() {
        let source = r#"
            class ContainerRecipeMachine {
                void setup() {
                    addSlotToContainer(new Slot(this.inputSlots, 0, 17, 17));
                    addSlotToContainer(new Slot(this.inputSlots, 1, 35, 17));
                    addSlotToContainer(new Slot(this.inputSlots, 2, 53, 17));
                    addSlotToContainer(new Slot(this.outputSlot, 0, 134, 35));
                }
            }
        "#;
        assert_eq!(slots(source), vec![
            NativeGuiSlot { index: 0, x: 17, y: 17, is_output: false, is_fuel: false },
            NativeGuiSlot { index: 1, x: 35, y: 17, is_output: false, is_fuel: false },
            NativeGuiSlot { index: 2, x: 53, y: 17, is_output: false, is_fuel: false },
            NativeGuiSlot { index: 3, x: 134, y: 35, is_output: true, is_fuel: false },
        ]);
    }

    #[test]
    fn custom_output_slots_use_the_backing_inventory_argument_not_the_player_argument() {
        let source = r#"
            class ContainerRecipeMachine {
                void setup() {
                    addSlotToContainer(new Slot(this.inputSlots, 0, 17, 17));
                    addSlotToContainer(new SlotRecipeOutput(player, this.outputSlot, 0, 134, 35));
                    addSlotToContainer(new Slot(player, 9, 8, 84));
                }
            }
        "#;
        assert_eq!(slots(source), vec![
            NativeGuiSlot { index: 0, x: 17, y: 17, is_output: false, is_fuel: false },
            NativeGuiSlot { index: 1, x: 134, y: 35, is_output: true, is_fuel: false },
        ]);
    }

    #[test]
    fn recovers_custom_slot_subclasses_with_trailing_coordinates() {
        let source = r#"
            class ContainerExample {
                void setup() {
                    addSlotToContainer(new Slot(inventory, 0, 17, 21));
                    addSlotToContainer(new SlotExampleFuel(tile, inventory, 1, 17, 57));
                    addSlotToContainer(new SlotExampleOutput(player, tile, 2, 98, 39));
                }
            }
        "#;
        assert_eq!(slots(source), vec![
            NativeGuiSlot { index: 0, x: 17, y: 21, is_output: false, is_fuel: false },
            NativeGuiSlot { index: 1, x: 17, y: 57, is_output: false, is_fuel: true },
            NativeGuiSlot { index: 2, x: 98, y: 39, is_output: true, is_fuel: false },
        ]);
    }

    #[test]
    fn links_gui_handler_screen_and_container_to_the_exact_open_gui_block() {
        let temp = tempdir().unwrap();
        let root = temp.path();
        fs::create_dir_all(root.join("src")).unwrap();
        fs::write(root.join("src/BlockRubyMachine.java"), r#"
            class BlockRubyMachine extends Block {
                public boolean onBlockActivated(EntityPlayer player) {
                    player.openGui(Main.instance, 7, player.world, 0, 0, 0);
                    return true;
                }
            }
        "#).unwrap();
        fs::write(root.join("src/GuiHandler.java"), r#"
            class GuiHandler implements IGuiHandler {
                public Object getClientGuiElement(int id, EntityPlayer player, World world, int x, int y, int z) {
                    if (id == 7) return new GuiRubyMachine(player.inventory, world);
                    return null;
                }
                public Object getServerGuiElement(int id, EntityPlayer player, World world, int x, int y, int z) {
                    if (id == 7) return new ContainerRubyMachine(player.inventory, world);
                    return null;
                }
            }
        "#).unwrap();
        fs::write(root.join("src/GuiRubyMachine.java"), r#"
            class GuiRubyMachine extends GuiContainer {
                private ResourceLocation texture = new ResourceLocation("demo", "textures/gui/ruby_machine.png");
                public GuiRubyMachine() { xSize = 194; ySize = 178; }
            }
        "#).unwrap();
        fs::write(root.join("src/ContainerRubyMachine.java"), r#"
            class ContainerRubyMachine extends Container {
                public ContainerRubyMachine(InventoryPlayer player, TileEntityRubyMachine tile) {
                    addSlotToContainer(new Slot(tile, 0, 56, 17));
                    addSlotToContainer(new Slot(tile, 1, 116, 35));
                }
            }
        "#).unwrap();

        let result = discover_block_guis(
            &[root.to_path_buf()],
            &[("ruby_machine".to_owned(), "BlockRubyMachine".to_owned())],
        ).unwrap();

        assert_eq!(result.len(), 1);
        assert_eq!(result[0].source_gui_id, "7");
        assert_eq!(result[0].source_handler_class, "GuiHandler");
        assert_eq!(result[0].source_screen_class, "GuiRubyMachine");
        assert_eq!(result[0].source_menu_class, "ContainerRubyMachine");
        assert_eq!(result[0].associated_blocks, vec!["ruby_machine"]);
        assert_eq!(result[0].texture_path.as_deref(), Some("textures/gui/ruby_machine.png"));
        assert_eq!(result[0].image_width, 194);
        assert_eq!(result[0].image_height, 178);
        assert_eq!(result[0].slots, vec![
            NativeGuiSlot { index: 0, x: 56, y: 17, is_output: false, is_fuel: false },
            NativeGuiSlot { index: 1, x: 116, y: 35, is_output: false, is_fuel: false },
        ]);
    }
}

// ---------------------------------------------------------------------------
// Compiled (bytecode) GUI chain: block.openGui(id) -> IGuiHandler switch ->
// Container (slots) / GuiContainer (texture, size).
// ---------------------------------------------------------------------------

use crate::bytecode::{decode_instructions, ClassFile, ConstantValue, Instruction};
use crate::discovery::compiled_registry::CompiledRegistryIndex;

fn bc_simple(name: &str) -> String { name.rsplit('/').next().unwrap_or(name).to_owned() }

fn bc_int(class: &ClassFile, i: &Instruction) -> Option<i32> {
    match i.opcode {
        0x02..=0x08 => Some(i.opcode as i32 - 3),
        0x10 => i.operands.first().map(|b| *b as i8 as i32),
        0x11 => Some(i16::from_be_bytes([*i.operands.first()?, *i.operands.get(1)?]) as i32),
        0x12 | 0x13 => {
            let index = if i.opcode == 0x12 { *i.operands.first()? as u16 }
                else { u16::from_be_bytes([*i.operands.first()?, *i.operands.get(1)?]) };
            match class.constant(index)? { ConstantValue::Integer(v) => Some(v), _ => None }
        }
        _ => None,
    }
}

fn be_i32(code: &[u8], at: usize) -> Option<i32> {
    Some(i32::from_be_bytes([*code.get(at)?, *code.get(at + 1)?, *code.get(at + 2)?, *code.get(at + 3)?]))
}

/// (key -> branch target offset) of the first lookupswitch/tableswitch in a method.
fn switch_targets(code: &[u8], instructions: &[Instruction]) -> Vec<(i32, usize)> {
    for i in instructions {
        if i.opcode != 0xab && i.opcode != 0xaa { continue; }
        let mut at = i.offset + 1;
        at += (4 - at % 4) % 4;
        let Some(_default) = be_i32(code, at) else { return Vec::new() };
        at += 4;
        let mut out = Vec::new();
        if i.opcode == 0xab {
            let Some(pairs) = be_i32(code, at) else { return out };
            at += 4;
            for _ in 0..pairs.max(0) {
                let (Some(key), Some(off)) = (be_i32(code, at), be_i32(code, at + 4)) else { break };
                out.push((key, (i.offset as i64 + off as i64) as usize));
                at += 8;
            }
        } else {
            let (Some(low), Some(high)) = (be_i32(code, at), be_i32(code, at + 4)) else { return out };
            at += 8;
            for key in low..=high {
                let Some(off) = be_i32(code, at) else { break };
                out.push((key, (i.offset as i64 + off as i64) as usize));
                at += 4;
            }
        }
        return out;
    }
    Vec::new()
}

/// gui id -> class instantiated for that id in `method` of an IGuiHandler.
fn handler_cases(class: &ClassFile, method_name: &str) -> BTreeMap<i32, String> {
    let mut out = BTreeMap::new();
    let Some(method) = class.methods.iter().find(|m| m.name == method_name) else { return out };
    let Some(code) = method.code.as_ref() else { return out };
    let Ok(instructions) = decode_instructions(&code.code) else { return out };
    let mut targets = switch_targets(&code.code, &instructions);
    targets.sort_by_key(|(_, offset)| *offset);
    for (n, (key, start)) in targets.iter().enumerate() {
        let end = targets.get(n + 1).map(|(_, o)| *o).filter(|o| o > start).unwrap_or(usize::MAX);
        let class_name = instructions.iter()
            .filter(|i| i.offset >= *start && i.offset < end && i.opcode == 0xbb && i.operands.len() >= 2)
            .find_map(|i| class.class_name(u16::from_be_bytes([i.operands[0], i.operands[1]])).map(bc_simple));
        if let Some(name) = class_name { out.insert(*key, name); }
    }
    out
}

fn compiled_open_gui_ids(class: &ClassFile) -> BTreeSet<i32> {
    let mut ids = BTreeSet::new();
    for method in &class.methods {
        let Some(code) = method.code.as_ref() else { continue };
        let Ok(instructions) = decode_instructions(&code.code) else { continue };
        for (n, i) in instructions.iter().enumerate() {
            if !matches!(i.opcode, 0xb6 | 0xb9) || i.operands.len() < 2 { continue; }
            let index = u16::from_be_bytes([i.operands[0], i.operands[1]]);
            let Some((_, name, _)) = class.member_reference(index) else { continue };
            if name != "openGui" || n < 5 { continue; }
            if let Some(id) = bc_int(class, &instructions[n - 5]) { ids.insert(id); }
        }
    }
    ids
}

fn compiled_gui_activation_requirements(class: &ClassFile, gui_id: Option<i32>) -> (bool, bool) {
    let mut recovered = BTreeSet::<(bool, bool)>::new();
    for method in &class.methods {
        let Some(code) = method.code.as_ref() else { continue };
        let Ok(instructions) = decode_instructions(&code.code) else { continue };
        for (open_index, instruction) in instructions.iter().enumerate() {
            if !matches!(instruction.opcode, 0xb6 | 0xb9) || instruction.operands.len() < 2
                || open_index < 5
            {
                continue;
            }
            let constant_index = u16::from_be_bytes([
                instruction.operands[0],
                instruction.operands[1],
            ]);
            let Some((_, method_name, _)) = class.member_reference(constant_index) else {
                continue;
            };
            if method_name != "openGui"
                || gui_id.is_some_and(|id| bc_int(class, &instructions[open_index - 5]) != Some(id))
            {
                continue;
            }

            // Legacy Block#onBlockActivated commonly gates openGui directly on
            // EntityPlayer#isSneaking. Only trust the adjacent boolean branch;
            // more complex conditions remain unresolved instead of being guessed.
            let sneaking_call = instructions[..open_index].iter().enumerate()
                .filter_map(|(index, candidate)| {
                    if !matches!(candidate.opcode, 0xb6..=0xb9) || candidate.operands.len() < 2 {
                        return None;
                    }
                    let reference = u16::from_be_bytes([
                        candidate.operands[0],
                        candidate.operands[1],
                    ]);
                    class.member_reference(reference)
                        .filter(|(_, name, _)| matches!(name.as_str(), "isSneaking" | "func_70093_af"))
                        .map(|_| index)
                })
                .last();
            let Some(sneaking_call) = sneaking_call else { continue };
            let Some(branch) = instructions.get(sneaking_call + 1) else { continue };
            if !matches!(branch.opcode, 0x99 | 0x9a) || branch.operands.len() < 2 {
                continue;
            }
            let relative = i16::from_be_bytes([branch.operands[0], branch.operands[1]]) as i64;
            let target = branch.offset as i64 + relative;
            let branch_skips_open_gui = target > instruction.offset as i64;
            let opens_when_sneaking = match branch.opcode {
                0x99 => branch_skips_open_gui,
                0x9a => !branch_skips_open_gui,
                _ => continue,
            };
            recovered.insert(if opens_when_sneaking {
                (true, false)
            } else {
                (false, true)
            });
        }
    }
    if recovered.len() == 1 {
        recovered.into_iter().next().unwrap_or((false, false))
    } else {
        (false, false)
    }
}

fn compiled_slot_inventory_owner(
    class: &ClassFile,
    instruction: &Instruction,
    constructor_descriptor: &str,
) -> String {
    match instruction.opcode {
        0xb4 | 0xb2 if instruction.operands.len() >= 2 => {
            let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            let Some((owner, name, descriptor)) = class.member_reference(index) else {
                return "unresolved_inventory".to_owned();
            };
            if descriptor.contains("InventoryPlayer")
                || name == "field_71071_by"
                || name.to_ascii_lowercase().contains("playerinventory")
            {
                "inventoryplayer".to_owned()
            } else {
                format!("field:{owner}#{name}")
            }
        }
        0x2b | 0x19 => {
            let local = if instruction.opcode == 0x19 {
                instruction.operands.first().copied().unwrap_or(255)
            } else {
                instruction.opcode - 0x2a
            };
            // InventoryPlayer is normally the first reference parameter.
            if local == 1 && constructor_descriptor.contains("InventoryPlayer") {
                "inventoryplayer".to_owned()
            } else {
                format!("local:{local}")
            }
        }
        0x2a | 0x2c | 0x2d => {
            let local = instruction.opcode - 0x2a;
            format!("local:{local}")
        }
        _ => "unresolved_inventory".to_owned(),
    }
}

fn compiled_container_slots(class: &ClassFile) -> Vec<NativeGuiSlot> {
    let Some(method) = class.methods.iter().find(|method| method.name == "<init>") else {
        return Vec::new();
    };
    let Some(code) = method.code.as_ref() else { return Vec::new() };
    let Ok(instructions) = decode_instructions(&code.code) else { return Vec::new() };
    let mut raw_slots = Vec::new();
    for (n, instruction) in instructions.iter().enumerate() {
        if instruction.opcode != 0xb7 || instruction.operands.len() < 2 || n < 4 {
            continue;
        }
        let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
        let Some((owner, name, ctor_descriptor)) = class.member_reference(index) else { continue };
        let owner_simple = bc_simple(&owner);
        // Anonymous `new Slot(inv, i, x, y) { ... }` subclasses compile to `Container$N`.
        let anonymous_slot = owner_simple.contains('$')
            && ctor_descriptor.contains("IInventory;III");
        if name != "<init>"
            || !(owner_simple.starts_with("Slot") || owner_simple.contains("Slot") || anonymous_slot)
        {
            continue;
        }

        // For new Slot(inventory, index, x, y), the inventory load precedes
        // the three trailing integer constants. The same holds for custom
        // result/fuel subclasses with a leading player parameter.
        // Anonymous subclasses append captured locals after the three ints.
        let captured = if anonymous_slot {
            let tail = ctor_descriptor.split("IInventory;III").nth(1).unwrap_or(")V");
            let tail = tail.trim_end_matches(")V");
            tail.split(';').filter(|part| !part.is_empty()).count()
        } else { 0 };
        if n < 4 + captured { continue; }
        let n_ints = n - captured;
        let (Some(slot), Some(x), Some(y)) = (
            bc_int(class, &instructions[n_ints - 3]),
            bc_int(class, &instructions[n_ints - 2]),
            bc_int(class, &instructions[n_ints - 1]),
        ) else { continue };
        if slot < 0 { continue; }
        let owner_lower = owner_simple.to_ascii_lowercase();
        let mut inventory = compiled_slot_inventory_owner(class, &instructions[n_ints - 4], &method.descriptor);
        let inventory_lower = inventory.to_ascii_lowercase();
        let is_output = owner_lower.contains("output") || owner_lower.contains("result")
            || (anonymous_slot && (inventory_lower.contains("output") || inventory_lower.contains("result")));
        let is_fuel = owner_lower.contains("fuel");
        if is_output && !inventory.to_ascii_lowercase().contains("output")
            && !inventory.to_ascii_lowercase().contains("result") {
            inventory.push_str("#output_slot");
        }
        raw_slots.push((inventory, slot as usize, x, y, is_output, is_fuel));
    }
    flatten_inventory_slots(raw_slots)
}

fn compiled_screen_info(class: &ClassFile) -> (Option<String>, Option<u32>, Option<u32>) {
    let mut texture = None;
    let (mut width, mut height) = (None, None);
    for method in &class.methods {
        let Some(code) = method.code.as_ref() else { continue };
        let Ok(instructions) = decode_instructions(&code.code) else { continue };
        let mut last_int = None;
        // `new ResourceLocation("modid", "textures/gui/x.png")` pushes the namespace
        // as the string constant right before the path.
        let mut previous_string: Option<String> = None;
        for i in &instructions {
            if let Some(v) = bc_int(class, i) { last_int = Some(v); }
            let preceding_namespace = previous_string.take();
            if matches!(i.opcode, 0x12 | 0x13) {
                let idx = if i.opcode == 0x12 { i.operands.first().map(|b| *b as u16) }
                    else { i.operands.get(..2).map(|b| u16::from_be_bytes([b[0], b[1]])) };
                if let Some(ConstantValue::String(text)) = idx.and_then(|idx| class.constant(idx)) {
                    previous_string = Some(text.clone());
                    if texture.is_none() && text.to_ascii_lowercase().contains(".png") {
                        let explicit_namespace = preceding_namespace.as_deref().filter(|ns| {
                            !ns.is_empty() && !ns.contains(['/', '.', ':', ' '])
                        });
                        let path = match explicit_namespace {
                            Some(ns) => format!("{ns}:{}", text.replace('\\', "/")),
                            None => text.replace('\\', "/"),
                        };
                        // A bare ResourceLocation("textures/...") resolves to minecraft:, so it
                        // must not be rebased onto the mod namespace; "<mod>:x" is the mod's own.
                        let (own_namespace, rest) = match path.split_once(':') {
                            Some((ns, rest)) => (!ns.eq_ignore_ascii_case("minecraft"), rest.to_owned()),
                            None => (false, path.clone()),
                        };
                        let rest = if rest.contains("textures/") { rest[rest.find("textures/").unwrap_or(0)..].to_owned() }
                            else { format!("textures/gui/{rest}") };
                        texture = Some(if own_namespace || !path.starts_with("textures/") { rest } else { format!("minecraft:{rest}") });
                    }
                }
            }
            if i.opcode == 0xb5 && i.operands.len() >= 2 {
                let idx = u16::from_be_bytes([i.operands[0], i.operands[1]]);
                if let Some((_, name, _)) = class.member_reference(idx) {
                    match (name.as_str(), last_int) {
                        ("field_146999_f" | "xSize", Some(v)) if (16..=1024).contains(&v) => width = Some(v as u32),
                        ("field_147000_g" | "ySize", Some(v)) if (16..=1024).contains(&v) => height = Some(v as u32),
                        _ => {}
                    }
                }
            }
        }
    }
    (texture, width, height)
}

/// Bytecode counterpart of `discover_block_guis` for compiled-only mods.
pub fn discover_compiled_block_guis(
    index: &CompiledRegistryIndex,
    block_bindings: &[(String, String)],
) -> Vec<NativeGuiPlan> {
    let by_simple = |name: &str| -> Option<&ClassFile> {
        index.classes.get(name).and_then(|info| index.parsed_class_paths.get(&info.path)).map(|c| c.as_ref())
    };
    let mut handlers: BTreeMap<i32, (String, Option<String>, Option<String>)> = BTreeMap::new();
    for class in index.parsed_classes.values() {
        if !class.interfaces_contain("IGuiHandler") { continue; }
        let handler = class.this_name().map(bc_simple).unwrap_or_default();
        let server = handler_cases(class, "getServerGuiElement");
        let client = handler_cases(class, "getClientGuiElement");
        for id in server.keys().chain(client.keys()).copied().collect::<BTreeSet<_>>() {
            handlers.entry(id).or_insert((handler.clone(), client.get(&id).cloned(), server.get(&id).cloned()));
        }
    }
    let mut output = Vec::new();
    let mut seen = BTreeSet::new();
    for (block_id, block_class) in block_bindings {
        let Some(block) = by_simple(block_class) else { continue };
        for gui_id in compiled_open_gui_ids(block) {
            let Some((handler, screen, menu)) = handlers.get(&gui_id) else { continue };
            let gui_key = gui_id.to_string();
            let key = linked_block_key(block_id, &gui_key);
            if !seen.insert(key.clone()) { continue; }
            let mut warnings = Vec::new();
            let slots = menu.as_deref().and_then(by_simple).map(compiled_container_slots).unwrap_or_default();
            if slots.is_empty() && menu.is_some() {
                warnings.push(format!("No constant Slot positions were recovered from container {}.", menu.clone().unwrap_or_default()));
            }
            let (texture, width, height) = screen.as_deref().and_then(by_simple).map(compiled_screen_info)
                .unwrap_or((None, None, None));
            if texture.is_none() && screen.is_some() {
                warnings.push(format!("Could not resolve a static texture for GUI screen {}.", screen.clone().unwrap_or_default()));
            }
            warnings.push(
                "Bytecode-recovered GUI: only constant slot positions, texture and size are reconstructed; buttons, progress bars and machine logic need dedicated adapters.".to_owned()
            );
            let (requires_sneaking, requires_not_sneaking) =
                compiled_gui_activation_requirements(block, Some(gui_id));
            output.push(NativeGuiPlan {
                key,
                source_gui_id: gui_key,
                source_handler_class: handler.clone(),
                source_screen_class: screen.clone().unwrap_or_default(),
                source_menu_class: menu.clone().unwrap_or_default(),
                source_path: String::new(),
                texture_path: texture,
                image_width: width.unwrap_or(176),
                image_height: height.unwrap_or(166),
                slots,
                buttons: Vec::new(),
                associated_blocks: vec![block_id.clone()],
                associated_items: Vec::new(),
                requires_sneaking,
                requires_not_sneaking,
                item_potion_effects: None,
                warnings,
            });
        }
    }
    output.extend(discover_enum_registered_guis(index, block_bindings, &seen));
    output.sort_by(|a, b| a.associated_blocks.cmp(&b.associated_blocks).then(a.source_gui_id.cmp(&b.source_gui_id)));
    output
}

/// Compiled-bytecode counterpart for item classes which open legacy GUI handlers.
pub fn discover_compiled_item_guis(index: &CompiledRegistryIndex, item_bindings: &[(String, String)]) -> Vec<NativeGuiPlan> {
    let mut guis = discover_compiled_block_guis(index, item_bindings);
    guis.retain(|gui| !gui.associated_blocks.is_empty());
    for gui in &mut guis {
        let Some(item_id) = gui.associated_blocks.first().cloned() else { continue };
        gui.associated_blocks.clear();
        gui.associated_items = vec![item_id.clone()];
        gui.key = format!("item_{}_{}", snake(&item_id), snake(&gui.source_gui_id));
        gui.warnings.push("Recovered the item-backed menu binding from compiled bytecode. Player/item-specific data synchronization and custom packet behavior still require a source-specific adapter.".to_owned());
    }
    guis
}
fn pascal_case(constant: &str) -> String {
    constant.split('_').filter(|p| !p.is_empty()).map(|part| {
        let lower = part.to_ascii_lowercase();
        let mut chars = lower.chars();
        chars.next().map(|c| c.to_ascii_uppercase().to_string() + chars.as_str()).unwrap_or_default()
    }).collect()
}

/// Handlers that dispatch through an inner enum of GUIs (`RegisteredGuis.MODULATOR`)
/// instead of a plain int switch. Containers/screens are paired by name
/// (`MODULATOR` -> `ContainerModulator` / `GuiModulator`) and blocks by registry name.
fn discover_enum_registered_guis(
    index: &CompiledRegistryIndex,
    block_bindings: &[(String, String)],
    seen: &BTreeSet<String>,
) -> Vec<NativeGuiPlan> {
    let by_simple = |name: &str| -> Option<&ClassFile> {
        index.classes.get(name).and_then(|info| index.parsed_class_paths.get(&info.path)).map(|c| c.as_ref())
    };
    let mut output = Vec::new();
    let mut emitted = BTreeSet::new();
    for handler in index.parsed_classes.values().filter(|c| c.interfaces_contain("IGuiHandler")) {
        let Some(handler_name) = handler.this_name() else { continue };
        let handler_simple = bc_simple(handler_name);
        for enum_class in index.parsed_classes.values() {
            let Some(enum_name) = enum_class.this_name() else { continue };
            if !enum_name.starts_with(&format!("{handler_name}$")) || enum_class.super_name() != Some("java/lang/Enum") { continue; }
            let own_descriptor = format!("L{enum_name};");
            for field in enum_class.fields.iter().filter(|f| f.descriptor == own_descriptor && f.access_flags & 0x4000 != 0) {
                let pascal = pascal_case(&field.name);
                let menu = format!("Container{pascal}");
                let screen = format!("Gui{pascal}");
                let Some(menu_class) = by_simple(&menu) else { continue };
                let normalize = |value: &str| value.chars().filter(|c| c.is_ascii_alphanumeric())
                    .collect::<String>().to_ascii_lowercase();
                let wanted = normalize(&field.name);
                let mut linked: Vec<String> = block_bindings.iter()
                    .filter(|(block_id, _)| normalize(block_id) == wanted)
                    .map(|(block_id, _)| block_id.clone()).collect();
                if linked.is_empty() {
                    // Blocks whose bytecode references the enum constant (super(name, RegisteredGuis.X.getId())
                    // or openGui(..., RegisteredGuis.X.getId(), ...)) open this GUI.
                    let referencing: BTreeSet<String> = index.parsed_classes.values()
                        .filter(|class| class.methods.iter().filter_map(|method| method.code.as_ref()).any(|code| {
                            decode_instructions(&code.code).map(|instructions| instructions.iter().any(|instruction| {
                                instruction.opcode == 0xb2 && instruction.operands.len() >= 2
                                    && class.member_reference(u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]))
                                        .is_some_and(|(owner, name, _)| owner == enum_name && name == field.name)
                            })).unwrap_or(false)
                        }))
                        .filter_map(|class| class.this_name().map(|name| bc_simple(name).to_owned()))
                        .filter(|name| name.starts_with("Block"))
                        .map(|name| normalize(name.trim_start_matches("Block")))
                        .collect();
                    linked = block_bindings.iter()
                        .filter(|(block_id, class_name)| referencing.contains(&normalize(block_id))
                            || by_simple(class_name).is_some_and(|class| class.this_name().is_some_and(|n| referencing.contains(&normalize(bc_simple(n).trim_start_matches("Block"))))))
                        .map(|(block_id, _)| block_id.clone()).collect();
                }
                if linked.is_empty() {
                    // Registry names often drop or add separators or a suffix
                    // (`COMPRESSION_TABLE` vs `compressiontable_block`); accept a
                    // single unambiguous containment match only.
                    let loose: Vec<String> = block_bindings.iter()
                        .filter(|(block_id, _)| { let id = normalize(block_id); id.contains(&wanted) || (id.len() >= 6 && wanted.contains(&id)) })
                        .map(|(block_id, _)| block_id.clone()).collect();
                    if loose.len() == 1 { linked = loose; }
                }
                let key = linked_block_key(linked.first().map(String::as_str).unwrap_or(&field.name.to_ascii_lowercase()), &field.name.to_ascii_lowercase());
                if seen.contains(&key) || !emitted.insert(key.clone()) { continue; }
                let slots = compiled_container_slots(menu_class);
                let (texture, width, height) = by_simple(&screen).map(compiled_screen_info).unwrap_or((None, None, None));
                let mut warnings = vec![
                    "Bytecode-recovered GUI: only constant slot positions, texture and size are reconstructed; buttons, progress bars and machine logic need dedicated adapters.".to_owned(),
                ];
                if linked.is_empty() {
                    warnings.push(format!("No registered block matched GUI {}; it has a menu and screen but nothing opens it yet.", field.name));
                }
                let linked_activation = linked.iter()
                    .filter_map(|block_id| {
                        let class_name = block_bindings.iter()
                            .find(|(candidate_id, _)| candidate_id == block_id)
                            .map(|(_, class_name)| class_name)?;
                        by_simple(class_name)
                            .map(|class| compiled_gui_activation_requirements(class, None))
                    })
                    .collect::<BTreeSet<_>>();
                let (requires_sneaking, requires_not_sneaking) =
                    if linked_activation.len() == 1 {
                        linked_activation.iter().next().copied().unwrap_or((false, false))
                    } else {
                        (false, false)
                    };
                output.push(NativeGuiPlan {
                    key,
                    source_gui_id: field.name.clone(),
                    source_handler_class: handler_simple.clone(),
                    source_screen_class: if by_simple(&screen).is_some() { screen } else { String::new() },
                    source_menu_class: menu,
                    source_path: String::new(),
                    texture_path: texture,
                    image_width: width.unwrap_or(176),
                    image_height: height.unwrap_or(166),
                    slots,
                    buttons: Vec::new(),
                    associated_blocks: linked,
                    associated_items: Vec::new(),
                    requires_sneaking,
                    requires_not_sneaking,
                    item_potion_effects: None,
                    warnings,
                });
            }
        }
    }
    output
}
