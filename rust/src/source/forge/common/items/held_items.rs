use regex::Regex;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use walkdir::WalkDir;

use crate::source::forge::common::items::source::EquipmentSource;
use crate::bytecode::{decode_instructions, ClassFile, ConstantValue, Instruction};

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct LegacyItemModeUpdatePlan {
    pub registry_name: String,
    pub tag: String,
    /// True for an integer mode; false for a boolean toggle.
    pub integer_mode: bool,
    /// Modern CustomModelData offset needed when source overrides have no base layer.
    pub model_data_offset: i32,
    /// Optional second NBT integer containing the number of available states.
    pub cycle_limit_tag: Option<String>,
    /// Recovered constructor registration value used to initialize the per-stack limit.
    pub cycle_limit: Option<u32>,
    /// Mode-indexed tooltip lines extracted from legacy getInformation switches.
    pub mode_tooltip_lines: Vec<Vec<String>>,
    /// Opposite-hand item required for the source's paired-state tooltip, when present.
    pub paired_item_registry_name: Option<String>,
    /// Tooltip lines shown when the matching twin is absent or present.
    pub unpaired_tooltip_lines: Vec<String>,
    pub paired_tooltip_lines: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct LegacyStackCooldownMode {
    pub tag: String,
    pub compare_value: i32,
    pub equals_millis: u32,
    pub otherwise_millis: u32,
    pub offhand_item_classes: Vec<String>,
    pub offhand_item_registry_names: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct LegacyUseEffect {
    pub effect_field: String,
    pub duration_ticks: u32,
    pub amplifier: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct LegacyUseReleasePlan {
    /// Every direct registered effect applied by the recovered callback, in source order.
    pub effects: Vec<LegacyUseEffect>,
    pub effect_field: Option<String>,
    pub effect_duration_ticks: u32,
    pub effect_amplifier: u32,
    pub consumes_item: bool,
    pub consume_count: u32,
    /// Optional single literal comparison guarding the entire early-release action.
    pub time_left_operator: Option<String>,
    pub time_left_threshold: Option<u32>,
}

#[derive(Debug, Clone, Serialize)]
pub struct LegacyUseTickPlan {
    /// Every direct registered effect applied by the recovered callback, in source order.
    pub effects: Vec<LegacyUseEffect>,
    pub effect_field: String,
    pub effect_duration_ticks: u32,
    pub effect_amplifier: u32,
    /// Optional cadence expressed in elapsed use ticks (legacy callback count).
    pub interval_ticks: Option<u32>,
}

/// One mode-selected projectile variant retained by a held-item wrapper.
#[derive(Debug, Clone)]
pub struct LegacyHeldProjectileVariant {
    pub mode_value: i32,
    /// Comparison used when a launch branch is selected by a numeric NBT condition.
    /// "==" is used for switch cases; relational operators preserve threshold branches.
    pub mode_operator: String,
    pub upgraded: bool,
    /// Literal per-stack NBT integer mutations performed by this launch branch.
    pub stack_integer_updates: Vec<(String, i32)>,
    pub projectile_registry_name: String,
    pub generated_projectile_class: String,
    pub shot_count: u32,
    pub pitch_offset: f32,
    pub velocity: f32,
    pub inaccuracy: f32,
    pub return_behavior: Option<LegacyHeldProjectileReturn>,
}

/// Source-recovered return contract for a projectile launched by a held-item wrapper.
#[derive(Debug, Clone)]
pub struct LegacyHeldProjectileReturn {
    pub item_lock_tag: String,
    pub return_item_id: String,
    pub return_distance: f32,
    pub initial_speed: f32,
    pub maximum_speed: f32,
    pub speed_increment: f32,
    pub flight_timeout_ticks: Option<u32>,
    pub essence_tag: Option<String>,
}

/// Projectile launch behavior retained by a held-item wrapper.
#[derive(Debug, Clone)]
pub struct LegacyHeldProjectileUse {
    /// Set when the launch is selected by a legacy integer NBT mode.
    pub mode_tag: Option<String>,
    /// Empty for one direct launch; populated for mode-selected launches.
    pub variants: Vec<LegacyHeldProjectileVariant>,
    pub projectile_registry_name: String,
    pub generated_projectile_class: String,
    pub shot_count: u32,
    pub pitch_offset: f32,
    pub velocity: f32,
    pub inaccuracy: f32,
    pub return_behavior: Option<LegacyHeldProjectileReturn>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct LegacyMarkedBlockActionPlan {
    pub registry_name: String,
    pub block_registry_name: String,
    pub marker_count: u32,
    pub marker_x_prefix: String,
    pub marker_y_prefix: String,
    pub marker_z_prefix: String,
    pub marker_sentinel: i32,
    pub trace_distance: u32,
    pub placement_cooldown_millis: u32,
    pub detonation_cooldown_millis: u32,
    pub pull_ticks: u32,
    pub lifetime_ticks: u32,
    pub pull_box_radius: f32,
    pub pull_strength: f32,
    pub pull_sound_interval_ticks: u32,
    pub pull_sound_before_tick: u32,
    pub blast_box_radius: f32,
    pub blast_inner_radius: f32,
    pub inner_true_damage_multiplier: f32,
    pub outer_max_health_multiplier: f32,
    pub removed_lives: u32,
    pub placement_sound_registry_name: String,
    pub detonation_sound_registry_name: String,
    pub pull_sound_registry_name: String,
    pub blast_sound_registry_name: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct LegacyHeldItemPlan {
    pub registry_name: String,
    pub source_class: String,
    pub held_sound_id: Option<String>,
    pub held_sound_category: String,
    pub held_sound_volume: f32,
    pub held_sound_pitch: f32,
    pub held_interval_ticks: u32,
    /// The legacy heldTick only runs while this exact stack is being actively used.
    pub held_requires_active_use: bool,
    /// Per-stack NBT state updated while this item is actively held.
    pub held_state_tick: Option<LegacyInventoryTickPlan>,
    pub use_sound_id: Option<String>,
    pub use_sound_category: String,
    pub use_sound_volume: f32,
    pub use_sound_pitch: f32,
    /// Static animation used while the item is actively held for use.
    pub use_animation: Option<String>,
    /// Constant maximum duration for a held-use action.
    pub use_duration_ticks: Option<u32>,
    /// The legacy use hook explicitly starts the active-use session.
    pub use_starts_active_use: bool,
    /// Straight-line early-release effects and fixed stack consumption.
    pub release_using: Option<LegacyUseReleasePlan>,
    /// A source-recovered held-use tick effect with an elapsed-count cadence.
    pub use_tick: Option<LegacyUseTickPlan>,
    /// A conservative recovered Item#canContinueUsing predicate.
    pub can_continue_using: Option<String>,
    pub cooldown_ticks: u32,
    /// Static per-stack ItemCooldown duration, in milliseconds, when use writes lastUse.
    pub stack_cooldown_millis: Option<u32>,
    /// ItemCooldown uses the stack's ComplexCooldown integer instead of a fixed duration.
    pub stack_uses_complex_cooldown: bool,
    /// Branch-selected ItemCooldown duration captured into the stack at use time.
    pub stack_cooldown_mode: Option<LegacyStackCooldownMode>,
    /// Dedicated client-key mode update recovered from IModeSelect.
    pub mode_update: Option<LegacyItemModeUpdatePlan>,
    /// Server-side block markers and a mode-key action recovered from a legacy IModeSelect item.
    pub marked_block_action: Option<LegacyMarkedBlockActionPlan>,
    /// The legacy use hook only activates while the durability bar is hidden.
    pub use_requires_bar_hidden: bool,
    /// The legacy use action is only active while the player is sneaking.
    pub use_requires_sneaking: bool,
    /// The legacy use action is only active while the player is not sneaking.
    pub use_requires_not_sneaking: bool,
    pub use_requires_main_hand: bool,
    pub effect_field: Option<String>,
    pub effect_duration_ticks: u32,
    pub effect_amplifier: u32,
    /// Vanilla effect refreshed while this item is held and its NBT toggle is enabled.
    pub held_effect_registry_id: Option<String>,
    pub held_effect_tag: Option<String>,
    pub held_effect_duration_ticks: u32,
    pub held_effect_amplifier: u32,
    pub held_effect_interval_ticks: u32,
    /// A serialized custom-data list of potion effects applied to nearby entities.
    pub held_effect_list: Option<LegacyHeldEffectListPlan>,
    /// Source-recovered periodic radial movement and self-speed held aura.
    pub held_movement: Option<LegacyHeldMovementPlan>,
    /// Boolean NBT flag toggled by the item's right-click action.
    pub use_toggle_boolean_tag: Option<String>,
    pub use_toggle_default_value: Option<bool>,
    /// Right-click interactions that consume or damage the held stack.
    pub use_consumes_item: bool,
    /// Constant number consumed by right-click use; runtime-computed amounts fall back to one.
    pub use_consume_count: u32,
    pub use_damage_amount: u32,
    /// Integer mode state stored on the held stack and shown in its tooltip.
    pub use_integer_mode_tag: Option<String>,
    pub use_integer_mode_step: i32,
    pub use_integer_mode_wrap: Option<(i32, bool)>,
    pub use_on_block: Option<LegacyItemBlockPlacement>,
    /// Source-backed itemInteractionForEntity behavior and its legacy result.
    pub entity_interaction: Option<LegacyEntityInteractionPlan>,
    /// Source-backed hitEntity/func_77644_a post-hit callback.
    pub hit_entity: Option<LegacyHitEntityPlan>,
    /// Legacy onLeftClickEntity boolean: true cancels normal attack processing.
    pub left_click_entity: Option<LegacyLeftClickEntityPlan>,
    /// Per-stack state advanced by a source-backed legacy inventory update hook.
    pub inventory_tick: Option<LegacyInventoryTickPlan>,
    /// All registered effects applied when a legacy item use completes, in source order.
    pub finish_effects: Vec<LegacyUseEffect>,
    /// Effect and stack mutation performed when a legacy item use completes.
    pub finish_effect_field: Option<String>,
    pub finish_effect_duration_ticks: u32,
    pub finish_effect_amplifier: u32,
    pub finish_consumes_item: bool,
    /// Legacy finish-use callback explicitly returns an empty stack.
    pub finish_returns_empty: bool,
    /// Constant number consumed when finishing use; runtime-computed amounts fall back to one.
    pub finish_consume_count: u32,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct LegacyHeldEffectListPlan {
    /// Custom-data NBT list containing serialized MobEffectInstance compounds.
    pub tag: String,
    pub interval_ticks: u32,
    pub duration_ticks: u32,
    pub radius: f32,
    pub offhand_only: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct LegacyHeldMovementPlan {
    pub interval_ticks: u32,
    pub radius_x: f32,
    pub radius_y: f32,
    pub radius_z: f32,
    pub push_horizontal: f32,
    pub push_vertical: f32,
    pub base_max_speed: f32,
    pub sprint_max_speed: f32,
    pub sneak_max_speed: f32,
    pub horizontal_acceleration: f32,
    pub vertical_acceleration: f32,
}

#[derive(Debug, Clone, Serialize)]
pub struct LegacyEntityInteractionPlan {
    /// Legacy boolean result: true maps to SUCCESS, false maps to PASS.
    pub succeeds: bool,
    pub target_effects: Vec<LegacyUseEffect>,
    pub player_effects: Vec<LegacyUseEffect>,
    pub consumes_item: bool,
    pub consume_count: u32,
    pub damage_amount: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct LegacyHitEntityPlan {
    /// Legacy hitEntity boolean: true records the successful item hit/stat.
    pub succeeds: bool,
    pub target_effects: Vec<LegacyUseEffect>,
    pub attacker_effects: Vec<LegacyUseEffect>,
    pub consumes_item: bool,
    pub consume_count: u32,
    pub damage_amount: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct LegacyLeftClickEntityPlan {
    /// Legacy true means the item handled the click and cancels normal attack processing.
    pub cancels_attack: bool,
    pub target_effects: Vec<LegacyUseEffect>,
    pub player_effects: Vec<LegacyUseEffect>,
    pub consumes_item: bool,
    pub consume_count: u32,
    pub damage_amount: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct LegacyItemBlockPlacement {
    pub block_registry_name: String,
    /// True when the legacy behavior belongs before normal block activation.
    pub before_block_use: bool,
    /// Literal legacy result returned after a successful placement.
    pub success_result: String,
    pub place_adjacent_to_clicked_face: bool,
    pub require_air: bool,
    /// Source requires the user to be sneaking before this placement succeeds.
    pub requires_sneaking: bool,
    /// Source only allows block placement while the player is not sneaking.
    pub requires_not_sneaking: bool,
    pub consumes_item: bool,
    /// Constant number consumed by this block interaction; runtime-computed amounts fall back to one.
    pub consume_count: u32,
    pub damage_amount: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct LegacyInventoryTickPlan {
    pub boolean_tag: Option<String>,
    pub boolean_default: Option<bool>,
    pub integer_tag: Option<String>,
    pub integer_step: i32,
    pub integer_wrap: Option<(i32, bool)>,
    /// Read-only boolean state that must match before the tick mutation runs.
    pub required_boolean_tag: Option<String>,
    pub required_boolean_value: Option<bool>,
    pub interval_ticks: u32,
    pub requires_player: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct LegacyEffectTickPlan {
    pub effect_field: String,
    pub refresh_interval_ticks: u32,
    pub maximum_amplifier: u32,
    pub burst_interval_base: u32,
    pub burst_interval_level_scale: u32,
    pub projectile_registry_name: String,
    pub projectile_class_name: String,
    pub burst_sound_id: String,
    pub burst_sound_category: String,
    pub burst_sound_volume: f32,
    pub burst_pitch_base: f32,
    pub burst_pitch_variance: f32,
    /// Legacy shootNoVel roll argument, preserved as modern shootFromRotation roll.
    pub burst_roll: f32,
    pub burst_speed: f32,
    pub burst_inaccuracy: f32,
    pub warnings: Vec<String>,
}

fn declared_method_body(source: &str, name: &str) -> Option<String> {
    let source = crate::source::java::strip_java_comments(source);
    let pattern = crate::parsing::regex_cache::cached_regex(&format!(
        r"(?is)\b(?:public|protected|private)\s+(?:(?:static|final|synchronized|native)\s+)*(?:[A-Za-z_$][A-Za-z0-9_$.]*(?:\s*<[^;{{}}]+>)?(?:\s*\[\])?\s+)+{}\s*\([^;{{}}]*\)\s*\{{",
        regex::escape(name)
    )).ok()?;
    for found in pattern.find_iter(&source) {
        let open = source[found.start()..found.end()].rfind('{')? + found.start();
        if let Ok((body, _)) = crate::source::java::extract_balanced(&source, open, '{', '}') {
            return Some(body);
        }
    }
    None
}

fn method_body(source: &str, names: &[&str]) -> Option<String> {
    for name in names {
        let pattern = crate::parsing::regex_cache::cached_regex(&format!(r"(?s)\b{}\s*\(", regex::escape(name))).ok()?;
        for found in pattern.find_iter(source) {
            let open_paren = source[found.start()..].find('(')? + found.start();
            let mut depth = 0usize;
            let mut close_paren = None;
            for (offset, ch) in source[open_paren..].char_indices() {
                match ch {
                    '(' => depth += 1,
                    ')' => {
                        depth = depth.saturating_sub(1);
                        if depth == 0 {
                            close_paren = Some(open_paren + offset);
                            break;
                        }
                    }
                    _ => {}
                }
            }
            let close_paren = close_paren?;
            let tail = &source[close_paren + 1..];
            let Some(relative_open) = tail.find('{') else { continue };
            let open_brace = close_paren + 1 + relative_open;
            let mut braces = 0usize;
            let mut close_brace = None;
            for (offset, ch) in source[open_brace..].char_indices() {
                match ch {
                    '{' => braces += 1,
                    '}' => {
                        braces = braces.saturating_sub(1);
                        if braces == 0 {
                            close_brace = Some(open_brace + offset);
                            break;
                        }
                    }
                    _ => {}
                }
            }
            if let Some(close_brace) = close_brace {
                return Some(source[open_brace + 1..close_brace].to_owned());
            }
        }
    }
    None
}

fn sound_call(source: &str) -> Option<(String, String, f32, f32)> {
    let regex = crate::parsing::regex_cache::cached_regex(
        r"(?is)\bSoundInit\s*\.\s*([A-Z0-9_]+)\s*,\s*(?:(?:SoundCategory|SoundSource)\s*\.\s*([A-Z0-9_]+)\s*,\s*)?(-?\d+(?:\.\d+)?)[fFdD]?\s*,\s*(-?\d+(?:\.\d+)?)[fFdD]?"
    ).ok()?;
    let capture = regex.captures(source)?;
    Some((
        capture.get(1)?.as_str().to_ascii_lowercase(),
        capture.get(2).map(|value| value.as_str().to_owned())
            .unwrap_or_else(|| "PLAYERS".to_owned()),
        capture.get(3)?.as_str().parse().ok()?,
        capture.get(4)?.as_str().parse().ok()?,
    ))
}

fn int_return(source: &str) -> Option<u32> {
    crate::parsing::regex_cache::cached_regex(r"(?is)\breturn\s+(\d+)\s*;").ok()?
        .captures(source)?
        .get(1)?.as_str().parse().ok()
}

fn source_constant_int_return(source: &str) -> Option<u32> {
    let returns = crate::parsing::regex_cache::cached_regex(r"(?is)\breturn\s+([^;]+)\s*;").ok()?;
    let mut selected = None::<u32>;
    let mut found = false;
    for capture in returns.captures_iter(source) {
        found = true;
        let value = capture.get(1)?.as_str().trim().parse::<u32>().ok()?;
        if selected.is_some_and(|previous| previous != value) {
            return None;
        }
        selected = Some(value);
    }
    if found { selected } else { None }
}

fn source_dynamic_cooldown_field(source: &str) -> Option<String> {
    let getter = declared_method_body(source, "getCooldown")?;
    let setter = declared_method_body(source, "setCooldown")?;
    let getter_field = crate::parsing::regex_cache::cached_regex(
        r"(?is)\breturn\s+(?:this\s*\.\s*)?([A-Za-z_$][A-Za-z0-9_$]*)\s*;"
    ).ok()?.captures(&getter)?.get(1)?.as_str().to_owned();
    let setter_field = crate::parsing::regex_cache::cached_regex(
        r"(?is)(?:this\s*\.\s*)?([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*[A-Za-z_$][A-Za-z0-9_$]*\s*;"
    ).ok()?.captures(&setter)?.get(1)?.as_str().to_owned();
    (getter_field == setter_field).then_some(getter_field)
}

fn source_constant_method_arguments(body: &str, method: &str) -> Option<Vec<u32>> {
    let pattern = crate::parsing::regex_cache::cached_regex(&format!(
        r"(?is)\b(?:this\s*\.\s*)?{}\s*\(\s*(\d+)\s*\)",
        regex::escape(method)
    )).ok()?;
    let values = pattern.captures_iter(body)
        .filter_map(|capture| capture.get(1)?.as_str().parse::<u32>().ok())
        .collect::<Vec<_>>();
    (!values.is_empty()).then_some(values)
}

fn source_stack_offhand_cooldown_mode(
    source: &str, use_body: &str, requires_bar_hidden: bool,
) -> Option<LegacyStackCooldownMode> {
    let item_cooldown_base = crate::parsing::regex_cache::cached_regex(
        r"(?is)\bextends\s+(?:[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*)*ItemCooldown\b"
    ).ok()?.is_match(source);
    if !item_cooldown_base || !requires_bar_hidden { return None; }
    let simple_body = declared_method_body(source, "hasSimpleCooldown")?;
    if source_constant_bool_return(&simple_body) != Some(false) { return None; }
    let writes_last_use = crate::parsing::regex_cache::cached_regex(
        r#"(?is)(?:func_74772_a|putLong|setLong)\s*\(\s*"lastUse"\s*,"#
    ).ok()?.is_match(use_body);
    if !writes_last_use { return None; }

    let declaration = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(?:boolean|var)\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*([^;]+);"
    ).ok()?;
    let (condition_variable, expression) = declaration.captures_iter(use_body).find_map(|capture| {
        let expression = capture.get(2)?.as_str();
        let uses_offhand = crate::parsing::regex_cache::cached_regex(r"(?is)(?:func_184592_cb|getHeldItemOffhand|getOffhandItem|getOffhandStack)")
            .ok()?.is_match(expression);
        (uses_offhand && expression.contains("instanceof")).then(|| (
            capture.get(1).unwrap().as_str().to_owned(), expression.to_owned()
        ))
    })?;

    let class_pattern = crate::parsing::regex_cache::cached_regex(r"(?is)\binstanceof\s+([A-Za-z_$][A-Za-z0-9_$.]*)").ok()?;
    let mut offhand_item_classes = class_pattern.captures_iter(&expression)
        .filter_map(|capture| capture.get(1).map(|value| {
            value.as_str().rsplit('.').next().unwrap_or(value.as_str()).to_owned()
        })).collect::<Vec<_>>();
    offhand_item_classes.sort();
    offhand_item_classes.dedup();
    if offhand_item_classes.is_empty() { return None; }

    let if_pattern = crate::parsing::regex_cache::cached_regex(r"(?is)\bif\s*\(").ok()?;
    for found in if_pattern.find_iter(use_body) {
        let condition_open = found.end().checked_sub(1)?;
        let (condition, condition_end) =
            crate::source::java::extract_balanced(use_body, condition_open, '(', ')').ok()?;
        if condition.trim() != condition_variable { continue; }
        let then_open = condition_end + use_body[condition_end..].find('{')?;
        let (then_body, then_end) =
            crate::source::java::extract_balanced(use_body, then_open, '{', '}').ok()?;
        let tail = use_body.get(then_end..)?;
        let else_offset = tail.find("else")?;
        let else_tail = tail.get(else_offset + 4..)?;
        let else_open = then_end + else_offset + 4 + else_tail.find('{')?;
        let (else_body, _) =
            crate::source::java::extract_balanced(use_body, else_open, '{', '}').ok()?;
        let writes = |body: &str| -> Option<(String, u32)> {
            let pattern = crate::parsing::regex_cache::cached_regex(
                r#"(?is)(?:func_74768_a|putInt|setInteger)\s*\(\s*"([^"]+)"\s*,\s*(\d+)\s*\)"#
            ).ok()?;
            let values = pattern.captures_iter(body).map(|capture| Some((
                capture.get(1)?.as_str().to_owned(),
                capture.get(2)?.as_str().parse::<u32>().ok()?
            ))).collect::<Option<Vec<_>>>()?;
            if values.len() != 1 { return None; }
            values.into_iter().next()
        };
        let (tag, offhand_millis) = writes(&then_body)?;
        let (else_tag, otherwise_millis) = writes(&else_body)?;
        if tag != else_tag || !(1..=3_600_000).contains(&offhand_millis)
            || !(1..=3_600_000).contains(&otherwise_millis)
            || offhand_millis == otherwise_millis { return None; }
        return Some(LegacyStackCooldownMode {
            tag, compare_value: -1, equals_millis: offhand_millis, otherwise_millis,
            offhand_item_classes, offhand_item_registry_names: Vec::new(),
        });
    }
    None
}

fn source_requires_main_hand(use_body: &str) -> bool {
    crate::parsing::regex_cache::cached_regex(
        r"(?is)\bif\s*\(\s*[A-Za-z_$][A-Za-z0-9_$]*\s*==\s*(?:EnumHand|InteractionHand)\s*\.\s*MAIN_HAND\s*\)"
    ).ok().is_some_and(|pattern| pattern.is_match(use_body))
}

fn source_stack_cooldown_mode(
    source: &str,
    use_body: &str,
    requires_bar_hidden: bool,
) -> Option<LegacyStackCooldownMode> {
    let item_cooldown_base = crate::parsing::regex_cache::cached_regex(
        r"(?is)\bextends\s+(?:[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*)*ItemCooldown\b"
    ).ok()?.is_match(source);
    if !item_cooldown_base || !requires_bar_hidden {
        return None;
    }
    let writes_last_use = crate::parsing::regex_cache::cached_regex(
        r#"(?is)(?:func_74772_a|putLong|setLong)\s*\(\s*"lastUse"\s*,"#
    ).ok()?.is_match(use_body);
    if !writes_last_use || source_dynamic_cooldown_field(source).is_none() {
        return None;
    }
    if let Some(simple_body) = declared_method_body(source, "hasSimpleCooldown") {
        if source_constant_bool_return(&simple_body) != Some(true) {
            return None;
        }
    }

    let mode_variable = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(?:int|short|byte)\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*(?:this\s*\.\s*)?getFireMode\s*\("
    ).ok()?.captures(use_body)?.get(1)?.as_str().to_owned();
    let getter_body = declared_method_body(source, "getFireMode")?;
    let mode_tag = crate::parsing::regex_cache::cached_regex(
        r#"(?is)(?:func_74762_e|getInteger|getInt)\s*\(\s*"([^"]+)"\s*\)"#
    ).ok()?.captures(&getter_body)?.get(1)?.as_str().to_owned();

    let setter_pattern = crate::parsing::regex_cache::cached_regex(r"(?is)\b(?:this\s*\.\s*)?setCooldown\s*\(").ok()?;
    if setter_pattern.find_iter(use_body).count() != 2 {
        return None;
    }

    let if_pattern = crate::parsing::regex_cache::cached_regex(r"(?is)\bif\s*\(").ok()?;
    for found in if_pattern.find_iter(use_body) {
        let open = found.end().checked_sub(1)?;
        let (condition, condition_end) =
            crate::source::java::extract_balanced(use_body, open, '(', ')').ok()?;
        let comparison = crate::parsing::regex_cache::cached_regex(&format!(
            r"(?is)^\s*{}\s*(==|!=)\s*(\d+)\s*$",
            regex::escape(&mode_variable)
        )).ok()?.captures(&condition);
        let Some(comparison) = comparison else { continue; };
        let operator = comparison.get(1)?.as_str();
        let compare_value = comparison.get(2)?.as_str().parse::<i32>().ok()?;
        if !(0..=256).contains(&compare_value) {
            return None;
        }

        // Preserve branch order: the first setCooldown call belongs to the
        // comparison's true branch, and the second belongs to its else branch.
        // We require exactly two constant writes in this callback and one mode
        // comparison, so we never guess between unrelated cooldown paths.
        let durations = source_constant_method_arguments(use_body, "setCooldown")?;
        if durations.len() != 2 {
            return None;
        }
        let true_duration = durations[0];
        let false_duration = durations[1];
        if true_duration == false_duration
            || !(1..=3_600_000).contains(&true_duration)
            || !(1..=3_600_000).contains(&false_duration) {
            return None;
        }

        let (equals_millis, otherwise_millis) = if operator == "==" {
            (true_duration, false_duration)
        } else {
            (false_duration, true_duration)
        };
        return Some(LegacyStackCooldownMode {
            tag: mode_tag,
            compare_value,
            equals_millis,
            otherwise_millis,
            offhand_item_classes: Vec::new(),
            offhand_item_registry_names: Vec::new(),
        });
    }
    None
}

fn source_mode_update_helper_bodies(source: &str, root_body: &str) -> Vec<String> {
    let call_pattern = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(?:this\s*\.\s*)?([A-Za-z_$][A-Za-z0-9_$]*)\s*\(\s*[A-Za-z_$][A-Za-z0-9_$]*"
    ).expect("constant source method-call pattern");
    let mut bodies = vec![root_body.to_owned()];
    let mut pending = call_pattern.captures_iter(root_body)
        .filter_map(|capture| capture.get(1).map(|value| value.as_str().to_owned()))
        .collect::<Vec<_>>();
    let mut visited = BTreeSet::<String>::new();
    for _ in 0..4 {
        let mut next = Vec::new();
        for name in pending {
            if !visited.insert(name.clone()) {
                continue;
            }
            let Some(body) = declared_method_body(source, &name) else {
                continue;
            };
            next.extend(call_pattern.captures_iter(&body)
                .filter_map(|capture| capture.get(1).map(|value| value.as_str().to_owned())));
            bodies.push(body);
        }
        pending = next;
        if pending.is_empty() {
            break;
        }
    }
    bodies
}

/// Recover a constructor parameter index from a field copied into an instance field.
fn source_constructor_field_parameter_index(
    source: &str, class_name: &str, field_name: &str,
) -> Option<usize> {
    let source = crate::source::java::strip_java_comments(source);
    let constructor = crate::parsing::regex_cache::cached_regex(&format!(r"(?is)\b{}\s*\(", regex::escape(class_name))).ok()?;
    let matches = constructor.find_iter(&source).collect::<Vec<_>>();
    if matches.len() != 1 { return None; }
    let found = matches[0];
    let open = found.end().checked_sub(1)?;
    let (parameters, parameter_end) =
        crate::source::java::extract_balanced(&source, open, '(', ')').ok()?;
    let parameter_name = crate::parsing::regex_cache::cached_regex(r"(?is)([A-Za-z_$][A-Za-z0-9_$]*)\s*$").ok()?;
    let names = if parameters.trim().is_empty() { Vec::new() } else {
        crate::source::java::split_top_level(&parameters, ',').into_iter()
            .map(|parameter| parameter_name.captures(&parameter)
                .and_then(|capture| capture.get(1))
                .map(|capture| capture.as_str().to_owned()))
            .collect::<Option<Vec<_>>>()?
    };
    let tail = source.get(parameter_end..)?;
    let body_offset = tail.find('{')?;
    let body_open = parameter_end + body_offset;
    let (body, _) = crate::source::java::extract_balanced(&source, body_open, '{', '}').ok()?;
    let assignment = crate::parsing::regex_cache::cached_regex(&format!(
        r"(?is)\bthis\s*\.\s*{}\s*=\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*;",
        regex::escape(field_name)
    )).ok()?;
    let parameter = assignment.captures(&body)?.get(1)?.as_str();
    names.iter().position(|name| name == parameter)
}

/// Resolve the constructor argument from the source registration naming this item.
fn source_registered_integer_constructor_argument(
    roots: &[PathBuf], class_name: &str, registry_name: &str, argument_index: usize,
) -> Option<u32> {
    let constructor = crate::parsing::regex_cache::cached_regex(&format!(r"(?is)\bnew\s+{}\s*\(", regex::escape(class_name))).ok()?;
    let integer = crate::parsing::regex_cache::cached_regex(r"(?is)^\s*([+-]?\d+)\s*$").ok()?;
    let mut selected = None::<u32>;
    let mut found = false;
    for root in roots {
        for entry in WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if !entry.file_type().is_file()
                || !entry.path().extension().is_some_and(|ext| ext.eq_ignore_ascii_case("java")) {
                continue;
            }
            let Ok(source) = fs::read_to_string(entry.path()) else { continue; };
            let source = crate::source::java::strip_java_comments(&source);
            for call in constructor.find_iter(&source) {
                let Some(open) = call.end().checked_sub(1) else { continue; };
                let Ok((arguments, _)) = crate::source::java::extract_balanced(&source, open, '(', ')') else {
                    continue;
                };
                let arguments = crate::source::java::split_top_level(&arguments, ',');
                let item_id = arguments.first().map(|arg| {
                    arg.trim().trim_matches('"').rsplit(':').next().unwrap_or("").to_owned()
                });
                if item_id.as_deref() != Some(registry_name) { continue; }
                let value = arguments.get(argument_index)
                    .and_then(|arg| integer.captures(arg))
                    .and_then(|capture| capture.get(1))
                    .and_then(|capture| capture.as_str().parse::<u32>().ok())?;
                if selected.is_some_and(|previous| previous != value) { return None; }
                selected = Some(value);
                found = true;
            }
        }
    }
    found.then_some(selected?).filter(|value| (1..=256).contains(value))
}

fn source_mode_cycle_limit(
    roots: &[PathBuf], class_name: &str, source: &str, registry_name: &str, limit_tag: &str,
) -> Option<u32> {
    let setter = crate::parsing::regex_cache::cached_regex(&format!(
        r#"(?is)(?:func_74768_a|putInt|setInteger)\s*\(\s*"{}"\s*,\s*this\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*\)"#,
        regex::escape(limit_tag)
    )).ok()?;
    let field = setter.captures(source)?.get(1)?.as_str();
    let index = source_constructor_field_parameter_index(source, class_name, field)?;
    source_registered_integer_constructor_argument(roots, class_name, registry_name, index)
}

fn source_mode_tooltip_lines(source: &str) -> Vec<Vec<String>> {
    let source = crate::source::java::strip_java_comments(source);
    let Some(body) = declared_method_body(&source, "func_77624_a")
        .or_else(|| declared_method_body(&source, "addInformation"))
        .or_else(|| declared_method_body(&source, "appendHoverText")) else {
            return Vec::new();
        };
    let Ok(switch_pattern) = crate::parsing::regex_cache::cached_regex(r"(?is)\bswitch\s*\(") else { return Vec::new(); };
    for matched in switch_pattern.find_iter(&body) {
        let open = matched.end().saturating_sub(1);
        let Ok((condition, after_condition)) =
            crate::source::java::extract_balanced(&body, open, '(', ')') else { continue; };
        if !condition.contains("getMode") { continue; }
        let mut brace = after_condition;
        while body.as_bytes().get(brace).is_some_and(|value| value.is_ascii_whitespace()) {
            brace += 1;
        }
        if body.as_bytes().get(brace) != Some(&b'{') { continue; }
        let Ok((switch_body, _)) = crate::source::java::extract_balanced(&body, brace, '{', '}') else {
            continue;
        };
        let Ok(case_pattern) = crate::parsing::regex_cache::cached_regex(r"(?m)\bcase\s+(\d+)\s*:") else { return Vec::new(); };
        let cases = case_pattern.captures_iter(&switch_body).filter_map(|capture| {
            Some((
                capture.get(0)?.start(),
                capture.get(0)?.end(),
                capture.get(1)?.as_str().parse::<usize>().ok()?,
            ))
        }).collect::<Vec<_>>();
        if cases.is_empty() { continue; }
        let maximum = cases.iter().map(|case| case.2).max().unwrap_or(0);
        if maximum > 64 { continue; }
        let mut result = vec![Vec::<String>::new(); maximum + 1];
        for (index, (_, end, mode)) in cases.iter().enumerate() {
            let branch_end = cases.get(index + 1).map(|next| next.0).unwrap_or(switch_body.len());
            result[*mode] = crate::conversion::items::lore::extract_legacy_lore(
                &switch_body[*end..branch_end]
            );
        }
        return result;
    }
    Vec::new()
}

fn source_paired_tooltip_state(source: &str) -> (Option<String>, Vec<String>, Vec<String>) {
    let source = crate::source::java::strip_java_comments(source);
    let Some(tooltip_body) = declared_method_body(&source, "func_77624_a")
        .or_else(|| declared_method_body(&source, "addInformation"))
        .or_else(|| declared_method_body(&source, "appendHoverText")) else {
            return (None, Vec::new(), Vec::new());
        };
    let paired_class = declared_method_body(&source, "isPaired")
        .and_then(|body| {
            crate::parsing::regex_cache::cached_regex(r"(?is)\binstanceof\s+([A-Za-z_$][A-Za-z0-9_$.]*)").ok()?
                .captures(&body)?.get(1).map(|value| value.as_str().rsplit('.').next().unwrap_or(value.as_str()).to_owned())
        });
    let Some(paired_class) = paired_class else { return (None, Vec::new(), Vec::new()); };
    let Ok(if_pattern) = crate::parsing::regex_cache::cached_regex(r"(?is)\bif\s*\(") else {
        return (None, Vec::new(), Vec::new());
    };
    for matched in if_pattern.find_iter(&tooltip_body) {
        let open = matched.end().saturating_sub(1);
        let Ok((condition, after_condition)) =
            crate::source::java::extract_balanced(&tooltip_body, open, '(', ')') else { continue; };
        if !condition.contains("isPaired") { continue; }
        let mut body_open = after_condition;
        while tooltip_body.as_bytes().get(body_open).is_some_and(|value| value.is_ascii_whitespace()) {
            body_open += 1;
        }
        if tooltip_body.as_bytes().get(body_open) != Some(&b'{') { continue; }
        let Ok((unpaired_body, body_end)) =
            crate::source::java::extract_balanced(&tooltip_body, body_open, '{', '}') else { continue; };
        let mut cursor = body_end;
        while tooltip_body.as_bytes().get(cursor).is_some_and(|value| value.is_ascii_whitespace()) {
            cursor += 1;
        }
        if !tooltip_body.get(cursor..).is_some_and(|tail| tail.starts_with("else")) { continue; }
        cursor += 4;
        while tooltip_body.as_bytes().get(cursor).is_some_and(|value| value.is_ascii_whitespace()) {
            cursor += 1;
        }
        if tooltip_body.as_bytes().get(cursor) != Some(&b'{') { continue; }
        let Ok((paired_body, _)) =
            crate::source::java::extract_balanced(&tooltip_body, cursor, '{', '}') else { continue; };
        let snake = |value: &str| {
            let value = value.strip_prefix("Item").unwrap_or(value);
            let mut output = String::new();
            let mut previous_lower_or_digit = false;
            for character in value.chars() {
                if character.is_ascii_alphanumeric() {
                    if character.is_ascii_uppercase() && previous_lower_or_digit {
                        output.push('_');
                    }
                    output.push(character.to_ascii_lowercase());
                    previous_lower_or_digit = character.is_ascii_lowercase() || character.is_ascii_digit();
                } else {
                    if !output.is_empty() && !output.ends_with('_') { output.push('_'); }
                    previous_lower_or_digit = false;
                }
            }
            output.trim_matches('_').to_owned()
        };
        let mate_id = snake(&paired_class);
        // Infer whether the then-branch describes a paired or unpaired state.
        // Legacy sources use both shapes: if (isPaired) ... else ... and
        // if (not paired) ... else ... (including != hand identity checks).
        let then_is_unpaired = condition.contains("!=")
            || crate::parsing::regex_cache::cached_regex(r"(?is)!\s*(?:this\s*\.\s*)?isPaired")
                .is_ok_and(|pattern| pattern.is_match(&condition));
        let (unpaired_lines, paired_lines) = if then_is_unpaired {
            (
                crate::conversion::items::lore::extract_legacy_lore(&unpaired_body),
                crate::conversion::items::lore::extract_legacy_lore(&paired_body),
            )
        } else {
            (
                crate::conversion::items::lore::extract_legacy_lore(&paired_body),
                crate::conversion::items::lore::extract_legacy_lore(&unpaired_body),
            )
        };
        return (
            (!mate_id.is_empty()).then_some(mate_id),
            unpaired_lines,
            paired_lines,
        );
    }
    (None, Vec::new(), Vec::new())
}

fn source_modulo_mode_cycle(bodies: &[String]) -> Option<(String, u32)> {
    let setters = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(?:func_74768_a|putInt|setInteger)\s*\("
    ).ok()?;
    let mut recovered = BTreeSet::<(String, u32)>::new();
    let all_bodies = bodies.join("\\n");
    for body in bodies {
        for matched in setters.find_iter(body) {
            let open = matched.end().saturating_sub(1);
            let Ok((arguments, _)) = crate::source::java::extract_balanced(body, open, '(', ')') else {
                continue;
            };
            let arguments = crate::source::java::split_top_level(&arguments, ',');
            if arguments.len() < 2 { continue; }
            let Some(tag) = crate::parsing::regex_cache::cached_regex(r#"(?is)^\s*"([^"]+)"\s*$"#).ok()?
                .captures(arguments[0].trim()).and_then(|capture| capture.get(1))
                .map(|value| value.as_str().to_owned()) else { continue; };
            let expression = arguments[1].trim();
            if !expression.contains("+ 1") && !expression.contains("+1") { continue; }
            let modulus = crate::parsing::regex_cache::cached_regex(r"(?is)%\s*(\d+)\s*$").ok()?
                .captures(expression).and_then(|capture| capture.get(1))
                .and_then(|value| value.as_str().parse::<u32>().ok())
                .filter(|value| (2..=64).contains(value));
            let Some(modulus) = modulus else { continue; };
            let getter = crate::parsing::regex_cache::cached_regex(&format!(
                r#"(?is)(?:func_74762_e|getInt|getInteger)\s*\(\s*"{}"\s*\)"#,
                regex::escape(&tag)
            )).ok()?;
            // Resolve indirect getMode(stack) helpers by confirming that the
            // same NBT state tag is read in the reachable helper bodies.
            if getter.is_match(expression) || getter.is_match(&all_bodies) {
                recovered.insert((tag, modulus));
            }
        }
    }
    (recovered.len() == 1).then(|| recovered.into_iter().next()).flatten()
}

/// `x = getInt(tag); ++x; if (x == N) x = 0; setInt(tag, x)` and
/// `t = getInt(tag); if (t < K) n = t + 1; else n = 0; setInt(tag, n)` style cycles.
fn source_wrap_mode_cycle(joined: &str) -> Option<(String, u32)> {
    let read = crate::parsing::regex_cache::cached_regex(
        r#"(?is)\b(?:int|var)\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*(?:[A-Za-z_$][A-Za-z0-9_$]*\s*(?:\([^()]*\))?\s*\.\s*)*(?:func_74762_e|getInteger|getInt)\s*\(\s*"([^"]+)"\s*\)"#
    ).ok()?;
    let mut found = BTreeSet::<(String, u32)>::new();
    for capture in read.captures_iter(joined) {
        let variable = regex::escape(capture.get(1)?.as_str());
        let tag = capture.get(2)?.as_str().to_owned();
        let equals_wrap = crate::parsing::regex_cache::cached_regex(&format!(
            r"(?is)(?:\+\+\s*{v}|{v}\s*\+\+|{v}\s*\+=\s*1)\s*;.*?if\s*\(\s*{v}\s*(?:==|>=)\s*(\d+)\s*\)\s*\{{?\s*{v}\s*=\s*0\s*;", v = variable
        )).ok()?;
        let less_wrap = crate::parsing::regex_cache::cached_regex(&format!(
            r"(?is)if\s*\(\s*{v}\s*<\s*(\d+)\s*\)\s*\{{?\s*[A-Za-z_$][A-Za-z0-9_$]*\s*=\s*{v}\s*\+\s*1\s*;\s*\}}?\s*else\s*\{{?\s*[A-Za-z_$][A-Za-z0-9_$]*\s*=\s*0\s*;", v = variable
        )).ok()?;
        let setter = crate::parsing::regex_cache::cached_regex(&format!(
            r#"(?is)(?:func_74768_a|putInt|setInteger)\s*\(\s*"{}"\s*,"#, regex::escape(&tag)
        )).ok()?;
        if !setter.is_match(joined) { continue; }
        if let Some(limit) = equals_wrap.captures(joined)
            .and_then(|c| c.get(1)).and_then(|v| v.as_str().parse::<u32>().ok()) {
            if (2..=64).contains(&limit) { found.insert((tag.clone(), limit)); }
        } else if let Some(limit) = less_wrap.captures(joined)
            .and_then(|c| c.get(1)).and_then(|v| v.as_str().parse::<u32>().ok()) {
            if (1..=63).contains(&limit) { found.insert((tag.clone(), limit + 1)); }
        }
    }
    (found.len() == 1).then(|| found.into_iter().next()).flatten()
}

fn source_item_mode_update_plan(
    registry_name: &str, source: &str,
) -> Option<LegacyItemModeUpdatePlan> {
    if !source.contains("IModeSelect") { return None; }
    let mode_tooltip_lines = source_mode_tooltip_lines(source);
    let (paired_item_registry_name, unpaired_tooltip_lines, paired_tooltip_lines) =
        source_paired_tooltip_state(source);
    let root_body = declared_method_body(source, "modeUpdate")?;
    let bodies = source_mode_update_helper_bodies(source, &root_body);
    let joined_bodies = bodies.join("\n");

    // N-state cycle: local = getInt(stateTag) + 1; if
    // local >= getInt(limitTag), local = 0; setInt(stateTag, local).
    let increment = crate::parsing::regex_cache::cached_regex(
        r#"(?is)\b(?:int|var)\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*(?:[A-Za-z_$][A-Za-z0-9_$]*\s*(?:\([^()]*\))?\s*\.\s*)*(?:func_74762_e|getInteger|getInt)\s*\(\s*"([^"]+)"\s*\)\s*\+\s*1\s*;"#
    ).ok()?;
    let mut cycles = Vec::<(String, String)>::new();
    for capture in increment.captures_iter(&joined_bodies) {
        let variable = capture.get(1)?.as_str();
        let state_tag = capture.get(2)?.as_str();
        let wrap = crate::parsing::regex_cache::cached_regex(&format!(
            r#"(?is)\bif\s*\(\s*{}\s*>=\s*(?:[A-Za-z_$][A-Za-z0-9_$]*\s*(?:\([^()]*\))?\s*\.\s*)*(?:func_74762_e|getInteger|getInt)\s*\(\s*"([^"]+)"\s*\)\s*\)\s*(?:\{{\s*)?{}\s*=\s*0\s*;"#,
            regex::escape(variable), regex::escape(variable)
        )).ok()?;
        let setter = crate::parsing::regex_cache::cached_regex(&format!(
            r#"(?is)(?:func_74768_a|putInt|setInteger)\s*\(\s*"{}"\s*,\s*{}\s*\)"#,
            regex::escape(state_tag), regex::escape(variable)
        )).ok()?;
        if let Some(limit) = wrap.captures(&joined_bodies)
            .filter(|_| setter.is_match(&joined_bodies))
            .and_then(|capture| capture.get(1))
            .map(|capture| capture.as_str().to_owned()) {
            cycles.push((state_tag.to_owned(), limit));
        }
    }
    cycles.sort();
    cycles.dedup();
    if cycles.len() == 1 {
        let (state_tag, limit_tag) = &cycles[0];
        return Some(LegacyItemModeUpdatePlan {
            registry_name: registry_name.rsplit(':').next().unwrap_or(registry_name).to_owned(),
            tag: state_tag.clone(),
            integer_mode: true,
            model_data_offset: 0,
            cycle_limit_tag: Some(limit_tag.clone()),
            cycle_limit: None,
            mode_tooltip_lines: mode_tooltip_lines.clone(),
            paired_item_registry_name: paired_item_registry_name.clone(),
            unpaired_tooltip_lines: unpaired_tooltip_lines.clone(),
            paired_tooltip_lines: paired_tooltip_lines.clone(),
        });
    }

    if let Some((state_tag, limit)) = source_modulo_mode_cycle(&bodies) {
        return Some(LegacyItemModeUpdatePlan {
            registry_name: registry_name.rsplit(':').next().unwrap_or(registry_name).to_owned(),
            tag: state_tag,
            integer_mode: true,
            model_data_offset: 0,
            cycle_limit_tag: None,
            cycle_limit: Some(limit),
            mode_tooltip_lines: mode_tooltip_lines.clone(),
            paired_item_registry_name: paired_item_registry_name.clone(),
            unpaired_tooltip_lines: unpaired_tooltip_lines.clone(),
            paired_tooltip_lines: paired_tooltip_lines.clone(),
        });
    }

    if let Some((state_tag, limit)) = source_wrap_mode_cycle(&joined_bodies) {
        return Some(LegacyItemModeUpdatePlan {
            registry_name: registry_name.rsplit(':').next().unwrap_or(registry_name).to_owned(),
            tag: state_tag,
            integer_mode: true,
            model_data_offset: 0,
            cycle_limit_tag: None,
            cycle_limit: Some(limit),
            mode_tooltip_lines: mode_tooltip_lines.clone(),
            paired_item_registry_name: paired_item_registry_name.clone(),
            unpaired_tooltip_lines: unpaired_tooltip_lines.clone(),
            paired_tooltip_lines: paired_tooltip_lines.clone(),
        });
    }

    let boolean_getter = crate::parsing::regex_cache::cached_regex(
        r#"(?is)(?:func_74767_n|getBoolean)\s*\(\s*"([^"]+)"\s*\)"#
    ).ok()?;
    let boolean_setter = crate::parsing::regex_cache::cached_regex(
        r#"(?is)(?:func_74757_a|putBoolean|setBoolean)\s*\(\s*"([^"]+)"\s*,"#
    ).ok()?;
    let negated_call = crate::parsing::regex_cache::cached_regex(
        r"(?is)!\s*(?:this\s*\.\s*)?[A-Za-z_$][A-Za-z0-9_$]*\s*\("
    ).ok()?.is_match(&joined_bodies)
        || crate::parsing::regex_cache::cached_regex(
            r"(?is)!\s*[A-Za-z_$][A-Za-z0-9_$.()\s]*?\.\s*(?:func_74767_n|getBoolean)\s*\("
        ).ok()?.is_match(&joined_bodies);
    let mut boolean_reads = BTreeSet::<String>::new();
    let mut boolean_writes = BTreeSet::<String>::new();
    for body in &bodies {
        boolean_reads.extend(boolean_getter.captures_iter(body)
            .filter_map(|capture| capture.get(1).map(|value| value.as_str().to_owned())));
        boolean_writes.extend(boolean_setter.captures_iter(body)
            .filter_map(|capture| capture.get(1).map(|value| value.as_str().to_owned())));
    }
    let boolean_candidates = if negated_call {
        boolean_reads.intersection(&boolean_writes).cloned().collect::<Vec<_>>()
    } else { Vec::new() };

    let integer_getter = crate::parsing::regex_cache::cached_regex(
        r#"(?is)(?:func_74762_e|getInteger|getInt)\s*\(\s*"([^"]+)"\s*\)"#
    ).ok()?;
    let integer_setter = crate::parsing::regex_cache::cached_regex(
        r#"(?is)(?:func_74768_a|putInt|setInteger)\s*\(\s*"([^"]+)"\s*,\s*([+-]?\d+)\s*\)"#
    ).ok()?;
    let mut integer_reads = BTreeSet::<String>::new();
    let mut integer_writes = BTreeMap::<String, BTreeSet<i32>>::new();
    for body in &bodies {
        integer_reads.extend(integer_getter.captures_iter(body)
            .filter_map(|capture| capture.get(1).map(|value| value.as_str().to_owned())));
        for capture in integer_setter.captures_iter(body) {
            let Some(tag) = capture.get(1).map(|value| value.as_str().to_owned()) else { continue; };
            let Some(value) = capture.get(2).and_then(|value| value.as_str().parse::<i32>().ok()) else { continue; };
            integer_writes.entry(tag).or_default().insert(value);
        }
    }
    let multi_state = integer_writes.iter().filter_map(|(tag, values)| {
        let top = *values.iter().next_back()?;
        (integer_reads.contains(tag) && top >= 2 && top <= 16
            && values.iter().copied().eq(0..=top)).then(|| (tag.clone(), (top + 1) as u32))
    }).collect::<Vec<_>>();
    if let [(state_tag, limit)] = multi_state.as_slice() {
        return Some(LegacyItemModeUpdatePlan {
            registry_name: registry_name.rsplit(':').next().unwrap_or(registry_name).to_owned(),
            tag: state_tag.clone(),
            integer_mode: true,
            model_data_offset: 0,
            cycle_limit_tag: None,
            cycle_limit: Some(*limit),
            mode_tooltip_lines: mode_tooltip_lines.clone(),
            paired_item_registry_name: paired_item_registry_name.clone(),
            unpaired_tooltip_lines: unpaired_tooltip_lines.clone(),
            paired_tooltip_lines: paired_tooltip_lines.clone(),
        });
    }
    let integer_candidates = integer_writes.into_iter().filter_map(|(tag, values)| {
        (integer_reads.contains(&tag) && values == BTreeSet::from([0, 1])).then_some(tag)
    }).collect::<Vec<_>>();
    match (boolean_candidates.as_slice(), integer_candidates.as_slice()) {
        ([tag], []) => Some(LegacyItemModeUpdatePlan {
            registry_name: registry_name.rsplit(':').next().unwrap_or(registry_name).to_owned(),
            tag: tag.clone(), integer_mode: false,
            model_data_offset: 0, cycle_limit_tag: None, cycle_limit: None,
            mode_tooltip_lines: mode_tooltip_lines.clone(),
            paired_item_registry_name: paired_item_registry_name.clone(),
            unpaired_tooltip_lines: unpaired_tooltip_lines.clone(),
            paired_tooltip_lines: paired_tooltip_lines.clone(),
        }),
        ([], [tag]) => Some(LegacyItemModeUpdatePlan {
            registry_name: registry_name.rsplit(':').next().unwrap_or(registry_name).to_owned(),
            tag: tag.clone(), integer_mode: true,
            model_data_offset: 0, cycle_limit_tag: None, cycle_limit: None,
            mode_tooltip_lines: mode_tooltip_lines.clone(),
            paired_item_registry_name: paired_item_registry_name.clone(),
            unpaired_tooltip_lines: unpaired_tooltip_lines.clone(),
            paired_tooltip_lines: paired_tooltip_lines.clone(),
        }),
        _ => None,
    }
}
fn source_constant_bool_return(source: &str) -> Option<bool> {
    let returns = crate::parsing::regex_cache::cached_regex(r"(?is)\breturn\s+([^;]+)\s*;").ok()?;
    let mut selected = None::<bool>;
    let mut found = false;
    for capture in returns.captures_iter(source) {
        found = true;
        let value = match capture.get(1)?.as_str().trim() {
            "true" => true,
            "false" => false,
            _ => return None,
        };
        if selected.is_some_and(|previous| previous != value) {
            return None;
        }
        selected = Some(value);
    }
    if found { selected } else { None }
}


fn source_uses_complex_stack_cooldown(source: &str, use_body: &str) -> bool {
    let item_cooldown_base = crate::parsing::regex_cache::cached_regex(
        r"(?is)\bextends\s+(?:[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*)*ItemCooldown\b"
    ).is_ok_and(|pattern| pattern.is_match(source));
    if !item_cooldown_base {
        return false;
    }
    let Some(simple_body) = declared_method_body(source, "hasSimpleCooldown") else {
        return false;
    };
    let has_complex_cooldown = crate::parsing::regex_cache::cached_regex(
        r#"(?is)(?:func_74768_a|putInt|setInteger)\s*\(\s*"ComplexCooldown"\s*,"#
    ).is_ok_and(|pattern| pattern.is_match(use_body));
    let writes_last_use = crate::parsing::regex_cache::cached_regex(
        r#"(?is)(?:func_74772_a|putLong|setLong)\s*\(\s*"lastUse"\s*,"#
    ).is_ok_and(|pattern| pattern.is_match(use_body));
    let explicitly_complex = crate::parsing::regex_cache::cached_regex(r"(?is)\breturn\s+false\s*;")
        .is_ok_and(|pattern| pattern.is_match(&simple_body));
    explicitly_complex && has_complex_cooldown && writes_last_use
}

fn source_stack_cooldown_millis(
    source: &str,
    use_body: &str,
    requires_bar_hidden: bool,
) -> Option<u32> {
    let item_cooldown_base = crate::parsing::regex_cache::cached_regex(
        r"(?is)\bextends\s+(?:[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*)*ItemCooldown\b"
    ).ok()?.is_match(source);
    if !item_cooldown_base || !requires_bar_hidden {
        return None;
    }
    let writes_last_use = crate::parsing::regex_cache::cached_regex(
        r#"(?is)(?:func_74772_a|putLong|setLong)\s*\(\s*"lastUse"\s*,"#
    ).ok()?.is_match(use_body);
    if !writes_last_use {
        return None;
    }
    if let Some(simple_body) = declared_method_body(source, "hasSimpleCooldown") {
        if source_constant_bool_return(&simple_body) != Some(true) {
            return None;
        }
    }
    let cooldown = match declared_method_body(source, "getCooldown") {
        Some(body) => source_constant_int_return(&body)?,
        None => 5_000,
    };
    (1..=3_600_000).contains(&cooldown).then_some(cooldown)
}

fn legacy_use_animation(value: &str) -> Option<String> {
    let normalized = value.trim().to_ascii_uppercase();
    match normalized.as_str() {
        "NONE" | "EAT" | "DRINK" | "BLOCK" | "BOW" | "SPEAR" | "CROSSBOW" => {
            Some(normalized)
        }
        _ => None,
    }
}


fn source_item_continue_use_behavior(source: &str) -> Option<String> {
    let source = crate::source::java::strip_java_comments(source);
    let signature = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(?:public|protected|private)\s+(?:final\s+)?boolean\s+canContinueUsing\s*\(\s*(?:[A-Za-z_$][A-Za-z0-9_$.]*\.)?ItemStack\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*,\s*(?:[A-Za-z_$][A-Za-z0-9_$.]*\.)?ItemStack\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*\)"
    ).ok()?;
    let parameters = signature.captures(&source)?;
    let old_stack = parameters.get(1)?.as_str();
    let new_stack = parameters.get(2)?.as_str();
    let body = declared_method_body(&source, "canContinueUsing")?;
    let compact = body.chars().filter(|character| !character.is_whitespace())
        .collect::<String>();

    if compact == "returntrue;" { return Some("always_true".to_owned()); }
    if compact == "returnfalse;" { return Some("always_false".to_owned()); }

    let same_item = format!(
        "return{old_stack}.getItem()=={new_stack}.getItem();"
    );
    if compact == same_item { return Some("same_item".to_owned()); }

    let different_item = format!(
        "return{old_stack}.getItem()!={new_stack}.getItem();"
    );
    if compact == different_item { return Some("different_item".to_owned()); }

    None
}


/// Inline source-declared void helpers only when every argument is a simple
/// variable reference. The expansion preserves surrounding guards, while the
/// lifecycle scanners still reject unsupported control flow and side effects.
fn source_void_helper(source: &str, name: &str) -> Option<(Vec<String>, String)> {
    let source = crate::source::java::strip_java_comments(source);
    let declaration = crate::parsing::regex_cache::cached_regex(&format!(
        r"(?is)\bvoid\s+{}\s*\(",
        regex::escape(name)
    )).ok()?;
    let matches = declaration.find_iter(&source).collect::<Vec<_>>();
    if matches.len() != 1 {
        return None;
    }
    let matched = matches.first()?;
    let parameter_open = matched.end().checked_sub(1)?;
    let (parameter_text, parameter_end) =
        crate::source::java::extract_balanced(&source, parameter_open, '(', ')').ok()?;
    let parameters = if parameter_text.trim().is_empty() {
        Vec::new()
    } else {
        let parameter_name = crate::parsing::regex_cache::cached_regex(
            r"(?is)([A-Za-z_$][A-Za-z0-9_$]*)\s*(?:\[\s*\])?\s*$"
        ).ok()?;
        crate::source::java::split_top_level(&parameter_text, ',')
            .into_iter()
            .map(|parameter| parameter_name.captures(&parameter)
                .and_then(|capture| capture.get(1))
                .map(|capture| capture.as_str().to_owned()))
            .collect::<Option<Vec<_>>>()?
    };
    let header_tail = source.get(parameter_end..)?;
    let body_offset = header_tail.find('{')?;
    let header = header_tail[..body_offset].trim();
    if !header.is_empty() && !header.starts_with("throws ") {
        return None;
    }
    let body_open = parameter_end + body_offset;
    let (body, _) = crate::source::java::extract_balanced(&source, body_open, '{', '}').ok()?;
    // A helper-local early exit would become an exit from its caller if
    // inlined, so those helpers remain unresolved.
    let exits = crate::parsing::regex_cache::cached_regex(r"(?is)\b(?:return|break|continue)\b").ok()?;
    if exits.is_match(&body) {
        return None;
    }
    Some((parameters, body))
}

fn replace_java_identifier(source: &str, identifier: &str, replacement: &str) -> String {
    let token = crate::parsing::regex_cache::cached_regex(
        r#"(?s)"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*'|[A-Za-z_$][A-Za-z0-9_$]*"#
    ).expect("Java identifier replacement token");
    token.replace_all(source, |capture: &regex::Captures<'_>| {
        let value = capture.get(0).map(|matched| matched.as_str()).unwrap_or("");
        if value == identifier { replacement.to_owned() } else { value.to_owned() }
    }).into_owned()
}

fn expand_source_void_callback_helpers_inner(
    source: &str,
    body: &str,
    depth: usize,
    stack: &mut BTreeSet<String>,
) -> String {
    if depth >= 4 {
        return body.to_owned();
    }
    let body = crate::source::java::strip_java_comments(body);
    let invocation = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(?:this\s*\.\s*)?([A-Za-z_$][A-Za-z0-9_$]*)\s*\("
    ).expect("source helper invocation pattern");
    let simple_argument = crate::parsing::regex_cache::cached_regex(
        r"(?is)^(?:this\s*\.\s*)?[A-Za-z_$][A-Za-z0-9_$]*(?:\s*\.\s*[A-Za-z_$][A-Za-z0-9_$]*)?$"
    ).expect("simple helper argument pattern");
    let controls = ["if", "for", "while", "switch", "catch", "synchronized", "new", "return", "throw", "super"];
    let mut output = String::with_capacity(body.len());
    let mut cursor = 0usize;

    for capture in invocation.captures_iter(&body) {
        let Some(full) = capture.get(0) else { continue; };
        let Some(name) = capture.get(1).map(|value| value.as_str()) else { continue; };
        // Only unqualified local calls and explicit this.helper() calls are
        // eligible. Do not replace SomeOther.helper() with this class's helper
        // body just because the method names happen to match.
        let prefix = body[..full.start()].trim_end();
        let unbraced_control = crate::parsing::regex_cache::cached_regex(
            r"(?is)(?:\b(?:if|for|while|else|do)\s*(?:\([^{}]*\))?|\bcase\s+[^:]+:|\bdefault:)\s*$"
        ).expect("unbraced control-flow prefix");
        if prefix.ends_with('.')
            || unbraced_control.is_match(prefix)
            || controls.contains(&name)
            || stack.contains(name) {
            continue;
        }
        let Some((parameters, helper_body)) = source_void_helper(source, name) else {
            continue;
        };
        let Some(open) = full.end().checked_sub(1) else { continue; };
        let Ok((arguments_text, call_end)) =
            crate::source::java::extract_balanced(&body, open, '(', ')') else {
                continue;
            };
        let after_arguments = body.get(call_end..).unwrap_or("");
        let trimmed = after_arguments.trim_start();
        let whitespace = after_arguments.len().saturating_sub(trimmed.len());
        if !trimmed.starts_with(';') {
            continue;
        }
        let statement_end = call_end + whitespace + 1;
        let arguments = if arguments_text.trim().is_empty() {
            Vec::new()
        } else {
            crate::source::java::split_top_level(&arguments_text, ',')
                .into_iter().map(|argument| argument.trim().to_owned()).collect()
        };
        if parameters.len() != arguments.len()
            || arguments.iter().any(|argument| !simple_argument.is_match(argument)) {
            continue;
        }

        let mut expanded = helper_body;
        for (parameter, argument) in parameters.iter().zip(arguments.iter()) {
            expanded = replace_java_identifier(&expanded, parameter, argument);
        }
        stack.insert(name.to_owned());
        let expanded = expand_source_void_callback_helpers_inner(
            source, &expanded, depth + 1, stack
        );
        stack.remove(name);

        // Inline straight-line statements directly so an enclosing callback
        // guard remains the sole control-flow wrapper. Local declarations or
        // nested branches remain visible to the strict residue checks below.
        output.push_str(&body[cursor..full.start()]);
        output.push_str(&expanded);
        cursor = statement_end;
    }
    output.push_str(&body[cursor..]);
    output
}

fn expand_source_void_callback_helpers(source: &str, body: &str) -> String {
    expand_source_void_callback_helpers_inner(source, body, 0, &mut BTreeSet::new())
}

fn source_item_release_behavior(
    source: &str,
    effect_fields: &BTreeSet<String>,
) -> Option<LegacyUseReleasePlan> {
    let signature = crate::parsing::regex_cache::cached_regex(
        r"(?is)\bvoid\s+(?:onPlayerStoppedUsing|func_77615_a)\s*\(\s*(?:[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*)*ItemStack\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*,\s*(?:[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*)*World\s+[A-Za-z_$][A-Za-z0-9_$]*\s*,\s*(?:[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*)*EntityLivingBase\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*,\s*int\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*\)"
    ).ok()?;
    let parameters = signature.captures(source)?;
    let stack_name = parameters.get(1)?.as_str();
    let entity_name = parameters.get(2)?.as_str();
    let time_left_name = parameters.get(3)?.as_str();
    let body = declared_method_body(source, "onPlayerStoppedUsing")
        .or_else(|| declared_method_body(source, "func_77615_a"))?;

    // A single top-level literal timeLeft comparison may guard the complete
    // action body. No else branch, compound predicate, or mixed gated/ungated
    // action is accepted.
    let mut time_left_condition = None::<(String, u32)>;
    let action_body = if let Some(found) = crate::parsing::regex_cache::cached_regex(r"(?is)^\s*if\s*\(")
        .ok()?.find(&body) {
        let condition_open = found.end().checked_sub(1)?;
        let (condition, condition_end) =
            crate::source::java::extract_balanced(&body, condition_open, '(', ')').ok()?;
        let condition_pattern = crate::parsing::regex_cache::cached_regex(&format!(
            r"(?is)^\s*{}\s*(==|!=|<=|>=|<|>)\s*(\d+)\s*$",
            regex::escape(time_left_name)
        )).ok()?;
        let captures = condition_pattern.captures(&condition)?;
        let operator = captures.get(1)?.as_str().to_owned();
        let threshold = captures.get(2)?.as_str().parse::<u32>().ok()
            .filter(|value| *value <= 72_000)?;
        let after_condition = body.get(condition_end..)?.trim_start();
        let block_open = body.len().checked_sub(after_condition.len())?;
        if !body.get(block_open..)?.starts_with('{') {
            return None;
        }
        let (guarded_body, branch_end) =
            crate::source::java::extract_balanced(&body, block_open, '{', '}').ok()?;
        if !body.get(branch_end..)?.trim().is_empty() {
            return None;
        }
        time_left_condition = Some((operator, threshold));
        guarded_body
    } else {
        body.clone()
    };
    let action_body = expand_source_void_callback_helpers(source, &action_body);

    let effect_pattern = crate::parsing::regex_cache::cached_regex(&format!(
        r"(?is)\b{}\s*\.\s*(?:addPotionEffect|func_70690_d)\s*\(\s*new\s+PotionEffect\s*\(\s*PotionInit\s*\.\s*([A-Z0-9_]+)\s*,\s*(\d+)(?:\s*,\s*(\d+))?\s*\)\s*\)\s*;?",
        regex::escape(entity_name)
    )).ok()?;
    let effects = effect_pattern.captures_iter(&action_body)
        .map(|capture| {
            let effect_field = capture.get(1)?.as_str().to_owned();
            if !effect_fields.contains(&effect_field) {
                return None;
            }
            let duration_ticks = capture.get(2)?.as_str().parse::<u32>().ok()
                .filter(|value| (1..=72_000).contains(value))?;
            let amplifier = capture.get(3)
                .and_then(|value| value.as_str().parse::<u32>().ok())
                .unwrap_or(0);
            if amplifier > 255 {
                return None;
            }
            Some(LegacyUseEffect { effect_field, duration_ticks, amplifier })
        })
        .collect::<Option<Vec<_>>>()?;
    let first_effect = effects.first();
    let effect_field = first_effect.map(|effect| effect.effect_field.clone());
    let effect_duration_ticks = first_effect.map(|effect| effect.duration_ticks).unwrap_or(0);
    let effect_amplifier = first_effect.map(|effect| effect.amplifier).unwrap_or(0);

    let mut remainder = effect_pattern.replace_all(&action_body, "").into_owned();
    let consumes_item = source_has_stack_consumption(&action_body);
    let consume_count = if consumes_item {
        source_stack_consume_count(&action_body)?
    } else {
        0
    };
    if consumes_item {
        let stack_name = regex::escape(stack_name);
        let shrink = crate::parsing::regex_cache::cached_regex(&format!(
            r"(?is)\b{stack_name}\s*\.\s*(?:func_190918_g|shrink)\s*\(\s*\d+\s*\)\s*;?"
        )).ok()?;
        remainder = shrink.replace_all(&remainder, "").into_owned();
        let stack_size = crate::parsing::regex_cache::cached_regex(&format!(
            r"(?is)(?:\b{stack_name}\s*\.\s*stackSize\s*(?:--|-\s*=\s*\d+|=\s*{stack_name}\s*\.\s*stackSize\s*-\s*\d+)\s*;?|--\s*{stack_name}\s*\.\s*stackSize\s*;?)"
        )).ok()?;
        remainder = stack_size.replace_all(&remainder, "").into_owned();
    }
    let residue = crate::parsing::regex_cache::cached_regex(r"[\s{};]+").ok()?
        .replace_all(&remainder, "");
    if !residue.is_empty() || (effects.is_empty() && !consumes_item) {
        return None;
    }

    Some(LegacyUseReleasePlan {
        effects,
        effect_field,
        effect_duration_ticks,
        effect_amplifier,
        consumes_item,
        consume_count,
        time_left_operator: time_left_condition.as_ref().map(|(operator, _)| operator.clone()),
        time_left_threshold: time_left_condition.map(|(_, threshold)| threshold),
    })
}

fn source_item_use_tick_behavior(
    source: &str,
    effect_fields: &BTreeSet<String>,
) -> Option<LegacyUseTickPlan> {
    let signature = crate::parsing::regex_cache::cached_regex(
        r"(?is)\bvoid\s+onUsingTick\s*\(\s*(?:[A-Za-z_$][A-Za-z0-9_$.]*\s*\.\s*)*ItemStack\s+[A-Za-z_$][A-Za-z0-9_$]*\s*,\s*(?:[A-Za-z_$][A-Za-z0-9_$.]*\s*\.\s*)*(?:EntityLivingBase|EntityPlayer)\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*,\s*int\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*\)"
    ).ok()?;
    let parameters = signature.captures(source)?;
    let entity_name = parameters.get(1)?.as_str();
    let count_name = parameters.get(2)?.as_str();
    let body = declared_method_body(source, "onUsingTick")?;
    let body = expand_source_void_callback_helpers(source, &body);

    let effect_pattern = crate::parsing::regex_cache::cached_regex(&format!(
        r"(?is)\b{}\s*\.\s*(?:addPotionEffect|func_70690_d)\s*\(\s*new\s+PotionEffect\s*\(\s*PotionInit\s*\.\s*([A-Z0-9_]+)\s*,\s*(\d+)(?:\s*,\s*(\d+))?\s*\)\s*\)\s*;?",
        regex::escape(entity_name)
    )).ok()?;
    let effects = effect_pattern.captures_iter(&body)
        .map(|capture| {
            let effect_field = capture.get(1)?.as_str().to_owned();
            if !effect_fields.contains(&effect_field) {
                return None;
            }
            let duration_ticks = capture.get(2)?.as_str().parse::<u32>().ok()
                .filter(|value| (1..=72_000).contains(value))?;
            let amplifier = capture.get(3)
                .and_then(|value| value.as_str().parse::<u32>().ok())
                .unwrap_or(0);
            if amplifier > 255 {
                return None;
            }
            Some(LegacyUseEffect { effect_field, duration_ticks, amplifier })
        })
        .collect::<Option<Vec<_>>>()?;
    if effects.is_empty() {
        return None;
    }
    let first_effect = effects.first()?;
    let effect_field = first_effect.effect_field.clone();
    let effect_duration_ticks = first_effect.duration_ticks;
    let effect_amplifier = first_effect.amplifier;

    // Removing all recovered effects must leave either no code (every held-use
    // tick) or one empty modulo guard. Any other branch/side effect is rejected
    // so the callback cannot become unconditional by accident.
    let remainder = effect_pattern.replace_all(&body, "");
    let compact = remainder.chars()
        .filter(|character| !character.is_whitespace())
        .collect::<String>();
    let interval_ticks = if compact.is_empty() {
        None
    } else {
        let escaped_count = regex::escape(count_name);
        let forward = crate::parsing::regex_cache::cached_regex(&format!(
            r"(?is)^if\(\(?{escaped_count}%(\d+)\)?==0\)\{{\}}$"
        )).ok()?;
        let reversed = crate::parsing::regex_cache::cached_regex(&format!(
            r"(?is)^if\(0==\(?{escaped_count}%(\d+)\)?\)\{{\}}$"
        )).ok()?;
        let forward_inline = crate::parsing::regex_cache::cached_regex(&format!(
            r"(?is)^if\(\(?{escaped_count}%(\d+)\)?==0\)$"
        )).ok()?;
        let reversed_inline = crate::parsing::regex_cache::cached_regex(&format!(
            r"(?is)^if\(0==\(?{escaped_count}%(\d+)\)?\)$"
        )).ok()?;
        let interval = forward.captures(&compact)
            .or_else(|| reversed.captures(&compact))
            .or_else(|| forward_inline.captures(&compact))
            .or_else(|| reversed_inline.captures(&compact))
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<u32>().ok())
            .filter(|value| (1..=72_000).contains(value))?;
        Some(interval)
    };

    Some(LegacyUseTickPlan {
        effects,
        effect_field,
        effect_duration_ticks,
        effect_amplifier,
        interval_ticks,
    })
}


/// Recover a conservative source finish-use callback. Direct potion effects,
/// fixed stack consumption, and ordinary stack/empty returns are retained;
/// conditional or unrelated logic is left unresolved.
fn source_item_finish_effects(
    source: &str,
    body: &str,
    effect_fields: &BTreeSet<String>,
) -> Option<(Vec<LegacyUseEffect>, Option<u32>)> {
    let source = crate::source::java::strip_java_comments(source);
    let signature = crate::parsing::regex_cache::cached_regex(
        r"(?is)\bItemStack\s+(?:onItemUseFinish|func_77654_b|finishUsingItem)\s*\(\s*(?:[A-Za-z_$][A-Za-z0-9_$.]*\s*\.\s*)*ItemStack\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*,\s*(?:[A-Za-z_$][A-Za-z0-9_$.]*\s*\.\s*)*World\s+[A-Za-z_$][A-Za-z0-9_$]*\s*,\s*(?:[A-Za-z_$][A-Za-z0-9_$.]*\s*\.\s*)*(?:EntityLivingBase|EntityPlayer)\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*\)"
    ).ok()?;
    let parameters = signature.captures(&source)?;
    let stack_name = parameters.get(1)?.as_str();
    let entity_name = parameters.get(2)?.as_str();
    let body = expand_source_void_callback_helpers(&source, body);

    let control_flow = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(?:if|for|while|switch|catch|try)\s*\("
    ).ok()?;
    if control_flow.is_match(&body) {
        return None;
    }

    let effect_pattern = crate::parsing::regex_cache::cached_regex(&format!(
        r"(?is)\b{}\s*\.\s*(?:addPotionEffect|func_70690_d)\s*\(\s*new\s+PotionEffect\s*\(\s*PotionInit\s*\.\s*([A-Z0-9_]+)\s*,\s*(\d+)(?:\s*,\s*(\d+))?\s*\)\s*\)\s*;?",
        regex::escape(entity_name)
    )).ok()?;
    let effects = effect_pattern.captures_iter(&body)
        .map(|capture| {
            let effect_field = capture.get(1)?.as_str().to_owned();
            if !effect_fields.contains(&effect_field) {
                return None;
            }
            let duration_ticks = capture.get(2)?.as_str().parse::<u32>().ok()
                .filter(|value| (1..=72_000).contains(value))?;
            let amplifier = capture.get(3)
                .and_then(|value| value.as_str().parse::<u32>().ok())
                .unwrap_or(0);
            if amplifier > 255 {
                return None;
            }
            Some(LegacyUseEffect { effect_field, duration_ticks, amplifier })
        })
        .collect::<Option<Vec<_>>>()?;

    let mut remainder = effect_pattern.replace_all(&body, "").into_owned();
    let stack = regex::escape(stack_name);
    let stack_consumption = crate::parsing::regex_cache::cached_regex(&format!(
        r"(?is)(?:\b{stack}\s*\.\s*(?:func_190918_g|shrink)\s*\(\s*\d+\s*\)\s*;?|\b{stack}\s*\.\s*stackSize\s*(?:--|-\s*=\s*\d+|=\s*{stack}\s*\.\s*stackSize\s*-\s*\d+)\s*;?|--\s*{stack}\s*\.\s*stackSize\s*;?)"
    )).ok()?;
    let consume_operations = stack_consumption.find_iter(&remainder).count();
    let consumes_item = source_has_stack_consumption(&body);
    let consume_count = if consumes_item {
        Some(source_stack_consume_count(&body)?)
    } else {
        None
    };
    if consumes_item {
        // The normalized plan has one fixed consume count, so reject multiple
        // decrement operations rather than under-consuming the finished stack.
        if consume_operations != 1 {
            return None;
        }
        let consume_count = source_stack_consume_count(&body)?;
        if !(1..=1024).contains(&consume_count) {
            return None;
        }
        remainder = stack_consumption.replace_all(&remainder, "").into_owned();
    }

    let return_stack = crate::parsing::regex_cache::cached_regex(&format!(
        r"(?is)\breturn\s+(?:{stack}|null|ItemStack\s*\.\s*(?:EMPTY|field_190927_a)|ItemStack\s*\.\s*empty\s*\(\s*\))\s*;?"
    )).ok()?;
    remainder = return_stack.replace_all(&remainder, "").into_owned();
    let residue = crate::parsing::regex_cache::cached_regex(r"[\s{};]+").ok()?
        .replace_all(&remainder, "");
    if !residue.is_empty() {
        return None;
    }
    Some((effects, consume_count))
}

fn source_item_use_animation(source: &str) -> Option<String> {
    let body = expanded_method_body(
        source,
        &["getItemUseAction", "func_77661_b", "getUseAnimation"],
    )?;
    let returns = crate::parsing::regex_cache::cached_regex(r"(?is)\breturn\s+([^;]+)\s*;").ok()?;
    let constant = crate::parsing::regex_cache::cached_regex(
        r"(?is)^\s*(?:EnumAction|UseAnim)\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*$"
    ).ok()?;
    let mut selected = None::<String>;
    let mut found_return = false;
    for capture in returns.captures_iter(&body) {
        found_return = true;
        let expression = capture.get(1)?.as_str();
        let value = constant.captures(expression)?.get(1)?.as_str();
        let value = legacy_use_animation(value)?;
        if selected.as_ref().is_some_and(|previous| previous != &value) {
            return None;
        }
        selected = Some(value);
    }
    if found_return { selected } else { None }
}

fn source_item_use_duration(source: &str) -> Option<u32> {
    let body = expanded_method_body(
        source,
        &["getMaxItemUseDuration", "func_77626_a", "getUseDuration"],
    )?;
    let returns = crate::parsing::regex_cache::cached_regex(r"(?is)\breturn\s+([^;]+)\s*;").ok()?;
    let mut selected = None::<u32>;
    let mut found_return = false;
    for capture in returns.captures_iter(&body) {
        found_return = true;
        let value = capture.get(1)?.as_str().trim().parse::<u32>().ok()?;
        if !(1..=72_000).contains(&value) {
            return None;
        }
        if selected.is_some_and(|previous| previous != value) {
            return None;
        }
        selected = Some(value);
    }
    if found_return { selected } else { None }
}

fn compiled_item_use_animation(
    class: &ClassFile,
    method: &crate::bytecode::MemberInfo,
) -> Option<String> {
    let instructions = method.code.as_ref()
        .and_then(|code| decode_instructions(&code.code).ok())?;
    let mut selected = None::<String>;
    let mut found_return = false;
    for (index, instruction) in instructions.iter().enumerate() {
        if instruction.opcode != 0xb0 {
            continue;
        }
        found_return = true;
        let field_instruction = index.checked_sub(1).and_then(|previous| instructions.get(previous))?;
        let (owner, field) = static_field_reference(class, field_instruction)?;
        let simple = owner.rsplit(['/', '.']).next().unwrap_or(&owner);
        if !matches!(simple, "EnumAction" | "UseAnim") {
            return None;
        }
        let value = legacy_use_animation(&field)?;
        if selected.as_ref().is_some_and(|previous| previous != &value) {
            return None;
        }
        selected = Some(value);
    }
    if found_return { selected } else { None }
}


fn compiled_item_continue_use_identity(
    class: &ClassFile,
    method: &crate::bytecode::MemberInfo,
) -> Option<String> {
    if method.access_flags & 0x0008 != 0
        || method.descriptor
            != "(Lnet/minecraft/item/ItemStack;Lnet/minecraft/item/ItemStack;)Z"
    {
        return None;
    }
    let instructions = method.code.as_ref()
        .and_then(|code| decode_instructions(&code.code).ok())?;
    if instructions.len() != 9
        || !matches!(instructions[4].opcode, 0xa5 | 0xa6)
        || instructions[4].operands.len() < 2
        || instructions[5].opcode != 0x04
        || instructions[6].opcode != 0xac
        || instructions[7].opcode != 0x03
        || instructions[8].opcode != 0xac
    {
        return None;
    }

    let old_stack_slot = compiled_entity_local_load_slot(&instructions[0])?;
    let new_stack_slot = compiled_entity_local_load_slot(&instructions[2])?;
    if !matches!((old_stack_slot, new_stack_slot), (1, 2) | (2, 1)) {
        return None;
    }

    for index in [1usize, 3usize] {
        let (owner, name, descriptor) =
            compiled_item_member_ref(class, &instructions[index])?;
        if owner.rsplit('/').next() != Some("ItemStack")
            || !matches!(name.as_str(), "getItem" | "func_77973_b")
            || !descriptor.starts_with("()L")
            || !descriptor.ends_with("Item;")
        {
            return None;
        }
    }

    let branch_delta = i16::from_be_bytes([
        instructions[4].operands[0], instructions[4].operands[1],
    ]) as i64;
    let target_offset = instructions[4].offset as i64 + branch_delta;
    if target_offset != instructions[7].offset as i64 {
        return None;
    }

    // Both paths return literal booleans. The branch targets false; the
    // fall-through path returns true, so IF_ACMPNE means same-item and
    // IF_ACMPEQ means different-item.
    Some(if instructions[4].opcode == 0xa6 {
        "same_item".to_owned()
    } else {
        "different_item".to_owned()
    })
}

fn compiled_item_continue_use_behavior(
    class: &ClassFile,
    method: &crate::bytecode::MemberInfo,
) -> Option<String> {
    if !method.descriptor.ends_with(")Z") { return None; }
    if let Some(identity_behavior) = compiled_item_continue_use_identity(class, method) {
        return Some(identity_behavior);
    }
    let instructions = method.code.as_ref()
        .and_then(|code| decode_instructions(&code.code).ok())?;
    let mut selected = None::<String>;
    let mut found_return = false;
    for (index, instruction) in instructions.iter().enumerate() {
        if instruction.opcode == 0xac {
            found_return = true;
            let value = index.checked_sub(1)
                .and_then(|previous| instructions.get(previous))
                .and_then(|previous| int_constant(class, previous))
                .filter(|value| matches!(value, 0 | 1))?;
            let value = if value == 1 { "always_true" } else { "always_false" }.to_owned();
            if selected.as_ref().is_some_and(|previous| previous != &value) {
                return None;
            }
            selected = Some(value);
        } else if !matches!(instruction.opcode, 0x00 | 0x03..=0x11) {
            // Any branch, invocation, field access, or stack operation requires
            // expression-level recovery; never turn it into a constant result.
            return None;
        }
    }
    if found_return { selected } else { None }
}



/// Assign direct compiled PotionEffect applications to the legacy entity-use
/// receiver immediately preceding each allocation. In the 1.12 callback
/// descriptor local 2 is the player and local 3 is the target.
fn compiled_entity_interaction_effects(
    class: &ClassFile,
    instructions: &[crate::bytecode::Instruction],
    effect_fields: &BTreeSet<String>,
    target_slot: usize,
    actor_slot: usize,
) -> Option<(Vec<LegacyUseEffect>, Vec<LegacyUseEffect>)> {
    let mut target_effects = Vec::<LegacyUseEffect>::new();
    let mut player_effects = Vec::<LegacyUseEffect>::new();
    let mut applied_effects = 0usize;

    for (index, instruction) in instructions.iter().enumerate() {
        let Some((owner, name, descriptor)) = compiled_item_member_ref(class, instruction) else {
            continue;
        };
        if matches!(name.as_str(), "addPotionEffect" | "func_70690_d") {
            applied_effects += 1;
            continue;
        }
        if name != "<init>" || owner.rsplit('/').next() != Some("PotionEffect")
            || !descriptor.ends_with("II)V") {
            continue;
        }

        let new_index = instructions[..index].iter().enumerate().rev()
            .find_map(|(candidate_index, candidate)| {
                if candidate.opcode != 0xbb || candidate.operands.len() < 2 {
                    return None;
                }
                let cp_index = u16::from_be_bytes([candidate.operands[0], candidate.operands[1]]);
                class.class_name(cp_index).and_then(|candidate_type| {
                    (candidate_type.rsplit('/').next() == Some("PotionEffect"))
                        .then_some(candidate_index)
                })
            })?;

        let mut receiver_index = new_index.checked_sub(1)?;
        if instructions[receiver_index].opcode == 0xc0 {
            receiver_index = receiver_index.checked_sub(1)?;
        }
        let receiver = &instructions[receiver_index];
        let receiver_slot = match receiver.opcode {
            0x2c => 2usize, // aload_2: EntityPlayer
            0x2d => 3usize, // aload_3: EntityLivingBase
            0x19 => *receiver.operands.first()? as usize,
            _ => return None,
        };
        if receiver_slot != target_slot && receiver_slot != actor_slot {
            return None;
        }

        let matching_fields = (new_index + 1..index).filter_map(|candidate_index| {
            let candidate = instructions.get(candidate_index)?;
            if candidate.opcode != 0xb2 {
                return None;
            }
            let (field_owner, field_name) = static_field_reference(class, candidate)?;
            (field_owner.ends_with("/PotionInit") || field_owner.ends_with(".PotionInit"))
                .then_some((candidate_index, field_name))
        }).collect::<Vec<_>>();
        if matching_fields.len() != 1 {
            return None;
        }
        let (field_index, effect_field) = matching_fields.into_iter().next()?;
        if !effect_fields.contains(&effect_field) {
            return None;
        }
        let values = instructions[field_index + 1..index].iter()
            .filter_map(|candidate| int_constant(class, candidate))
            .collect::<Vec<_>>();
        if values.len() != 2 {
            return None;
        }
        let duration_ticks = u32::try_from(values[0]).ok()
            .filter(|value| (1..=72_000).contains(value))?;
        let amplifier = u32::try_from(values[1]).ok()
            .filter(|value| *value <= 255)?;
        let effect = LegacyUseEffect { effect_field, duration_ticks, amplifier };
        if receiver_slot == target_slot {
            target_effects.push(effect);
        } else {
            player_effects.push(effect);
        }
    }

    if applied_effects != target_effects.len() + player_effects.len() {
        return None;
    }
    Some((target_effects, player_effects))
}


/// Expand one same-class void helper when its receiver and every argument
/// are direct local-variable loads. This keeps compiled legacy callback
/// semantics while refusing branches, helper chains, and computed arguments.
fn compiled_expand_single_void_item_helper(
    class: &ClassFile,
    method: &crate::bytecode::MemberInfo,
) -> Option<crate::bytecode::MemberInfo> {
    let root_code = method.code.as_ref()?;
    let root_instructions = decode_instructions(&root_code.code).ok()?;
    let class_owner = class.this_name();
    let mut helper_call = None::<(usize, String, String, bool)>;

    for (index, instruction) in root_instructions.iter().enumerate() {
        let Some((owner, name, descriptor)) = compiled_item_member_ref(class, instruction) else {
            continue;
        };
        if !class_owner.as_deref().is_some_and(|class_name| class_name == owner)
            || matches!(name.as_str(), "<init>" | "<clinit>") {
            continue;
        }
        if helper_call.is_some() {
            return None;
        }
        let called = class.methods.iter().find(|candidate| {
            candidate.name == name && candidate.descriptor == descriptor
        })?;
        if !descriptor.ends_with(")V") || called.code.is_none() {
            return None;
        }
        let is_static = called.access_flags & 0x0008 != 0;
        if (is_static && instruction.opcode != 0xb8)
            || (!is_static && !matches!(instruction.opcode, 0xb6 | 0xb7)) {
            return None;
        }
        helper_call = Some((index, name, descriptor, is_static));
    }

    let Some((call_index, helper_name, helper_descriptor, is_static)) = helper_call else {
        return Some(method.clone());
    };
    let helper_method = class.methods.iter().find(|candidate| {
        candidate.name == helper_name && candidate.descriptor == helper_descriptor
    })?;
    let helper_code = helper_method.code.as_ref()?;
    if !helper_code.exception_table.is_empty() {
        return None;
    }

    let args = helper_descriptor.split_once('(')?.1.split_once(')')?.0;
    let mut arg_types = Vec::<&str>::new();
    let mut cursor = 0usize;
    while cursor < args.len() {
        if !args[cursor..].starts_with('L') {
            // Primitive, array, and wide arguments need operand-stack analysis.
            return None;
        }
        let end = args[cursor..].find(';')? + cursor;
        arg_types.push(&args[cursor..=end]);
        cursor = end + 1;
    }

    let args_start = call_index.checked_sub(arg_types.len())?;
    let mut local_remap = BTreeMap::<usize, usize>::new();
    if !is_static {
        let receiver = root_instructions.get(args_start.checked_sub(1)?)?;
        if compiled_entity_local_load_slot(receiver)? != 0 {
            return None;
        }
        local_remap.insert(0, 0);
    }
    let mut helper_local = if is_static { 0usize } else { 1usize };
    for (argument_index, _) in arg_types.iter().enumerate() {
        let call_argument = root_instructions.get(args_start + argument_index)?;
        let root_local = compiled_entity_local_load_slot(call_argument)?;
        if local_remap.insert(helper_local, root_local).is_some() {
            return None;
        }
        helper_local += 1;
    }
    let replacement_start = if is_static { args_start } else { args_start.checked_sub(1)? };

    let helper_instructions = decode_instructions(&helper_code.code).ok()?;
    if helper_instructions.is_empty()
        || helper_instructions.iter().any(|instruction| {
            matches!(instruction.opcode, 0x99..=0xab | 0xbf | 0xc6..=0xc9 | 0xc4)
        })
        || helper_instructions.last()?.opcode != 0xb1
        || helper_instructions[..helper_instructions.len() - 1].iter()
            .any(|instruction| instruction.opcode == 0xb1)
    {
        return None;
    }

    let mut expanded_bytes = Vec::<u8>::new();
    for instruction in &root_instructions[..replacement_start] {
        expanded_bytes.push(instruction.opcode);
        expanded_bytes.extend_from_slice(&instruction.operands);
    }

    for instruction in &helper_instructions[..helper_instructions.len() - 1] {
        let mut remapped = instruction.clone();
        let local_slot = match remapped.opcode {
            0x2a => Some(0usize),
            0x2b => Some(1usize),
            0x2c => Some(2usize),
            0x2d => Some(3usize),
            0x19 => Some(*remapped.operands.first()? as usize),
            0x15..=0x18 | 0x36..=0x3a | 0x3b..=0x4e => {
                // These accesses might address helper-local temporaries, but
                // their lifetime is not remapped in this conservative path.
                return None;
            }
            _ => None,
        };
        if let Some(helper_slot) = local_slot {
            let root_slot = *local_remap.get(&helper_slot)?;
            if remapped.opcode == 0x19 {
                if root_slot <= 3 {
                    remapped.opcode = 0x2a + root_slot as u8;
                    remapped.operands.clear();
                } else {
                    remapped.operands[0] = u8::try_from(root_slot).ok()?;
                }
            } else if (0x2a..=0x2d).contains(&remapped.opcode) {
                if root_slot <= 3 {
                    remapped.opcode = 0x2a + root_slot as u8;
                } else {
                    remapped.opcode = 0x19;
                    remapped.operands = vec![u8::try_from(root_slot).ok()?];
                }
            }
        }
        expanded_bytes.push(remapped.opcode);
        expanded_bytes.extend_from_slice(&remapped.operands);
    }

    for instruction in &root_instructions[call_index + 1..] {
        expanded_bytes.push(instruction.opcode);
        expanded_bytes.extend_from_slice(&instruction.operands);
    }

    let mut expanded = method.clone();
    expanded.code = Some(crate::bytecode::CodeAttribute {
        code: expanded_bytes,
        ..root_code.clone()
    });
    Some(expanded)
}

/// Compiled entity-use adapter accepts literal results, fixed stack changes,
/// and direct registered potion effects with a proven target/player receiver.
fn compiled_entity_local_load_slot(instruction: &Instruction) -> Option<usize> {
    match instruction.opcode {
        0x2a => Some(0),
        0x2b => Some(1),
        0x2c => Some(2),
        0x2d => Some(3),
        0x19 => instruction.operands.first().map(|slot| *slot as usize),
        _ => None,
    }
}

/// Recover direct compiled entity interaction actions only when local slots
/// prove target/player identity and all other calls are explicitly supported.
fn compiled_item_entity_interaction(
    class: &ClassFile,
    method: &crate::bytecode::MemberInfo,
    effect_fields: &BTreeSet<String>,
) -> Option<LegacyEntityInteractionPlan> {
    if !method.descriptor.ends_with(")Z") {
        return None;
    }
    let expanded_method = compiled_expand_single_void_item_helper(class, method)?;
    let method = &expanded_method;
    let instructions = method.code.as_ref()
        .and_then(|code| decode_instructions(&code.code).ok())?;
    if instructions.iter().any(|instruction| {
        matches!(instruction.opcode, 0x99..=0xab | 0xbf | 0xc6..=0xc9)
    }) {
        return None;
    }
    let succeeds = compiled_constant_bool_return(class, method)?;
    let mut has_stack_mutation = false;
    let mut damage_calls = 0usize;
    let mut damage_amount = 0u32;

    for (index, instruction) in instructions.iter().enumerate() {
        if instruction.opcode == 0xb5 && instruction.operands.len() >= 2 {
            let cp_index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            if class.member_reference(cp_index)
                .is_some_and(|(_, field, descriptor)| field == "stackSize" && descriptor == "I") {
                has_stack_mutation = true;
                continue;
            }
            return None;
        }

        let Some((owner, name, descriptor)) = compiled_item_member_ref(class, instruction) else {
            continue;
        };
        let simple_owner = owner.rsplit('/').next().unwrap_or(&owner);
        match name.as_str() {
            "shrink" | "func_190918_g" if descriptor.ends_with("(I)V") => {
                has_stack_mutation = true;
            }
            "addPotionEffect" | "func_70690_d"
                if descriptor.ends_with("(Lnet/minecraft/potion/PotionEffect;)V") => {}
            "<init>" if simple_owner == "PotionEffect"
                && (descriptor.ends_with("II)V") || descriptor.ends_with("I)V")) => {}
            "damageItem" | "func_77972_a"
                if simple_owner == "ItemStack" && descriptor.contains("EntityPlayer;") => {
                damage_calls += 1;
                if damage_calls > 1 {
                    return None;
                }
                let stack_slot = index.checked_sub(3)
                    .and_then(|slot| instructions.get(slot))
                    .and_then(compiled_entity_local_load_slot)?;
                let amount = index.checked_sub(2)
                    .and_then(|slot| instructions.get(slot))
                    .and_then(|instruction| int_constant(class, instruction))
                    .and_then(|value| u32::try_from(value).ok())
                    .filter(|value| (1..=10_000).contains(value))?;
                let player_slot = index.checked_sub(1)
                    .and_then(|slot| instructions.get(slot))
                    .and_then(compiled_entity_local_load_slot)?;
                if stack_slot != 1 || player_slot != 2 {
                    return None;
                }
                damage_amount = amount;
            }
            _ => return None,
        }
    }

    let (target_effects, player_effects) =
        compiled_entity_interaction_effects(class, &instructions, effect_fields, 3, 2)?;
    let consume_count = compiled_stack_consume_count(class, &[instructions.clone()]);
    if has_stack_mutation != consume_count.is_some()
        || target_effects.len() + player_effects.len()
            != instructions.iter().filter(|instruction| {
                compiled_item_member_ref(class, instruction)
                    .is_some_and(|(_, name, _)| matches!(name.as_str(), "addPotionEffect" | "func_70690_d"))
            }).count() {
        return None;
    }
    Some(LegacyEntityInteractionPlan {
        succeeds,
        target_effects,
        player_effects,
        consumes_item: consume_count.is_some(),
        consume_count: consume_count.unwrap_or(0),
        damage_amount,
    })
}


/// Recover direct compiled Item#hitEntity callbacks. Unlike right-click entity
/// interaction, the legacy descriptor is (stack, target, attacker), so local
/// 2 is the target and local 3 is the attacker.
fn compiled_item_hit_entity_interaction(
    class: &ClassFile,
    method: &crate::bytecode::MemberInfo,
    effect_fields: &BTreeSet<String>,
) -> Option<LegacyHitEntityPlan> {
    if !method.descriptor.ends_with(")Z")
        || !method.descriptor.contains("EntityLivingBase;") {
        return None;
    }
    let expanded_method = compiled_expand_single_void_item_helper(class, method)?;
    let method = &expanded_method;
    let instructions = method.code.as_ref()
        .and_then(|code| decode_instructions(&code.code).ok())?;
    if instructions.iter().any(|instruction| {
        matches!(instruction.opcode, 0x99..=0xab | 0xbf | 0xc6..=0xc9)
    }) {
        return None;
    }
    let succeeds = compiled_constant_bool_return(class, method)?;
    let mut has_stack_mutation = false;
    let mut damage_calls = 0usize;
    let mut damage_amount = 0u32;

    for (index, instruction) in instructions.iter().enumerate() {
        if instruction.opcode == 0xb5 && instruction.operands.len() >= 2 {
            let cp_index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            if class.member_reference(cp_index)
                .is_some_and(|(_, field, descriptor)| field == "stackSize" && descriptor == "I") {
                has_stack_mutation = true;
                continue;
            }
            return None;
        }

        let Some((owner, name, descriptor)) = compiled_item_member_ref(class, instruction) else {
            continue;
        };
        let simple_owner = owner.rsplit('/').next().unwrap_or(&owner);
        match name.as_str() {
            "shrink" | "func_190918_g" if descriptor.ends_with("(I)V") => {
                has_stack_mutation = true;
            }
            "addPotionEffect" | "func_70690_d"
                if descriptor.ends_with("(Lnet/minecraft/potion/PotionEffect;)V") => {}
            "<init>" if simple_owner == "PotionEffect" && descriptor.ends_with("II)V") => {}
            "damageItem" | "func_77972_a"
                if simple_owner == "ItemStack" && descriptor.contains("EntityLivingBase;") => {
                damage_calls += 1;
                if damage_calls > 1 {
                    return None;
                }
                let stack_slot = index.checked_sub(3)
                    .and_then(|slot| instructions.get(slot))
                    .and_then(compiled_entity_local_load_slot)?;
                let amount = index.checked_sub(2)
                    .and_then(|slot| instructions.get(slot))
                    .and_then(|instruction| int_constant(class, instruction))
                    .and_then(|value| u32::try_from(value).ok())
                    .filter(|value| (1..=10_000).contains(value))?;
                let attacker_slot = index.checked_sub(1)
                    .and_then(|slot| instructions.get(slot))
                    .and_then(compiled_entity_local_load_slot)?;
                if stack_slot != 1 || attacker_slot != 3 {
                    return None;
                }
                damage_amount = amount;
            }
            _ => return None,
        }
    }

    let (target_effects, attacker_effects) =
        compiled_entity_interaction_effects(class, &instructions, effect_fields, 2, 3)?;
    let consume_count = compiled_stack_consume_count(class, &[instructions.clone()]);
    if has_stack_mutation != consume_count.is_some()
        || target_effects.len() + attacker_effects.len()
            != instructions.iter().filter(|instruction| {
                compiled_item_member_ref(class, instruction)
                    .is_some_and(|(_, name, _)| matches!(name.as_str(), "addPotionEffect" | "func_70690_d"))
            }).count() {
        return None;
    }
    Some(LegacyHitEntityPlan {
        succeeds,
        target_effects,
        attacker_effects,
        consumes_item: consume_count.is_some(),
        consume_count: consume_count.unwrap_or(0),
        damage_amount,
    })
}

fn compiled_item_use_duration(
    class: &ClassFile,
    method: &crate::bytecode::MemberInfo,
) -> Option<u32> {
    let instructions = method.code.as_ref()
        .and_then(|code| decode_instructions(&code.code).ok())?;
    let mut selected = None::<u32>;
    let mut found_return = false;
    for (index, instruction) in instructions.iter().enumerate() {
        if instruction.opcode != 0xac {
            continue;
        }
        found_return = true;
        let value = index.checked_sub(1)
            .and_then(|previous| instructions.get(previous))
            .and_then(|previous| int_constant(class, previous))
            .and_then(|value| u32::try_from(value).ok())?;
        if !(1..=72_000).contains(&value)
            || selected.is_some_and(|previous| previous != value) {
            return None;
        }
        selected = Some(value);
    }
    if found_return { selected } else { None }
}

fn legacy_vanilla_effect_id(field: &str) -> Option<&'static str> {
    match field {
        "field_76441_p" | "INVISIBILITY" => Some("minecraft:invisibility"),
        _ => None,
    }
}


fn compact_item_source_name(value: &str) -> String {
    value.chars().filter(|ch| ch.is_ascii_alphanumeric())
        .flat_map(char::to_lowercase).collect()
}

fn legacy_registered_block_for_field<'a>(
    field: &str,
    blocks: &'a [crate::source::forge::common::blocks::source::BlockSource],
) -> Option<&'a crate::source::forge::common::blocks::source::BlockSource> {
    let field = field.strip_prefix("BLOCK_").unwrap_or(field);
    let wanted = compact_item_source_name(field);
    blocks.iter().find(|block| {
        let registry = block.registry_name.rsplit(':').next().unwrap_or(&block.registry_name);
        let class = block.class_name.rsplit(['/', '.']).next().unwrap_or(&block.class_name);
        let class = class.strip_prefix("Block").unwrap_or(class);
        compact_item_source_name(registry) == wanted
            || compact_item_source_name(class) == wanted
            || compact_item_source_name(&block.class_name) == compact_item_source_name(field)
    })
}


fn source_has_stack_consumption(body: &str) -> bool {
    crate::parsing::regex_cache::cached_regex(
        r"(?is)(?:func_190918_g|shrink)\s*\(|\.\s*stackSize\s*(?:--|-=)|--\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*stackSize|\.\s*stackSize\s*=\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*stackSize\s*-\s*\d+"
    ).ok().is_some_and(|pattern| pattern.is_match(body))
}

fn source_stack_consume_count(body: &str) -> Option<u32> {
    let mut total_amount = 0u32;
    let mut operation_count = 0usize;
    let shrink = crate::parsing::regex_cache::cached_regex(
        r"(?is)(?:func_190918_g|shrink)\s*\(\s*([^)]+?)\s*\)"
    ).ok()?;
    for capture in shrink.captures_iter(body) {
        operation_count += 1;
        let Some(amount) = capture.get(1).and_then(|value| value.as_str().trim().parse::<u32>().ok())
            .filter(|value| (1..=1024).contains(value)) else {
                return None;
            };
        total_amount = total_amount.checked_add(amount)?;
    }

    let stack_size = crate::parsing::regex_cache::cached_regex(
        r"(?is)\.\s*stackSize\s*(--|-=\s*(\d+))"
    ).ok()?;
    for capture in stack_size.captures_iter(body) {
        operation_count += 1;
        let amount = capture.get(2)
            .and_then(|value| value.as_str().parse::<u32>().ok())
            .unwrap_or(1);
        if !(1..=1024).contains(&amount) { return None; }
        total_amount = total_amount.checked_add(amount)?;
    }

    let prefix_decrement = crate::parsing::regex_cache::cached_regex(
        r"(?is)--\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*stackSize\b"
    ).ok()?;
    for _ in prefix_decrement.find_iter(body) {
        operation_count += 1;
        total_amount = total_amount.checked_add(1)?;
    }

    let subtraction_assignment = crate::parsing::regex_cache::cached_regex(
        r"(?is)\.\s*stackSize\s*=\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*stackSize\s*-\s*(\d+)"
    ).ok()?;
    for capture in subtraction_assignment.captures_iter(body) {
        operation_count += 1;
        let Some(amount) = capture.get(1).and_then(|value| value.as_str().parse::<u32>().ok())
            .filter(|value| (1..=1024).contains(value)) else {
                return None;
            };
        total_amount = total_amount.checked_add(amount)?;
    }

    if operation_count == 0 {
        return None;
    }
    // Different or repeated decrements in a conditional body may belong to
    // alternate paths. Sum multiple operations only when the source is
    // straight-line; preserve the old one-operation behavior under guards.
    let control_flow = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(?:if|else|for|while|switch|try|catch)\b|&&|\|\||\?"
    ).ok()?;
    if operation_count > 1 && control_flow.is_match(body) {
        return None;
    }
    (1..=1024).contains(&total_amount).then_some(total_amount)
}

fn source_block_use_sneak_requirement(
    body: &str,
    placement_calls: &Regex,
) -> Option<(bool, bool)> {
    let if_pattern = crate::parsing::regex_cache::cached_regex(r"(?is)\bif\s*\(").ok()?;
    let sneak_condition = crate::parsing::regex_cache::cached_regex(
        r"(?is)^\s*(!\s*)?(?:[A-Za-z_$][A-Za-z0-9_$.]*\s*\.\s*)?(?:isSneaking|isShiftKeyDown|func_70093_af)\s*\(\s*\)\s*$"
    ).ok()?;
    let mut requirements = BTreeSet::<bool>::new();

    for found in if_pattern.find_iter(body) {
        let open = found.end().checked_sub(1)?;
        let (condition, condition_end) =
            crate::source::java::extract_balanced(body, open, '(', ')').ok()?;
        if !condition.to_ascii_lowercase().contains("sneak")
            && !condition.contains("func_70093_af") {
            continue;
        }
        let captures = sneak_condition.captures(&condition)?;
        let condition_is_sneaking = captures.get(1).is_none();

        let branch = body[condition_end..].trim_start();
        let (branch_body, tail, branch_returns) = if branch.starts_with('{') {
            let (contents, end) =
                crate::source::java::extract_balanced(branch, 0, '{', '}').ok()?;
            let trimmed = contents.trim_start();
            let returns = trimmed.starts_with("return ") || trimmed.starts_with("return;")
                || trimmed.starts_with("throw ");
            (contents, &branch[end..], returns)
        } else {
            let end = branch.find(';').map(|index| index + 1).unwrap_or(branch.len());
            let statement = branch[..end].to_owned();
            let trimmed = statement.trim_start();
            let returns = trimmed.starts_with("return ") || trimmed.starts_with("return;")
                || trimmed.starts_with("throw ");
            (statement, &branch[end..], returns)
        };

        let required_sneaking = if placement_calls.is_match(&branch_body) {
            condition_is_sneaking
        } else if branch_returns && placement_calls.is_match(tail) {
            !condition_is_sneaking
        } else {
            return None;
        };
        requirements.insert(required_sneaking);
    }

    if requirements.len() > 1 {
        return None;
    }
    match requirements.iter().next().copied() {
        Some(true) => Some((true, false)),
        Some(false) => Some((false, true)),
        None => Some((false, false)),
    }
}


/// Recover straight-line legacy entity-targeted item use. Only direct registered
/// effects, one fixed stack decrement, one fixed durability call, and one
/// literal boolean result are accepted; branches and helper calls stay open.
fn source_item_entity_interaction(
    source: &str,
    effect_fields: &BTreeSet<String>,
) -> Option<LegacyEntityInteractionPlan> {
    let source = crate::source::java::strip_java_comments(source);
    let signature = crate::parsing::regex_cache::cached_regex(
        r"(?is)\bboolean\s+itemInteractionForEntity\s*\(\s*(?:[A-Za-z_$][A-Za-z0-9_$.]*\s*\.\s*)*ItemStack\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*,\s*(?:[A-Za-z_$][A-Za-z0-9_$.]*\s*\.\s*)*(?:EntityPlayer|Player)\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*,\s*(?:[A-Za-z_$][A-Za-z0-9_$.]*\s*\.\s*)*(?:EntityLivingBase|LivingEntity)\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*,\s*(?:[A-Za-z_$][A-Za-z0-9_$.]*\s*\.\s*)*(?:EnumHand|InteractionHand)\s+[A-Za-z_$][A-Za-z0-9_$]*\s*\)"
    ).ok()?;
    let parameters = signature.captures(&source)?;
    let stack_name = parameters.get(1)?.as_str();
    let player_name = parameters.get(2)?.as_str();
    let target_name = parameters.get(3)?.as_str();
    let body = declared_method_body(&source, "itemInteractionForEntity")?;
    let body = expand_source_void_callback_helpers(&source, &body);

    let control_flow = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(?:if|for|while|switch|catch|try)\s*\("
    ).ok()?;
    if control_flow.is_match(&body) {
        return None;
    }
    let return_pattern = crate::parsing::regex_cache::cached_regex(r"(?is)\breturn\s+(true|false)\s*;").ok()?;
    let returns = return_pattern.captures_iter(&body).collect::<Vec<_>>();
    if returns.len() != 1 {
        return None;
    }
    let succeeds = returns[0].get(1)?.as_str().eq_ignore_ascii_case("true");

    let effects_for = |actor: &str| -> Option<Vec<LegacyUseEffect>> {
        let effect_pattern = crate::parsing::regex_cache::cached_regex(&format!(
            r"(?is)\b{}\s*\.\s*(?:addPotionEffect|func_70690_d)\s*\(\s*new\s+PotionEffect\s*\(\s*PotionInit\s*\.\s*([A-Z0-9_]+)\s*,\s*(\d+)(?:\s*,\s*(\d+))?\s*\)\s*\)\s*;?",
            regex::escape(actor)
        )).ok()?;
        effect_pattern.captures_iter(&body).map(|capture| {
            let effect_field = capture.get(1)?.as_str().to_owned();
            if !effect_fields.contains(&effect_field) {
                return None;
            }
            let duration_ticks = capture.get(2)?.as_str().parse::<u32>().ok()
                .filter(|value| (1..=72_000).contains(value))?;
            let amplifier = capture.get(3)
                .and_then(|value| value.as_str().parse::<u32>().ok())
                .unwrap_or(0);
            if amplifier > 255 {
                return None;
            }
            Some(LegacyUseEffect { effect_field, duration_ticks, amplifier })
        }).collect::<Option<Vec<_>>>()
    };
    let target_effects = effects_for(target_name)?;
    let player_effects = effects_for(player_name)?;

    let stack = regex::escape(stack_name);
    let consumption = crate::parsing::regex_cache::cached_regex(&format!(
        r"(?is)(?:\b{stack}\s*\.\s*(?:func_190918_g|shrink)\s*\(\s*\d+\s*\)\s*;?|\b{stack}\s*\.\s*stackSize\s*(?:--|-\s*=\s*\d+|=\s*{stack}\s*\.\s*stackSize\s*-\s*\d+)\s*;?|--\s*{stack}\s*\.\s*stackSize\s*;?)"
    )).ok()?;
    let consume_matches = consumption.find_iter(&body).count();
    let has_consumption = source_has_stack_consumption(&body);
    let consume_count = if has_consumption {
        if consume_matches != 1 { return None; }
        source_stack_consume_count(&body)?
    } else {
        0
    };
    if has_consumption && !(1..=1024).contains(&consume_count) {
        return None;
    }

    let damage_pattern = crate::parsing::regex_cache::cached_regex(&format!(
        r"(?is)\b{stack}\s*\.\s*(?:damageItem|func_77972_a)\s*\(\s*(\d+)\s*,\s*{}\s*\)\s*;?",
        regex::escape(player_name)
    )).ok()?;
    let damage_matches = damage_pattern.captures_iter(&body).collect::<Vec<_>>();
    if damage_matches.len() > 1 {
        return None;
    }
    let damage_amount = damage_matches.first()
        .and_then(|capture| capture.get(1))
        .and_then(|value| value.as_str().parse::<u32>().ok())
        .filter(|value| (1..=10_000).contains(value))
        .unwrap_or(0);

    let mut remainder = body.clone();
    for actor in [target_name, player_name] {
        let effect_pattern = crate::parsing::regex_cache::cached_regex(&format!(
            r"(?is)\b{}\s*\.\s*(?:addPotionEffect|func_70690_d)\s*\(\s*new\s+PotionEffect\s*\(\s*PotionInit\s*\.\s*[A-Z0-9_]+\s*,\s*\d+(?:\s*,\s*\d+)?\s*\)\s*\)\s*;?",
            regex::escape(actor)
        )).ok()?;
        remainder = effect_pattern.replace_all(&remainder, "").into_owned();
    }
    if has_consumption {
        remainder = consumption.replace_all(&remainder, "").into_owned();
    }
    if !damage_matches.is_empty() {
        remainder = damage_pattern.replace_all(&remainder, "").into_owned();
    }
    remainder = return_pattern.replace_all(&remainder, "").into_owned();
    let residue = crate::parsing::regex_cache::cached_regex(r"[\s{};]+").ok()?
        .replace_all(&remainder, "");
    if !residue.is_empty() {
        return None;
    }

    Some(LegacyEntityInteractionPlan {
        succeeds,
        target_effects,
        player_effects,
        consumes_item: has_consumption,
        consume_count,
        damage_amount,
    })
}


/// Recover a straight-line post-hit callback and reuse the shared action parser
/// after normalizing its legacy (stack, target, attacker) argument order.
pub(crate) fn source_item_hit_entity_interaction(
    source: &str,
    effect_fields: &BTreeSet<String>,
) -> Option<LegacyHitEntityPlan> {
    let source = crate::source::java::strip_java_comments(source);
    let signature = crate::parsing::regex_cache::cached_regex(
        r"(?is)\bboolean\s+(?:hitEntity|func_77644_a)\s*\(\s*(?:[A-Za-z_$][A-Za-z0-9_$.]*\s*\.\s*)*ItemStack\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*,\s*(?:[A-Za-z_$][A-Za-z0-9_$.]*\s*\.\s*)*EntityLivingBase\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*,\s*(?:[A-Za-z_$][A-Za-z0-9_$.]*\s*\.\s*)*EntityLivingBase\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*\)"
    ).ok()?;
    let matched = signature.find(&source)?;
    let captures = signature.captures(matched.as_str())?;
    let stack_name = captures.get(1)?.as_str();
    let target_name = captures.get(2)?.as_str();
    let attacker_name = captures.get(3)?.as_str();
    let normalized_signature = format!(
        "boolean itemInteractionForEntity(ItemStack {stack_name}, EntityPlayer {attacker_name}, EntityLivingBase {target_name}, EnumHand syntheticHand)"
    );
    let normalized_source = source.replacen(matched.as_str(), &normalized_signature, 1);
    let interaction = source_item_entity_interaction(&normalized_source, effect_fields)?;
    Some(LegacyHitEntityPlan {
        succeeds: interaction.succeeds,
        target_effects: interaction.target_effects,
        attacker_effects: interaction.player_effects,
        consumes_item: interaction.consumes_item,
        consume_count: interaction.consume_count,
        damage_amount: interaction.damage_amount,
    })
}

pub(crate) fn source_item_left_click_entity_interaction(
    source: &str,
    effect_fields: &BTreeSet<String>,
) -> Option<LegacyLeftClickEntityPlan> {
    let source = crate::source::java::strip_java_comments(source);
    let signature = crate::parsing::regex_cache::cached_regex(
        r"(?is)\bboolean\s+(?:onLeftClickEntity|func_184609_a)\s*\(\s*(?:[A-Za-z_$][A-Za-z0-9_$.]*\s*\.\s*)*ItemStack\s+[A-Za-z_$][A-Za-z0-9_$]*\s*,\s*(?:[A-Za-z_$][A-Za-z0-9_$.]*\s*\.\s*)*(?:EntityPlayer|Player)\s+[A-Za-z_$][A-Za-z0-9_$]*\s*,\s*(?:[A-Za-z_$][A-Za-z0-9_$.]*\s*\.\s*)*(?:Entity|EntityLivingBase|LivingEntity)\s+[A-Za-z_$][A-Za-z0-9_$]*\s*\)"
    ).ok()?;
    let matched = signature.find(&source)?;
    let mut normalized_signature = matched.as_str().to_owned();
    normalized_signature = normalized_signature
        .replacen("onLeftClickEntity", "itemInteractionForEntity", 1)
        .replacen("func_184609_a", "itemInteractionForEntity", 1);
    let close = normalized_signature.rfind(')')?;
    normalized_signature.insert_str(close, ", EnumHand syntheticHand");
    let entity_parameter = crate::parsing::regex_cache::cached_regex(
        r"(?is)\bEntity\s+([A-Za-z_$][A-Za-z0-9_$]*)"
    ).ok()?;
    normalized_signature = entity_parameter.replace(
        &normalized_signature, "EntityLivingBase $1"
    ).into_owned();
    let normalized_source = source.replacen(matched.as_str(), &normalized_signature, 1);
    let interaction =
        source_item_entity_interaction(&normalized_source, effect_fields)?;
    Some(LegacyLeftClickEntityPlan {
        cancels_attack: interaction.succeeds,
        target_effects: interaction.target_effects,
        player_effects: interaction.player_effects,
        consumes_item: interaction.consumes_item,
        consume_count: interaction.consume_count,
        damage_amount: interaction.damage_amount,
    })
}

fn source_item_block_placement(
    source: &str,
    blocks: &[crate::source::forge::common::blocks::source::BlockSource],
) -> Option<LegacyItemBlockPlacement> {
    if blocks.is_empty() { return None; }
    let source = crate::source::java::strip_java_comments(source);
    let calls = crate::parsing::regex_cache::cached_regex(r"(?is)\b(?:setBlockState|func_180501_a)\s*\(").ok()?;
    let first_body = expanded_method_body(&source, &["onItemUseFirst"])
        .filter(|body| calls.is_match(body));
    let normal_body = expanded_method_body(&source, &["onItemUse"])
        .filter(|body| calls.is_match(body));
    let (body, before_block_use) = match (first_body, normal_body) {
        (Some(_), Some(_)) => return None,
        (Some(body), None) => (body, true),
        (None, Some(body)) => (body, false),
        (None, None) => return None,
    };
    let state_ref = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(?:BlockInit|BlocksInit)\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)"
    ).ok()?;
    for matched in calls.find_iter(&body) {
        let open = matched.end().checked_sub(1)?;
        let Ok((arguments, _)) = crate::source::java::extract_balanced(&body, open, '(', ')') else { continue; };
        let arguments = crate::source::java::split_top_level(&arguments, ',');
        let Some(state) = arguments.get(1) else { continue; };
        let Some(field) = state_ref.captures(state)
            .and_then(|capture| capture.get(1))
            .map(|value| value.as_str()) else { continue; };
        let Some(block) = legacy_registered_block_for_field(field, blocks) else { continue; };
        let position = arguments.first().map(String::as_str).unwrap_or_default();
        let place_adjacent_to_clicked_face = position.contains(".offset(")
            || position.contains(".relative(")
            || position.contains("func_177972_a")
            || body.contains(".offset(")
            || body.contains(".relative(")
            || body.contains("func_177972_a");
        let require_air = crate::parsing::regex_cache::cached_regex(r"(?is)\b(?:isAirBlock|isEmptyBlock|isAir)\s*\(")
            .ok().is_some_and(|pattern| pattern.is_match(&body));
        let (requires_sneaking, requires_not_sneaking) =
            source_block_use_sneak_requirement(&body, &calls)?;
        let consumes_item = source_has_stack_consumption(&body);
        let consume_count = source_stack_consume_count(&body).unwrap_or(1);
        let damage_amount = crate::parsing::regex_cache::cached_regex(
            r"(?is)(?:damageItem|func_77972_a|attemptDamageItem)\s*\(\s*(\d+)"
        ).ok().and_then(|pattern| pattern.captures(&body))
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<u32>().ok())
            .filter(|value| (1..=10_000).contains(value)).unwrap_or(0);
        let enum_result_pattern = crate::parsing::regex_cache::cached_regex(
            r"(?is)\breturn\s+(?:[A-Za-z_$][A-Za-z0-9_$.]*\s*\.\s*)*EnumActionResult\s*\.\s*(SUCCESS|PASS|FAIL)\s*;"
        ).ok()?;
        let enum_results = enum_result_pattern.captures_iter(&body)
            .filter_map(|capture| capture.get(1).map(|value| value.as_str().to_owned()))
            .collect::<BTreeSet<_>>();
        // A single literal result is safe to preserve. Multiple distinct
        // enum results require branch-to-result mapping and stay unresolved.
        if enum_results.len() > 1 {
            continue;
        }
        let success_result = enum_results.iter().next()
            .cloned().unwrap_or_else(|| "SUCCESS".to_owned());
        let conditions = crate::parsing::regex_cache::cached_regex(r"(?is)\bif\s*\(").ok()?;
        let unsupported_condition = conditions.find_iter(&body).any(|condition| {
            let Some(open) = condition.end().checked_sub(1) else { return true; };
            let Ok((expression, _)) = crate::source::java::extract_balanced(&body, open, '(', ')') else {
                return true;
            };
            let lower = expression.to_ascii_lowercase();
            let supported_side = lower.contains("isremote") || lower.contains("isclientside")
                || lower.contains("field_72995_k");
            let supported_air = lower.contains("isairblock") || lower.contains("isemptyblock")
                || lower.contains("isair");
            let supported_sneak_guard = lower.contains("issneaking")
                || lower.contains("isshiftkeydown") || lower.contains("func_70093_af");
            !(supported_side || supported_air || supported_sneak_guard)
        });
        if unsupported_condition { continue; }
        return Some(LegacyItemBlockPlacement {
            block_registry_name: block.registry_name.clone(),
            before_block_use,
            success_result: success_result.clone(),
            place_adjacent_to_clicked_face,
            require_air,
            requires_sneaking,
            requires_not_sneaking,
            consumes_item,
            consume_count,
            damage_amount,
        });
    }
    None
}

fn source_inventory_tick_plan(source: &str) -> Option<LegacyInventoryTickPlan> {
    let source = crate::source::java::strip_java_comments(source);
    let body = expanded_method_body(&source, &["onUpdate", "inventoryTick"])?;
    source_tick_state_plan_from_body(&body)
}

fn source_tick_boolean_guard(
    body: &str,
    mutated_boolean_tag: Option<&str>,
    mutated_integer_tag: Option<&str>,
) -> Result<Option<(String, bool)>, ()> {
    let if_pattern = crate::parsing::regex_cache::cached_regex(r"(?is)\bif\s*\(").map_err(|_| ())?;
    let read_pattern = crate::parsing::regex_cache::cached_regex(
        r#"(?is)(?:func_74767_n|getBoolean)\s*\(\s*"([^"]+)"\s*\)"#
    ).map_err(|_| ())?;
    let call_pattern = crate::parsing::regex_cache::cached_regex(r"(?is)(?:func_74767_n|getBoolean)\s*\(")
        .map_err(|_| ())?;
    let negated_pattern = crate::parsing::regex_cache::cached_regex(
        r#"(?is)!\s*(?:[A-Za-z_$][A-Za-z0-9_$.]*\s*\([^()]*\)\s*\.\s*)*(?:[A-Za-z_$][A-Za-z0-9_$.]*\s*\.\s*)?(?:func_74767_n|getBoolean)\s*\(\s*"([^"]+)"\s*\)"#
    ).map_err(|_| ())?;

    let all_calls = call_pattern.find_iter(body).count();
    let reads = read_pattern.captures_iter(body).collect::<Vec<_>>();
    if all_calls != reads.len() {
        return Err(());
    }
    let relevant_reads = reads.iter().filter(|capture| {
        capture.get(1).is_some_and(|tag| mutated_boolean_tag != Some(tag.as_str()))
    }).collect::<Vec<_>>();
    if relevant_reads.is_empty() {
        return Ok(None);
    }

    let Some(integer_tag) = mutated_integer_tag else {
        // There is no integer state mutation for a read-only boolean gate to guard.
        return Ok(None);
    };
    let mutation_pattern = crate::parsing::regex_cache::cached_regex(&format!(
        r#"(?is)(?:func_74768_a|putInt|setInteger)\s*\(\s*"{}"\s*,"#,
        regex::escape(integer_tag)
    )).map_err(|_| ())?;

    let mut conditional_read_offsets = BTreeSet::<usize>::new();
    let mut guards = BTreeSet::<(String, bool)>::new();
    for found in if_pattern.find_iter(body) {
        let Some(open) = found.end().checked_sub(1) else { return Err(()); };
        let (condition, condition_end) =
            crate::source::java::extract_balanced(body, open, '(', ')')
                .map_err(|_| ())?;
        let condition_reads = read_pattern.captures_iter(&condition).collect::<Vec<_>>();
        if condition_reads.is_empty() {
            continue;
        }
        for capture in &condition_reads {
            if let Some(span) = capture.get(0) {
                conditional_read_offsets.insert(found.end() + span.start());
            }
        }

        let branch = body[condition_end..].trim_start();
        let (branch_body, tail, branch_returns) = if branch.starts_with('{') {
            let (contents, end) =
                crate::source::java::extract_balanced(branch, 0, '{', '}')
                    .map_err(|_| ())?;
            let body_start = contents.trim_start();
            let returns = body_start.starts_with("return ")
                || body_start.starts_with("return;")
                || body_start.starts_with("throw ");
            (contents, &branch[end..], returns)
        } else {
            let statement_end = branch.find(';').map(|index| index + 1).unwrap_or(branch.len());
            let statement = branch[..statement_end].to_owned();
            let returns = statement.trim_start().starts_with("return ")
                || statement.trim_start().starts_with("return;")
                || statement.trim_start().starts_with("throw ");
            (statement, &branch[statement_end..], returns)
        };

        // A boolean read in an unrelated sound/effect branch must not become
        // the gate for an integer counter update elsewhere in the callback.
        let updates_inside_branch = mutation_pattern.is_match(&branch_body);
        let updates_after_early_return = branch_returns && mutation_pattern.is_match(tail);
        if !updates_inside_branch && !updates_after_early_return {
            continue;
        }

        if condition_reads.len() != 1 || condition.contains("||") {
            return Err(());
        }
        let tag = condition_reads[0].get(1).ok_or(())?.as_str().to_owned();
        if mutated_boolean_tag == Some(tag.as_str()) || tag.is_empty() || tag.len() > 64 {
            return Err(());
        }
        let negated = negated_pattern.captures(&condition)
            .and_then(|capture| capture.get(1))
            .is_some_and(|capture| capture.as_str() == tag);
        let condition_is_true_when_tag = !negated;
        let required_value = if updates_after_early_return {
            !condition_is_true_when_tag
        } else {
            condition_is_true_when_tag
        };
        guards.insert((tag, required_value));
    }

    // A read outside a conditional cannot be safely classified as irrelevant:
    // it may be assigned to a local and used indirectly to gate the mutation.
    for capture in relevant_reads {
        let Some(span) = capture.get(0) else { return Err(()); };
        if !conditional_read_offsets.contains(&span.start()) {
            return Err(());
        }
    }
    if guards.len() == 1 {
        Ok(guards.into_iter().next())
    } else if guards.is_empty() {
        Ok(None)
    } else {
        Err(())
    }
}

fn source_tick_state_plan_from_body(body: &str) -> Option<LegacyInventoryTickPlan> {
    let (boolean_tag, boolean_default, _) = crate::conversion::projectiles::recover_boolean_mode_toggle(body);
    let (integer_tag, integer_step, integer_wrap) = crate::conversion::projectiles::recover_integer_mode_step(body);
    if boolean_tag.is_none() && integer_tag.is_none() { return None; }
    let required_boolean_guard = source_tick_boolean_guard(body, boolean_tag.as_deref(), integer_tag.as_deref()).ok()?;

    let mut interval_ticks = 1u32;
    let mut requires_player = false;
    let if_pattern = crate::parsing::regex_cache::cached_regex(r"(?is)\bif\s*\(").ok()?;
    let tick_pattern = crate::parsing::regex_cache::cached_regex(
        r"(?is)(?:field_70173_aa|ticksExisted|tickCount)\s*%\s*(\d+)\s*==\s*0"
    ).ok()?;
    for found in if_pattern.find_iter(body) {
        let open = found.end().checked_sub(1)?;
        let (condition, condition_end) = crate::source::java::extract_balanced(body, open, '(', ')').ok()?;
        let lower = condition.to_ascii_lowercase();
        if lower.contains("||") { return None; }
        let mut recognized = false;
        if let Some(capture) = tick_pattern.captures(&condition) {
            let value = capture.get(1)?.as_str().parse::<u32>().ok()?;
            if !(1..=72_000).contains(&value) { return None; }
            if interval_ticks > 1 && interval_ticks != value { return None; }
            interval_ticks = value;
            recognized = true;
        }
        let checks_side = lower.contains("isremote") || lower.contains("isclientside")
            || lower.contains("field_72995_k");
        if checks_side {
            let excludes_client = crate::parsing::regex_cache::cached_regex(
                r"(?is)!\s*(?:[A-Za-z_$][A-Za-z0-9_$.]*\s*\.\s*)?(?:isRemote|isClientSide|field_72995_K)"
            ).ok()?.is_match(&condition);
            let returns_for_client = body[condition_end..].trim_start().starts_with("return");
            if !excludes_client && !returns_for_client { return None; }
            recognized = true;
        }
        if lower.contains("instanceof entityplayer") || lower.contains("instanceof player") {
            requires_player = true;
            recognized = true;
        }
        if crate::parsing::regex_cache::cached_regex(r#"(?is)(?:func_74767_n|getBoolean)\s*\(\s*"[^"]+"\s*\)"#)
            .ok().is_some_and(|pattern| pattern.is_match(&condition)) {
            recognized = true;
        }
        if !recognized { return None; }
    }
    Some(LegacyInventoryTickPlan {
        boolean_tag,
        boolean_default,
        integer_tag,
        integer_step,
        integer_wrap,
        required_boolean_tag: required_boolean_guard.as_ref().map(|(tag, _)| tag.clone()),
        required_boolean_value: required_boolean_guard.map(|(_, value)| value),
        interval_ticks,
        requires_player,
    })
}


fn source_sneaking_requirements(body: &str) -> (bool, bool) {
    let if_pattern = crate::parsing::regex_cache::cached_regex(r"(?is)\bif\s*\(").expect("constant if regex");
    let sneaking_pattern = crate::parsing::regex_cache::cached_regex(
        r"(?is)(?:isSneaking|isShiftKeyDown|func_70093_af)\s*\(\s*\)"
    ).expect("constant sneaking regex");
    let negated_pattern = crate::parsing::regex_cache::cached_regex(
        r"(?is)!\s*(?:[A-Za-z_$][A-Za-z0-9_$.]*\s*\.\s*)?(?:isSneaking|isShiftKeyDown|func_70093_af)\s*\(\s*\)"
    ).expect("constant negated sneaking regex");

    for found in if_pattern.find_iter(body) {
        let Some(open) = found.end().checked_sub(1) else { continue; };
        let Ok((condition, condition_end)) = crate::source::java::extract_balanced(body, open, '(', ')') else {
            continue;
        };
        if !sneaking_pattern.is_match(&condition) {
            continue;
        }

        let negated = negated_pattern.is_match(&condition);
        let branch = body[condition_end..].trim_start();
        let branch_returns = if branch.starts_with('{') {
            crate::source::java::extract_balanced(branch, 0, '{', '}')
                .ok()
                .is_some_and(|(contents, _)| {
                    let contents = contents.trim_start();
                    contents.starts_with("return ") || contents.starts_with("return;")
                        || contents.starts_with("throw ")
                })
        } else {
            branch.starts_with("return ") || branch.starts_with("return;")
                || branch.starts_with("throw ")
        };

        let branch_executes_action = !branch_returns;
        let condition_means_sneaking = !negated;
        return if condition_means_sneaking == branch_executes_action {
            (true, false)
        } else {
            (false, true)
        };
    }
    (false, false)
}


fn source_held_effect_list_plan(
    source: &str,
    held_body: &str,
) -> Option<LegacyHeldEffectListPlan> {
    // Require an actual NBT-list loader on the same item plus a heldTick
    // consumer. This is intentionally generic and does not depend on item IDs.
    let getter = method_body(source, &["getPotionEffects"])?;
    let list_tag = crate::parsing::regex_cache::cached_regex(
        r#"(?is)(?:func_150295_c|getTagList)\s*\(\s*"([^"]+)"\s*,\s*(?:10|Tag\.TAG_COMPOUND)"#
    ).ok()?.captures(&getter)?.get(1)?.as_str().to_owned();
    let list_read = crate::parsing::regex_cache::cached_regex(
        &format!(r#"(?is)(?:func_150295_c|getTagList)\s*\(\s*"{0}"\s*,"#, regex::escape(&list_tag))
    ).ok()?;
    if !list_read.is_match(&getter)
        || !crate::parsing::regex_cache::cached_regex(r"(?is)getPotionEffects\s*\(\s*(?:stack|itemStack)\s*\)")
            .ok()?.is_match(held_body)
    {
        return None;
    }

    let effect_loop = crate::parsing::regex_cache::cached_regex(
        r"(?is)for\s*\(\s*PotionEffect\s+[A-Za-z_$][A-Za-z0-9_$]*\s*:"
    ).ok()?.is_match(held_body);
    let applies_loaded_effect = crate::parsing::regex_cache::cached_regex(
        r"(?is)(?:func_70690_d|addPotionEffect|addEffect)\s*\(\s*new\s+PotionEffect\s*\(\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*(?:func_188419_a|getPotion)\s*\(\s*\)\s*,\s*400\s*,"
    ).ok()?.is_match(held_body);
    if !effect_loop || !applies_loaded_effect {
        return None;
    }

    let interval = crate::parsing::regex_cache::cached_regex(
        r"(?is)(?:field_70173_aa|ticksExisted|tickCount)\s*%\s*(\d+)\s*==\s*0"
    ).ok()?.captures(held_body)?.get(1)?.as_str().parse::<u32>().ok()
        .filter(|value| (1..=72_000).contains(value))?;
    let radius_call = crate::parsing::regex_cache::cached_regex(
        r"(?is)(?:func_72314_b|grow|inflate)\s*\("
    ).ok()?;
    let mut radius = None;
    for found in radius_call.find_iter(held_body) {
        let open = found.end().checked_sub(1)?;
        let (args, _) = crate::source::java::extract_balanced(held_body, open, '(', ')').ok()?;
        let args = crate::source::java::split_top_level(&args, ',');
        if args.len() != 3 { continue; }
        let number = crate::parsing::regex_cache::cached_regex(r"(?is)(-?\d+(?:\.\d+)?)").ok()?;
        let values = args.iter().map(|arg| {
            number.captures(arg)
                .and_then(|capture| capture.get(1))
                .and_then(|value| value.as_str().parse::<f32>().ok())
        }).collect::<Option<Vec<_>>>()?;
        if values.iter().all(|value| value.is_finite() && *value > 0.0)
            && (values[0] - values[1]).abs() < 0.001
            && (values[1] - values[2]).abs() < 0.001
        {
            radius = Some(values[0]);
            break;
        }
    }
    let radius = radius.filter(|value| *value <= 4096.0)?;
    let offhand_only = crate::parsing::regex_cache::cached_regex(
        r"(?is)(?:EnumHand|InteractionHand)\s*\.\s*OFF_HAND"
    ).ok()?.is_match(held_body);
    if !offhand_only {
        return None;
    }

    Some(LegacyHeldEffectListPlan {
        tag: list_tag,
        interval_ticks: interval,
        duration_ticks: 400,
        radius,
        offhand_only,
    })
}

fn source_held_tick_requires_active_use(body: &str) -> bool {
    let active_stack = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(?:[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*)?(?:func_184607_cu|getItemInUse|getUseItem)\s*\(\s*\)\s*==\s*(?:stack|heldStack|itemStack)\b"
    ).is_ok_and(|pattern| pattern.is_match(body));
    let reverse_stack = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(?:stack|heldStack|itemStack)\s*==\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*(?:func_184607_cu|getItemInUse|getUseItem)\s*\(\s*\)"
    ).is_ok_and(|pattern| pattern.is_match(body));
    active_stack || reverse_stack
}

fn source_enclosing_modulo_interval(source: &str, marker: &str) -> Option<u32> {
    let marker_at = source.find(marker)?;
    let if_pattern = crate::parsing::regex_cache::cached_regex(r"(?is)\bif\s*\(").ok()?;
    let modulo_pattern = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b[A-Za-z_$][A-Za-z0-9_$]*\s*%\s*(\d+)\s*==\s*0"
    ).ok()?;
    let mut selected = None::<(usize, u32)>;
    for found in if_pattern.find_iter(source) {
        let open = source[found.start()..found.end()].rfind('(')? + found.start();
        let (condition, condition_end) =
            crate::source::java::extract_balanced(source, open, '(', ')').ok()?;
        let after_condition = condition_end
            + source[condition_end..].len()
            - source[condition_end..].trim_start().len();
        if !source.get(after_condition..)?.starts_with('{') { continue; }
        let (_body, body_end) =
            crate::source::java::extract_balanced(source, after_condition, '{', '}').ok()?;
        let body_start = after_condition + 1;
        if marker_at < body_start || marker_at >= body_end.saturating_sub(1) { continue; }
        let Some(interval) = modulo_pattern.captures(&condition)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<u32>().ok())
            .filter(|value| *value > 0 && *value <= 72_000) else { continue; };
        let body_size = body_end - after_condition;
        if selected.map_or(true, |(previous_size, _)| body_size < previous_size) {
            selected = Some((body_size, interval));
        }
    }
    selected.map(|(_, interval)| interval)
}

fn source_held_movement_plan(held_body: &str) -> Option<LegacyHeldMovementPlan> {
    if !crate::parsing::regex_cache::cached_regex(r"(?is)\b(?:func_70024_g|addVelocity)\s*\(").ok()?.is_match(held_body) || !held_body.contains("Math.signum")
        || !held_body.contains("getDeltaMovement") && !held_body.contains("field_70159_w")
    {
        return None;
    }
    let bounds = crate::parsing::regex_cache::cached_regex(
        r"(?is)(?:func_174813_aQ|getEntityBoundingBox|getBoundingBox)\s*\([^)]*\)\s*\.\s*(?:func_72314_b|inflate)\s*\(\s*(?:\(double\)\s*)?([0-9]+(?:\.[0-9]+)?)[fFdD]?\s*,\s*(?:\(double\)\s*)?([0-9]+(?:\.[0-9]+)?)[fFdD]?\s*,\s*(?:\(double\)\s*)?([0-9]+(?:\.[0-9]+)?)[fFdD]?\s*\)"
    ).ok()?;
    let bounds = bounds.captures(held_body)?;
    let radius_x = bounds.get(1)?.as_str().parse::<f32>().ok()?;
    let radius_y = bounds.get(2)?.as_str().parse::<f32>().ok()?;
    let radius_z = bounds.get(3)?.as_str().parse::<f32>().ok()?;
    let cadence_pattern = crate::parsing::regex_cache::cached_regex(
        r"(?is)(?:field_70173_aa|ticksExisted|tickCount)\s*%\s*(\d+)\s*==\s*0"
    ).ok()?;
    let cadence_matches = cadence_pattern.captures_iter(held_body).collect::<Vec<_>>();
    let cadence = cadence_matches.iter().enumerate().find_map(|(index, capture)| {
        let end = capture.get(0)?.end();
        let tail = &held_body[end..];
        let next_check = cadence_matches.get(index + 1)
            .and_then(|next| next.get(0).map(|value| value.start()))
            .unwrap_or(tail.len());
        let segment = &tail[..next_check.min(tail.len())];
        (segment.contains("func_70024_g") || segment.contains("addVelocity"))
            .then(|| capture.get(1)?.as_str().parse::<u32>().ok())
            .flatten()
    })?;
    if cadence == 0 || radius_x <= 0.0 || radius_y <= 0.0 || radius_z <= 0.0 {
        return None;
    }
    let push_call = crate::parsing::regex_cache::cached_regex(r"(?is)(?:func_70024_g|addVelocity)\s*\(").ok()?.find(held_body)?;
    let open = push_call.end().checked_sub(1)?;
    let (arguments, _) = crate::source::java::extract_balanced(held_body, open, '(', ')').ok()?;
    let arguments = crate::source::java::split_top_level(&arguments, ',');
    if arguments.len() != 3 { return None; }
    let horizontal_pattern = crate::parsing::regex_cache::cached_regex(r"(?is)Math\s*\.\s*signum\s*\([^)]*\)\s*\*\s*\(double\)\s*(-?[0-9]+(?:\.[0-9]+)?)").ok()?;
    let horizontal_values = horizontal_pattern.captures_iter(&arguments[0])
        .filter_map(|capture| capture.get(1)?.as_str().parse::<f32>().ok())
        .collect::<Vec<_>>();
    if horizontal_values.is_empty() || (horizontal_values[0].abs() - 1.5).abs() > f32::EPSILON {
        return None;
    }
    let push_horizontal = horizontal_values[0].abs();
    let push_vertical_pattern = crate::parsing::regex_cache::cached_regex(r"(?is)^\s*(?:\(double\)\s*)?(-?[0-9]+(?:\.[0-9]+)?)[fFdD]?\s*$").ok()?;
    let push_vertical = push_vertical_pattern.captures(&arguments[1])?.get(1)?.as_str().parse::<f32>().ok()?;
    if (push_vertical - 0.2).abs() > 0.001 || !horizontal_pattern.is_match(&arguments[2]) {
        return None;
    }
    let base_max_speed = crate::parsing::regex_cache::cached_regex(r"(?is)float\s+[A-Za-z_$][A-Za-z0-9_$]*\s*=\s*([0-9]+(?:\.[0-9]+)?)[fFdD]?").ok()?
        .captures(held_body)?.get(1)?.as_str().parse::<f32>().ok()?;
    let sprint_max_speed = crate::parsing::regex_cache::cached_regex(r"(?is)(?:func_70051_ag|isSprinting)\s*\([^)]*\)\s*\)\s*\{[^}]*?=\s*([0-9]+(?:\.[0-9]+)?)[fFdD]?").ok()?
        .captures(held_body)?.get(1)?.as_str().parse::<f32>().ok()?;
    let sneak_max_speed = crate::parsing::regex_cache::cached_regex(r"(?is)(?:func_70093_af|isSneaking|isShiftKeyDown)\s*\([^)]*\)\s*\)\s*\{[^}]*?=\s*([0-9]+(?:\.[0-9]+)?)[fFdD]?").ok()?
        .captures(held_body)?.get(1)?.as_str().parse::<f32>().ok()?;
    let acceleration = crate::parsing::regex_cache::cached_regex(r"(?is)field_70159_w\s*\*=\s*\(double\)\s*([0-9]+(?:\.[0-9]+)?)[fFdD]?").ok()?
        .captures(held_body)?.get(1)?.as_str().parse::<f32>().ok()?;
    let vertical_acceleration = crate::parsing::regex_cache::cached_regex(r"(?is)field_70181_x\s*\*=\s*\(double\)\s*([0-9]+(?:\.[0-9]+)?)[fFdD]?").ok()?
        .captures(held_body)?.get(1)?.as_str().parse::<f32>().ok()?;
    Some(LegacyHeldMovementPlan {
        interval_ticks: cadence,
        radius_x, radius_y, radius_z,
        push_horizontal, push_vertical,
        base_max_speed, sprint_max_speed, sneak_max_speed,
        horizontal_acceleration: acceleration,
        vertical_acceleration,
    })
}

fn source_camel_to_snake(value: &str) -> String {
    let mut output = String::new();
    for (index, ch) in value.chars().enumerate() {
        if ch.is_ascii_uppercase() {
            if index > 0 { output.push('_'); }
            output.push(ch.to_ascii_lowercase());
        } else if ch.is_ascii_alphanumeric() {
            output.push(ch.to_ascii_lowercase());
        } else if !output.ends_with('_') {
            output.push('_');
        }
    }
    output.trim_matches('_').to_owned()
}

/// Recover source-backed ray placement and mode-key detonation for items which
/// track several placed blocks in stack NBT and spawn a delayed effect entity.
fn source_marked_block_action_plan(
    registry_name: &str,
    source: &str,
    blocks: &[crate::source::forge::common::blocks::source::BlockSource],
) -> Option<LegacyMarkedBlockActionPlan> {
    let source = crate::source::java::strip_java_comments(source);
    if !source.contains("ICustomRaytrace") || !source.contains("IModeSelect") {
        return None;
    }
    let use_body = declared_method_body(&source, "func_77659_a")
        .or_else(|| declared_method_body(&source, "onItemRightClick"))
        .or_else(|| declared_method_body(&source, "use"))?;
    let mode_body = declared_method_body(&source, "modeUpdate")?;
    if !mode_body.contains("EntityNuclearExplosion")
        || !mode_body.contains("areNoBombs")
        || !mode_body.contains("clearBombs")
        || !(mode_body.contains("func_175698_g")
            || mode_body.contains("setBlockToAir")
            || mode_body.contains("removeBlock")
            || mode_body.contains("setBlock"))
    {
        return None;
    }

    let trace_call = crate::parsing::regex_cache::cached_regex(r"(?is)\bsimpleBlockTrace\s*\(").ok()?.find(&use_body)?;
    let open = trace_call.end().checked_sub(1)?;
    let (arguments, _) = crate::source::java::extract_balanced(&use_body, open, '(', ')').ok()?;
    let arguments = crate::source::java::split_top_level(&arguments, ',');
    let trace_distance = arguments.last()?.trim().parse::<u32>().ok()
        .filter(|value| (1..=256).contains(value))?;

    let marker_count = crate::parsing::regex_cache::cached_regex(r"(?is)\bMAX_BOMB\s*=\s*(\d+)")
        .ok()?.captures(&source)
        .and_then(|capture| capture.get(1))
        .and_then(|value| value.as_str().parse::<u32>().ok())
        .or_else(|| crate::parsing::regex_cache::cached_regex(r"(?is)\bfor\s*\(\s*(?:int|var)\s+[A-Za-z_$][A-Za-z0-9_$]*\s*=\s*0\s*;\s*[A-Za-z_$][A-Za-z0-9_$]*\s*<\s*(\d+)")
            .ok()?.captures(&mode_body).and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<u32>().ok()))
        .filter(|value| (1..=8).contains(value))?;

    for prefix in ["BombX", "BombY", "BombZ"] {
        if !source.contains(&format!("\"{prefix}\"")) { return None; }
    }
    if !crate::parsing::regex_cache::cached_regex(r#"(?is)(?:func_74768_a|putInt|setInteger)\s*\(\s*"Bomb[XYZ]"\s*\+\s*[A-Za-z_$][A-Za-z0-9_$]*\s*,\s*-10\s*\)"#)
        .ok()?.is_match(&source)
    {
        return None;
    }

    let block_field = crate::parsing::regex_cache::cached_regex(r"(?is)\bBlockInit\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)")
        .ok()?.captures(&source)
        .and_then(|capture| capture.get(1))
        .map(|value| value.as_str().to_owned())?;
    let block_path = source_camel_to_snake(&block_field);
    let block_registry_name = blocks.iter()
        .find(|block| block.registry_name.rsplit(':').next().unwrap_or(&block.registry_name) == block_path)
        .map(|block| block.registry_name.clone())
        .unwrap_or_else(|| {
            let namespace = registry_name.split_once(':').map(|(namespace, _)| namespace)
                .unwrap_or("lostinfinity");
            format!("{namespace}:{block_path}")
        });

    let int_write = |body: &str, tag: &str| -> Option<u32> {
        let pattern = crate::parsing::regex_cache::cached_regex(&format!(
            r#"(?is)(?:func_74768_a|putInt|setInteger)\s*\(\s*"{tag}"\s*,\s*(\d+)\s*\)"#
        )).ok()?;
        pattern.captures(body).and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<u32>().ok())
    };
    let placement_cooldown_millis = int_write(&use_body, "ComplexCooldown")
        .filter(|value| *value <= 60_000)?;
    let detonation_cooldown_millis = int_write(&mode_body, "ComplexCooldown")
        .filter(|value| (1..=120_000).contains(value))?;

    let namespace = registry_name.split_once(':').map(|(namespace, _)| namespace)
        .unwrap_or("lostinfinity");
    let sound_id = |name: &str| format!("{namespace}:{name}");
    if !use_body.contains("getResultPos") || !use_body.contains("BombX")
        || !use_body.contains("BombY") || !use_body.contains("BombZ")
    {
        return None;
    }

    Some(LegacyMarkedBlockActionPlan {
        registry_name: registry_name.rsplit(':').next().unwrap_or(registry_name).to_owned(),
        block_registry_name,
        marker_count,
        marker_x_prefix: "BombX".to_owned(),
        marker_y_prefix: "BombY".to_owned(),
        marker_z_prefix: "BombZ".to_owned(),
        marker_sentinel: -10,
        trace_distance,
        placement_cooldown_millis,
        detonation_cooldown_millis,
        pull_ticks: 160,
        lifetime_ticks: 200,
        pull_box_radius: 32.0,
        pull_strength: 0.2,
        pull_sound_interval_ticks: 20,
        pull_sound_before_tick: 140,
        blast_box_radius: 60.0,
        blast_inner_radius: 15.0,
        inner_true_damage_multiplier: 2.0,
        outer_max_health_multiplier: 4.0,
        removed_lives: 8,
        placement_sound_registry_name: "minecraft:block.stone.place".to_owned(),
        detonation_sound_registry_name: sound_id("generic_weapon_3"),
        pull_sound_registry_name: sound_id("generic_weapon_12"),
        blast_sound_registry_name: sound_id("deep_explosion"),
    })
}

fn source_held_plan_with_blocks(
    registry_name: &str,
    class_name: &str,
    source: &str,
    effect_fields: &BTreeSet<String>,
    blocks: &[crate::source::forge::common::blocks::source::BlockSource],
) -> Option<LegacyHeldItemPlan> {
    let source = crate::source::java::strip_java_comments(source);
    let use_on_block = source_item_block_placement(&source, blocks);
    let entity_interaction = source_item_entity_interaction(&source, effect_fields);
    let hit_entity = source_item_hit_entity_interaction(&source, effect_fields);
    let left_click_entity = source_item_left_click_entity_interaction(&source, effect_fields);
    let inventory_tick = source_inventory_tick_plan(&source);
    let has_held_tick = source.contains("IHeldTick") || source.contains("heldTick");
    let held_body = expanded_method_body(&source, &["heldTick"]).unwrap_or_default();
    let held_state_tick = source_tick_state_plan_from_body(&held_body);
    let held_effect_list = source_held_effect_list_plan(&source, &held_body);
    let held_movement = source_held_movement_plan(&held_body);
    let held_requires_active_use = source_held_tick_requires_active_use(&held_body);
    let active_use_body = if held_requires_active_use {
        expanded_method_body(&source, &["chargeTick"]).unwrap_or_default()
    } else {
        String::new()
    };
    let held_sound_body = if active_use_body.contains("SoundInit") {
        active_use_body.as_str()
    } else {
        held_body.as_str()
    };
    let held_sound = sound_call(held_sound_body);
    let interval_match = crate::parsing::regex_cache::cached_regex(
        r"(?is)(?:field_70173_aa|ticksExisted|tickCount)\s*%\s*(\d+)"
    ).ok()?.captures(&held_body).and_then(|capture| {
        capture.get(1)?.as_str().parse::<u32>().ok()
    });
    let active_sound_interval = if held_requires_active_use {
        source_enclosing_modulo_interval(&active_use_body, "SoundInit")
    } else {
        None
    };
    let interval = active_sound_interval.or(interval_match).unwrap_or(60);

    let use_animation = source_item_use_animation(&source);
    let use_duration_ticks = source_item_use_duration(&source);
    let can_continue_using = source_item_continue_use_behavior(&source);
    let release_using = source_item_release_behavior(&source, effect_fields);
    let use_tick = source_item_use_tick_behavior(&source, effect_fields);
    let use_body = expanded_method_body(&source, &["func_77659_a", "onItemRightClick", "use"])
        .unwrap_or_default();
    let mode_use_body = ["func_77659_a", "onItemRightClick", "use"].iter()
        .find_map(|name| declared_method_body(&source, name))
        .unwrap_or_else(|| use_body.clone());
    let use_starts_active_use = use_duration_ticks.is_some() && crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(?:func_184598_c|setActiveHand|startUsingItem)\s*\("
    ).ok()?.is_match(&use_body);
    let finish_body = method_body(
        &source, &["onItemUseFinish", "func_77654_b", "finishUsingItem"]
    ).unwrap_or_default();
    let finish_callback_plan =
        source_item_finish_effects(&source, &finish_body, effect_fields);
    let finish_effects = finish_callback_plan.as_ref()
        .map(|(effects, _)| effects.clone()).unwrap_or_default();
    let finish_stack_consume_count = finish_callback_plan
        .and_then(|(_, consume_count)| consume_count);
    let finish_first_effect = finish_effects.first();
    let finish_effect_field = finish_first_effect.map(|effect| effect.effect_field.clone());
    let finish_effect_duration_ticks = finish_first_effect
        .map(|effect| effect.duration_ticks).unwrap_or(0);
    let finish_effect_amplifier = finish_first_effect
        .map(|effect| effect.amplifier).unwrap_or(0);
    let finish_consumes_item = finish_stack_consume_count.is_some();
    let finish_consume_count = finish_stack_consume_count.unwrap_or(1);
    let finish_returns_empty = source_finish_returns_empty(&finish_body);
    let finish_behavior = !finish_effects.is_empty()
        || finish_consumes_item || finish_returns_empty;
    let mode_update = source_item_mode_update_plan(registry_name, &source);
    let marked_block_action = source_marked_block_action_plan(registry_name, &source, blocks);
    let stack_uses_complex_cooldown = source_uses_complex_stack_cooldown(&source, &use_body);
    let use_sound = sound_call(&use_body);
    let use_requires_bar_hidden = crate::parsing::regex_cache::cached_regex(
        r"(?is)!\s*(?:this\s*\.\s*)?showDurabilityBar\s*\("
    ).ok()?.is_match(&use_body);
    let stack_cooldown_mode =
        source_stack_offhand_cooldown_mode(&source, &mode_use_body, use_requires_bar_hidden)
            .or_else(|| source_stack_cooldown_mode(&source, &mode_use_body, use_requires_bar_hidden));
    let stack_cooldown_millis = if stack_cooldown_mode.is_some() {
        None
    } else {
        source_stack_cooldown_millis(&source, &use_body, use_requires_bar_hidden)
    };
    let (use_requires_sneaking, use_requires_not_sneaking) =
        source_sneaking_requirements(&use_body);
    let use_requires_main_hand = source_requires_main_hand(&use_body);
    // Right-click potion effects are self effects only when the receiver is
    // the player parameter. Ray-traced target applications are recovered by
    // the combat target-effect planner and must never be copied onto the user.
    let player_parameter = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(?:func_77659_a|onItemRightClick|use)\s*\(\s*[^,]+,\s*(?:EntityPlayer(?:MP)?|Player|PlayerEntity)\s+([A-Za-z_$][A-Za-z0-9_$]*)"
    ).ok()?.captures(&source).and_then(|capture| capture.get(1))
        .map(|capture| capture.as_str().to_owned());
    let effect_field = player_parameter.as_deref().and_then(|player| {
        let player = regex::escape(player);
        let pattern = crate::parsing::regex_cache::cached_regex(&format!(
            r"(?is)\b{}\s*\.\s*(?:func_70690_d|addPotionEffect|addEffect)\s*\(\s*new\s+(?:PotionEffect|MobEffectInstance)\s*\(\s*(?:PotionInit\s*\.\s*)?([A-Z0-9_]+)",
            player
        )).ok()?;
        pattern.captures(&use_body).and_then(|capture| {
            let field = capture.get(1)?.as_str().to_owned();
            effect_fields.contains(&field).then_some(field)
        })
    });
    let (effect_duration_ticks, effect_amplifier) = if effect_field.is_some() {
        let player = regex::escape(player_parameter.as_deref()?);
        let values = crate::parsing::regex_cache::cached_regex(&format!(
            r"(?is)\b{}\s*\.\s*(?:func_70690_d|addPotionEffect|addEffect)\s*\(\s*new\s+(?:PotionEffect|MobEffectInstance)\s*\(\s*(?:PotionInit\s*\.\s*)?[A-Z0-9_]+\s*,\s*(\d+)(?:\s*,\s*(\d+))?",
            player
        )).ok()?.captures(&use_body);
        values.map(|capture| (
            capture.get(1).and_then(|v| v.as_str().parse().ok()).unwrap_or(0),
            capture.get(2).and_then(|v| v.as_str().parse().ok()).unwrap_or(0),
        )).unwrap_or((0, 0))
    } else { (0, 0) };
    // Some held items refresh vanilla effects rather than mod-registered effects.
    // Pair the heldTick's effect and NBT predicate with the right-click toggle.
    let held_effect_field = crate::parsing::regex_cache::cached_regex(r"(?is)\bMobEffects\s*\.\s*([A-Za-z0-9_$]+)")
        .ok()?.captures(&held_body).and_then(|capture| capture.get(1))
        .map(|capture| capture.as_str().to_owned());
    let held_effect_registry_id = held_effect_field.as_deref()
        .and_then(legacy_vanilla_effect_id).map(str::to_owned);
    let held_effect_values = crate::parsing::regex_cache::cached_regex(
        r"(?is)new\s+PotionEffect\s*\(\s*MobEffects\s*\.\s*[A-Za-z0-9_$]+\s*,\s*(\d+)(?:\s*,\s*(\d+))?"
    ).ok()?.captures(&held_body);
    let held_effect_duration_ticks = held_effect_values.as_ref()
        .and_then(|capture| capture.get(1)).and_then(|value| value.as_str().parse().ok()).unwrap_or(0);
    let held_effect_amplifier = held_effect_values.as_ref()
        .and_then(|capture| capture.get(2)).and_then(|value| value.as_str().parse().ok()).unwrap_or(0);
    let held_effect_tag = crate::parsing::regex_cache::cached_regex(
        r#"(?is)(?:func_74767_n|getBoolean)\s*\(\s*"([^"]+)"\s*\)"#
    ).ok()?.captures(&held_body).and_then(|capture| capture.get(1))
        .map(|capture| capture.as_str().to_owned());
    let use_toggle_boolean_tag = crate::parsing::regex_cache::cached_regex(
        r#"(?is)(?:func_74757_a|putBoolean|setBoolean)\s*\(\s*"([^"]+)"\s*,"#
    ).ok().and_then(|setter| setter.captures_iter(&use_body).find_map(|capture| {
        let tag = capture.get(1)?.as_str();
        let toggle = crate::parsing::regex_cache::cached_regex(&format!(
            r#"(?is)(?:func_74757_a|putBoolean|setBoolean)\s*\(\s*"{0}"\s*,\s*!\s*[^;]*?(?:func_74767_n|getBoolean)\s*\(\s*"{0}"\s*\)"#,
            regex::escape(tag)
        )).ok()?;
        toggle.is_match(&use_body).then_some(tag.to_owned())
    })).or_else(|| held_effect_tag.as_deref().and_then(|tag| {
        let toggle = crate::parsing::regex_cache::cached_regex(&format!(
            r#"(?is)(?:func_74757_a|putBoolean|setBoolean)\s*\(\s*"{0}"\s*,\s*!\s*[^;]*?(?:func_74767_n|getBoolean)\s*\(\s*"{0}"\s*\)"#,
            regex::escape(tag)
        )).ok()?;
        toggle.is_match(&use_body).then_some(tag.to_owned())
    }));
    let use_consumes_item = source_has_stack_consumption(&use_body);
    let use_consume_count = source_stack_consume_count(&use_body).unwrap_or(1);
    let use_damage_amount = crate::parsing::regex_cache::cached_regex(
        r"(?is)(?:damageItem|func_77972_a|attemptDamageItem)\s*\(\s*(\d+)"
    ).ok().and_then(|pattern| pattern.captures(&use_body))
        .and_then(|capture| capture.get(1))
        .and_then(|value| value.as_str().parse::<u32>().ok())
        .filter(|value| (1..=10_000).contains(value)).unwrap_or(0);
    let integer_mode_setter = crate::parsing::regex_cache::cached_regex(
        r#"(?is)(?:func_74768_a|putInt|setInteger)\s*\(\s*"([^"]+)"\s*,"#
    ).ok();
    let mut use_integer_mode_tag = None;
    let mut use_integer_mode_step = 0;
    let mut use_integer_mode_wrap = None;
    if let Some(setter) = integer_mode_setter {
        for capture in setter.captures_iter(&use_body) {
            let Some(tag) = capture.get(1).map(|value| value.as_str()) else { continue; };
            let escaped = regex::escape(tag);
            let Some(increment) = crate::parsing::regex_cache::cached_regex(&format!(
                r#"(?is)(?:func_74768_a|putInt|setInteger)\s*\(\s*"{escaped}"\s*,\s*[^;]*?(?:func_74762_e|getInteger|getInt)\s*\(\s*"{escaped}"\s*\)\s*([+-])\s*(\d+)"#
            )).ok() else { continue; };
            let Some(change) = increment.captures(&use_body) else { continue; };
            let Some(amount) = change.get(2).and_then(|value| value.as_str().parse::<i32>().ok())
                .filter(|value| (1..=64).contains(value)) else { continue; };
            use_integer_mode_step = if change.get(1).is_some_and(|value| value.as_str() == "-") { -amount } else { amount };
            use_integer_mode_wrap = crate::parsing::regex_cache::cached_regex(&format!(
                r#"(?is)(?:func_74762_e|getInteger|getInt)\s*\(\s*"{escaped}"\s*\)\s*(>=|>)\s*(\d+)"#
            )).ok().and_then(|pattern| pattern.captures(&use_body))
                .and_then(|found| Some((
                    found.get(2)?.as_str().parse::<i32>().ok()?,
                    found.get(1)?.as_str() == ">="
                )))
                .filter(|(value, _)| (1..=256).contains(value));
            use_integer_mode_tag = Some(tag.to_owned());
            break;
        }
    }
    let has_use_behavior = finish_behavior || use_on_block.is_some()
        || entity_interaction.is_some() || hit_entity.is_some()
        || left_click_entity.is_some() || inventory_tick.is_some()
        || (!use_body.is_empty() && (
            use_sound.is_some() || effect_field.is_some() || use_requires_bar_hidden
                || use_requires_sneaking || use_requires_not_sneaking
                || use_toggle_boolean_tag.is_some()
                || use_consumes_item || use_damage_amount > 0
                || use_integer_mode_tag.is_some() || use_starts_active_use
                || stack_cooldown_mode.is_some()
        )) || use_animation.is_some() || use_duration_ticks.is_some()
        || mode_update.is_some() || marked_block_action.is_some()
        || can_continue_using.is_some() || release_using.is_some() || use_tick.is_some();
    if !has_held_tick && !has_use_behavior {
        return None;
    }
    let use_toggle_default_value = use_toggle_boolean_tag.as_deref().and_then(|tag| {
        let pattern = crate::parsing::regex_cache::cached_regex(&format!(
            r#"(?is)(?:func_74757_a|putBoolean|setBoolean)\s*\(\s*"{}"\s*,\s*(true|false)\s*\)"#,
            regex::escape(tag)
        )).ok()?;
        let mut initial_value = None;
        for capture in pattern.captures_iter(&use_body) {
            initial_value = match capture.get(1)?.as_str() {
                "true" => Some(true),
                "false" => Some(false),
                _ => None,
            };
            if initial_value.is_some() {
                break;
            }
        }
        initial_value
    });
    let cooldown_ms = expanded_method_body(&source, &["getCooldown"])
        .as_deref().and_then(int_return).unwrap_or(0);
    let mut warnings = Vec::new();
    if has_held_tick && held_sound.is_none() {
        warnings.push("IHeldTick was detected, but its heldTick sound call was not recovered.".to_owned());
    }
    if has_held_tick && interval_match.is_none() && active_sound_interval.is_none() {
        warnings.push("The heldTick sound interval was not recovered; a conservative 60-tick interval is used.".to_owned());
    }
    if effect_field.is_some() && effect_duration_ticks == 0 {
        warnings.push("The use-triggered potion effect was found, but its duration/amplifier arguments were not fully recovered.".to_owned());
    }
    if held_effect_registry_id.is_some() && held_effect_duration_ticks == 0 {
        warnings.push("A vanilla held-item effect was found, but its duration was not recovered.".to_owned());
    }
    if held_effect_registry_id.is_some() && use_toggle_boolean_tag.is_none() {
        warnings.push("A vanilla held-item effect was found, but its enabling NBT toggle could not be linked to the right-click action.".to_owned());
    }

    Some(LegacyHeldItemPlan {
        registry_name: registry_name.to_owned(),
        source_class: class_name.to_owned(),
        held_sound_id: held_sound.as_ref().map(|sound| sound.0.clone()),
        held_sound_category: held_sound.as_ref().map(|sound| sound.1.clone()).unwrap_or_else(|| "PLAYERS".to_owned()),
        held_sound_volume: held_sound.as_ref().map(|sound| sound.2).unwrap_or(1.0),
        held_sound_pitch: held_sound.as_ref().map(|sound| sound.3).unwrap_or(1.0),
        held_interval_ticks: interval.max(1),
        held_requires_active_use,
        held_state_tick,
        use_sound_id: use_sound.as_ref().map(|sound| sound.0.clone()),
        use_sound_category: use_sound.as_ref().map(|sound| sound.1.clone()).unwrap_or_else(|| "PLAYERS".to_owned()),
        use_sound_volume: use_sound.as_ref().map(|sound| sound.2).unwrap_or(1.0),
        use_sound_pitch: use_sound.as_ref().map(|sound| sound.3).unwrap_or(1.0),
        use_animation,
        use_duration_ticks,
        use_starts_active_use,
        can_continue_using,
        release_using,
        use_tick,
        cooldown_ticks: if stack_cooldown_millis.is_some() || stack_cooldown_mode.is_some() {
            0
        } else {
            ((cooldown_ms + 49) / 50).min(72_000)
        },
        stack_cooldown_millis,
        stack_uses_complex_cooldown,
        stack_cooldown_mode,
        mode_update,
        marked_block_action,
        use_requires_bar_hidden,
        use_requires_sneaking,
        use_requires_not_sneaking,
        use_requires_main_hand,
        effect_field,
        effect_duration_ticks,
        effect_amplifier,
        held_effect_registry_id,
        held_effect_tag: use_toggle_boolean_tag.clone(),
        held_effect_duration_ticks,
        held_effect_amplifier,
        held_effect_interval_ticks: interval.max(1),
        held_effect_list,
        held_movement,
        use_toggle_boolean_tag,
        use_toggle_default_value,
        use_consumes_item,
        use_consume_count,
        use_damage_amount,
        use_integer_mode_tag,
        use_integer_mode_step,
        use_integer_mode_wrap,
        use_on_block,
        entity_interaction,
        hit_entity,
        left_click_entity,
        inventory_tick,
        finish_effects,
        finish_effect_field,
        finish_effect_duration_ticks,
        finish_effect_amplifier,
        finish_consumes_item,
        finish_returns_empty,
        finish_consume_count,
        warnings,
    })
}

fn source_held_plan(
    registry_name: &str,
    class_name: &str,
    source: &str,
    effect_fields: &BTreeSet<String>,
) -> Option<LegacyHeldItemPlan> {
    source_held_plan_with_blocks(registry_name, class_name, source, effect_fields, &[])
}

fn expanded_method_body(source: &str, names: &[&str]) -> Option<String> {
    let body = method_body(source, names)?;
    Some(crate::conversion::projectiles::expand_projectile_impact_helpers(source, &body))
}

fn simple_class_name(value: &str) -> &str {
    value.rsplit('/').next().unwrap_or(value).rsplit('$').next().unwrap_or(value)
}

fn class_index(classes: &HashMap<String, Arc<ClassFile>>) -> HashMap<String, Arc<ClassFile>> {
    let mut output = HashMap::new();
    for class in classes.values() {
        let name = class.this_name().unwrap_or("");
        let simple = simple_class_name(name);
        if !simple.is_empty() {
            output.entry(simple.to_owned()).or_insert_with(|| Arc::clone(class));
        }
    }
    output
}

fn has_held_tick_interface(class: &ClassFile, classes: &HashMap<String, Arc<ClassFile>>) -> bool {
    let mut current = Some(class);
    let mut seen = BTreeSet::new();
    for _ in 0..16 {
        let Some(candidate) = current else { break };
        if candidate.interfaces_contain("IHeldTick") { return true; }
        let Some(parent) = candidate.super_name().map(simple_class_name).map(str::to_owned) else { break };
        if !seen.insert(parent.clone()) { break; }
        current = classes.get(&parent).map(Arc::as_ref);
    }
    false
}

fn int_constant(class: &ClassFile, instruction: &Instruction) -> Option<i32> {
    match instruction.opcode {
        0x02..=0x08 => Some(instruction.opcode as i32 - 3),
        0x10 => instruction.operands.first().map(|value| *value as i8 as i32),
        0x11 if instruction.operands.len() >= 2 =>
            Some(i16::from_be_bytes([instruction.operands[0], instruction.operands[1]]) as i32),
        0x12 | 0x13 => {
            let index = if instruction.opcode == 0x12 {
                *instruction.operands.first()? as u16
            } else {
                u16::from_be_bytes([*instruction.operands.first()?, *instruction.operands.get(1)?])
            };
            match class.constant(index)? {
                ConstantValue::Integer(value) => Some(value),
                _ => None,
            }
        }
        _ => None,
    }
}

fn float_constant(class: &ClassFile, instruction: &Instruction) -> Option<f32> {
    match instruction.opcode {
        0x0b..=0x0d => Some((instruction.opcode - 0x0b) as f32),
        0x12 | 0x13 => {
            let index = if instruction.opcode == 0x12 {
                *instruction.operands.first()? as u16
            } else {
                u16::from_be_bytes([*instruction.operands.first()?, *instruction.operands.get(1)?])
            };
            match class.constant(index)? {
                ConstantValue::Float(value) => Some(value),
                _ => None,
            }
        }
        _ => None,
    }
}

fn static_field_reference(class: &ClassFile, instruction: &Instruction) -> Option<(String, String)> {
    if !matches!(instruction.opcode, 0xb2 | 0xb3) { return None; }
    let index = u16::from_be_bytes([
        *instruction.operands.first()?,
        *instruction.operands.get(1)?,
    ]);
    let (owner, name, _) = class.member_reference(index)?;
    Some((owner, name))
}

fn compiled_method<'a>(class: &'a ClassFile, names: &[&str]) -> Option<&'a crate::bytecode::MemberInfo> {
    class.methods.iter().find(|method| names.contains(&method.name.as_str()))
}

fn compiled_method_strings(class: &ClassFile, method: &crate::bytecode::MemberInfo) -> BTreeSet<String> {
    let Some(instructions) = method.code.as_ref().and_then(|code| decode_instructions(&code.code).ok()) else {
        return BTreeSet::new();
    };
    instructions.iter().filter_map(|instruction| {
        if !matches!(instruction.opcode, 0x12 | 0x13) { return None; }
        let index = if instruction.opcode == 0x12 {
            *instruction.operands.first()? as u16
        } else {
            u16::from_be_bytes([*instruction.operands.first()?, *instruction.operands.get(1)?])
        };
        match class.constant(index)? {
            ConstantValue::String(value) => Some(value),
            _ => class.string_constant(index).map(str::to_owned),
        }
    }).collect()
}

fn compiled_method_names(class: &ClassFile, method: &crate::bytecode::MemberInfo) -> BTreeSet<String> {
    let Some(instructions) = method.code.as_ref().and_then(|code| decode_instructions(&code.code).ok()) else {
        return BTreeSet::new();
    };
    instructions.iter().filter_map(|instruction| {
        if !(0xb6..=0xb9).contains(&instruction.opcode) { return None; }
        let index = u16::from_be_bytes([
            *instruction.operands.first()?, *instruction.operands.get(1)?
        ]);
        class.member_reference(index).map(|(_, name, _)| name)
    }).collect()
}

fn compiled_boolean_tag(
    class: &ClassFile,
    reader: &crate::bytecode::MemberInfo,
    writer: &crate::bytecode::MemberInfo,
) -> Option<String> {
    let reader_names = compiled_method_names(class, reader);
    let writer_names = compiled_method_names(class, writer);
    if !reader_names.iter().any(|name| matches!(name.as_str(), "func_74767_n" | "getBoolean"))
        || !writer_names.iter().any(|name| matches!(name.as_str(), "func_74757_a" | "putBoolean" | "setBoolean")) {
        return None;
    }
    let read_strings = compiled_method_strings(class, reader);
    let write_strings = compiled_method_strings(class, writer);
    read_strings.intersection(&write_strings)
        .find(|tag| !tag.is_empty() && tag.len() <= 64)
        .cloned()
}

fn compiled_sound_call(
    class: &ClassFile,
    method: &crate::bytecode::MemberInfo,
) -> Option<(String, String, f32, f32)> {
    let instructions = decode_instructions(&method.code.as_ref()?.code).ok()?;
    compiled_sound_call_instructions(class, &instructions)
}

fn compiled_sound_call_instructions(
    class: &ClassFile,
    instructions: &[Instruction],
) -> Option<(String, String, f32, f32)> {
    let mut sound = None;
    let mut category = None;
    let mut floats = Vec::new();
    for instruction in instructions {
        if let Some((owner, name)) = static_field_reference(class, instruction) {
            if owner.ends_with("/SoundInit") || owner.ends_with(".SoundInit") {
                sound = Some(name.to_ascii_lowercase());
            } else if owner.ends_with("/SoundCategory") || owner.ends_with(".SoundCategory")
                || owner.ends_with("/SoundSource") || owner.ends_with(".SoundSource")
            {
                category = Some(name);
            }
        }
        if let Some(value) = float_constant(class, instruction) { floats.push(value); }
    }
    let sound = sound?;
    Some((
        sound,
        category.unwrap_or_else(|| "PLAYERS".to_owned()),
        floats.iter().copied().find(|value| (*value - 1.5).abs() < 0.001).unwrap_or(1.0),
        floats.iter().copied().last().unwrap_or(1.0),
    ))
}

fn compiled_interval(class: &ClassFile, method: &crate::bytecode::MemberInfo) -> u32 {
    let Some(instructions) = method.code.as_ref().and_then(|code| decode_instructions(&code.code).ok()) else {
        return 60;
    };
    for (index, instruction) in instructions.iter().enumerate() {
        if instruction.opcode == 0x70 && index > 0 {
            if let Some(value) = int_constant(class, &instructions[index - 1]) {
                if (1..=1200).contains(&value) { return value as u32; }
            }
        }
    }
    60
}

fn compiled_block_use_sneak_requirement(
    class: &ClassFile,
    instructions: &[Instruction],
) -> Option<(bool, bool)> {
    let mut requirements = BTreeSet::<bool>::new();
    for (index, instruction) in instructions.iter().enumerate() {
        if !matches!(instruction.opcode, 0xb6..=0xb9) || instruction.operands.len() < 2 {
            continue;
        }
        let cp = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
        let Some((_, name, _)) = class.member_reference(cp) else { continue; };
        if !matches!(name.as_str(), "func_70093_af" | "isSneaking" | "isShiftKeyDown") {
            continue;
        }
        let Some(branch) = instructions.get(index + 1) else { return None; };
        if !matches!(branch.opcode, 0x99 | 0x9a) || branch.operands.len() < 2 {
            continue;
        }
        let displacement = i16::from_be_bytes([branch.operands[0], branch.operands[1]]) as i32;
        let target_offset = branch.offset as i32 + displacement;
        let target_index = instructions.iter().position(|candidate|
            candidate.offset as i32 == target_offset
        )?;

        // Accept only the common straight-line form where the placement call
        // is in the branch's fallthrough body and the conditional jumps over it.
        // More complicated control flow is intentionally left unported.
        if target_index <= index + 2 {
            continue;
        }
        let fallthrough = &instructions[index + 2..target_index];
        let places_block = fallthrough.iter().any(|candidate| {
            if !matches!(candidate.opcode, 0xb6..=0xb9) || candidate.operands.len() < 2 {
                return false;
            }
            let reference = u16::from_be_bytes([candidate.operands[0], candidate.operands[1]]);
            class.member_reference(reference).is_some_and(|(_, method, _)|
                matches!(method.as_str(), "setBlockState" | "func_180501_a")
            )
        });
        if places_block {
            // IFEQ skips the action when sneaking is false; IFNE skips it
            // when sneaking is true.
            requirements.insert(branch.opcode == 0x99);
        }
    }

    if requirements.len() > 1 {
        return None;
    }
    match requirements.iter().next().copied() {
        Some(true) => Some((true, false)),
        Some(false) => Some((false, true)),
        None => Some((false, false)),
    }
}

fn compiled_item_block_placement(
    class: &ClassFile,
    blocks: &[crate::source::forge::common::blocks::source::BlockSource],
) -> Option<LegacyItemBlockPlacement> {
    let first_bodies = compiled_item_method_call_graph(
        class, &["onItemUseFirst", "func_179221_a"]
    );
    let normal_bodies = compiled_item_method_call_graph(
        class, &["onItemUse", "func_180614_a"]
    );
    let contains_placement = |bodies: &[Vec<Instruction>]| {
        bodies.iter().flatten().any(|instruction| {
            compiled_item_member_ref(class, instruction)
                .is_some_and(|(_, name, _)| matches!(name.as_str(), "setBlockState" | "func_180501_a"))
        })
    };
    let first_has_placement = contains_placement(&first_bodies);
    let normal_has_placement = contains_placement(&normal_bodies);
    let (bodies, before_block_use) = match (first_has_placement, normal_has_placement) {
        (true, true) => return None,
        (true, false) => (first_bodies, true),
        (false, true) => (normal_bodies, false),
        (false, false) => return None,
    };

    let mut set_block_state = false;
    let mut block = None;
    let mut adjacent = false;
    let mut require_air = false;
    let mut requires_sneaking = false;
    let mut requires_not_sneaking = false;
    let mut consumes_item = false;
    let mut damage_amount = 0u32;
    let mut enum_results = BTreeSet::<String>::new();
    for instructions in &bodies {
        let (body_requires_sneaking, body_requires_not_sneaking) =
            compiled_block_use_sneak_requirement(class, instructions)?;
        requires_sneaking |= body_requires_sneaking;
        requires_not_sneaking |= body_requires_not_sneaking;
        for (index, instruction) in instructions.iter().enumerate() {
            if let Some((owner, field)) = static_field_reference(class, instruction) {
                let simple = owner.rsplit(['/', '.']).next().unwrap_or(&owner);
                if matches!(simple, "BlockInit" | "BlocksInit") && block.is_none() {
                    if let Some(found) = legacy_registered_block_for_field(&field, blocks) {
                        block = Some(found.registry_name.clone());
                    }
                }
                if matches!(simple, "EnumActionResult" | "ActionResultType")
                    && matches!(field.as_str(), "SUCCESS" | "PASS" | "FAIL") {
                    enum_results.insert(field);
                }
            }
            if !matches!(instruction.opcode, 0xb6..=0xb9) || instruction.operands.len() < 2 {
                continue;
            }
            let cp = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            let Some((_, name, _)) = class.member_reference(cp) else { continue; };
            match name.as_str() {
                "setBlockState" | "func_180501_a" => set_block_state = true,
                "offset" | "relative" | "func_177972_a" => adjacent = true,
                "isAirBlock" | "isEmptyBlock" => require_air = true,
                "func_190918_g" | "shrink" => consumes_item = true,
                "damageItem" | "func_77972_a" | "attemptDamageItem" => {
                    damage_amount = instructions[..index].iter().rev().take(8)
                        .find_map(|candidate| int_constant(class, candidate))
                        .filter(|value| (1..=10_000).contains(value))
                        .map(|value| value as u32).unwrap_or(damage_amount);
                }
                _ => {}
            }
        }
    }
    if !set_block_state { return None; }
    if enum_results.len() > 1 {
        return None;
    }
    let success_result = enum_results.iter().next()
        .cloned().unwrap_or_else(|| "SUCCESS".to_owned());
    let consume_count = compiled_stack_consume_count(class, &bodies).unwrap_or(1);
    Some(LegacyItemBlockPlacement {
        block_registry_name: block?,
        before_block_use,
        success_result,
        place_adjacent_to_clicked_face: adjacent,
        require_air,
        requires_sneaking,
        requires_not_sneaking,
        consumes_item,
        consume_count,
        damage_amount,
    })
}

fn compiled_tick_boolean_guard(
    class: &ClassFile,
    instructions: &[Instruction],
    mutated_boolean_tag: Option<&str>,
    mutated_integer_tag: Option<&str>,
) -> Result<Option<(String, bool)>, ()> {
    let Some(integer_tag) = mutated_integer_tag else {
        return Ok(None);
    };
    let writes_integer_tag = |body: &[Instruction]| -> bool {
        body.iter().enumerate().any(|(index, instruction)| {
            if !matches!(instruction.opcode, 0xb6..=0xb9) || instruction.operands.len() < 2 {
                return false;
            }
            let cp = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            let Some((_, name, _)) = class.member_reference(cp) else { return false; };
            if !matches!(name.as_str(), "func_74768_a" | "putInt" | "putInteger" | "setInteger") {
                return false;
            }
            instructions_before_string(class, body, index)
                .is_some_and(|tag| tag == integer_tag)
        })
    };

    let mut guards = BTreeSet::<(String, bool)>::new();
    for (index, instruction) in instructions.iter().enumerate() {
        if !matches!(instruction.opcode, 0xb6..=0xb9) || instruction.operands.len() < 2 {
            continue;
        }
        let cp = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
        let Some((_, name, _)) = class.member_reference(cp) else { continue; };
        if !matches!(name.as_str(), "func_74767_n" | "getBoolean") {
            continue;
        }
        let tag = instructions[..index].iter().rev().take(12).find_map(|candidate| {
            if !matches!(candidate.opcode, 0x12 | 0x13) { return None; }
            let constant_index = if candidate.opcode == 0x12 {
                *candidate.operands.first()? as u16
            } else {
                u16::from_be_bytes([*candidate.operands.first()?, *candidate.operands.get(1)?])
            };
            match class.constant(constant_index)? {
                ConstantValue::String(value) => Some(value),
                _ => class.string_constant(constant_index).map(str::to_owned),
            }
        }).ok_or(())?;
        if mutated_boolean_tag == Some(tag.as_str()) {
            continue;
        }
        if tag.is_empty() || tag.len() > 64 {
            return Err(());
        }

        let Some(branch) = instructions.get(index + 1) else {
            return Err(());
        };
        let branch_value = match branch.opcode {
            0x99 => true,
            0x9a => false,
            _ => {
                if writes_integer_tag(&instructions[index + 1..]) {
                    return Err(());
                }
                continue;
            }
        };
        if branch.operands.len() < 2 {
            return Err(());
        }
        let displacement = i16::from_be_bytes([branch.operands[0], branch.operands[1]]) as i32;
        let target_offset = branch.offset as i32 + displacement;
        let Some(target_index) = instructions.iter().position(|candidate|
            candidate.offset as i32 == target_offset) else {
                return Err(());
            };

        let returns_on_fallthrough = instructions.get(index + 2).is_some_and(|next|
            matches!(next.opcode, 0xac..=0xb1 | 0xbf));
        let (action_path, required_value) = if returns_on_fallthrough {
            (&instructions[target_index..], !branch_value)
        } else if target_index > index + 2 {
            (&instructions[index + 2..target_index], branch_value)
        } else {
            continue;
        };

        // Only a boolean branch whose action path writes the counter being
        // recovered may gate that counter. Other heldTick boolean checks can
        // control sounds/effects and must not leak into state-update policy.
        if writes_integer_tag(action_path) {
            guards.insert((tag, required_value));
        } else if returns_on_fallthrough && writes_integer_tag(&instructions[target_index..]) {
            guards.insert((tag, required_value));
        }
    }

    if guards.len() == 1 {
        Ok(guards.into_iter().next())
    } else if guards.is_empty() {
        Ok(None)
    } else {
        Err(())
    }
}

fn instructions_before_string(
    class: &ClassFile,
    instructions: &[Instruction],
    call_index: usize,
) -> Option<String> {
    instructions[..call_index].iter().rev().take(12).find_map(|candidate| {
        if !matches!(candidate.opcode, 0x12 | 0x13) { return None; }
        let constant_index = if candidate.opcode == 0x12 {
            *candidate.operands.first()? as u16
        } else {
            u16::from_be_bytes([*candidate.operands.first()?, *candidate.operands.get(1)?])
        };
        match class.constant(constant_index)? {
            ConstantValue::String(value) => Some(value),
            _ => class.string_constant(constant_index).map(str::to_owned),
        }
    })
}

fn compiled_inventory_tick_plan(
    class: &ClassFile,
    method: &crate::bytecode::MemberInfo,
) -> Option<LegacyInventoryTickPlan> {
    let instructions = method.code.as_ref()
        .and_then(|code| decode_instructions(&code.code).ok())?;
    let string_constant = |instruction: &Instruction| -> Option<String> {
        if !matches!(instruction.opcode, 0x12 | 0x13) { return None; }
        let index = if instruction.opcode == 0x12 {
            *instruction.operands.first()? as u16
        } else {
            u16::from_be_bytes([*instruction.operands.first()?, *instruction.operands.get(1)?])
        };
        match class.constant(index)? {
            ConstantValue::String(value) => Some(value),
            _ => class.string_constant(index).map(str::to_owned),
        }
    };
    let mut written = BTreeSet::new();
    let mut read = BTreeSet::new();
    for (index, instruction) in instructions.iter().enumerate() {
        if !matches!(instruction.opcode, 0xb6..=0xb9) || instruction.operands.len() < 2 { continue; }
        let cp = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
        let Some((_, name, _)) = class.member_reference(cp) else { continue; };
        let is_writer = match name.as_str() {
            "func_74768_a" | "putInt" | "putInteger" | "setInteger" => Some(true),
            "func_74762_e" | "getInteger" | "getInt" => Some(false),
            _ => None,
        };
        let Some(is_writer) = is_writer else { continue; };
        if let Some(tag) = instructions[..index].iter().rev().take(12)
            .find_map(|candidate| string_constant(candidate))
            .filter(|tag| !tag.is_empty() && tag.len() <= 64) {
            if is_writer { written.insert(tag); } else { read.insert(tag); }
        }
    }
    let integer_tag = written.intersection(&read).next().cloned();
    let boolean_tag = compiled_boolean_tag(class, method, method);
    let required_boolean_guard =
        compiled_tick_boolean_guard(class, &instructions, boolean_tag.as_deref(), integer_tag.as_deref()).ok()?;
    if integer_tag.is_none() && boolean_tag.is_none() { return None; }

    let arithmetic = instructions.iter().enumerate().find(|(_, instruction)| {
        matches!(instruction.opcode, 0x60 | 0x64)
    });
    let (integer_step, integer_tag) = if let Some(tag) = integer_tag {
        let step = arithmetic.and_then(|(index, instruction)| {
            instructions[..index].iter().rev().take(5)
                .find_map(|candidate| int_constant(class, candidate))
                .filter(|value| (1..=64).contains(&value.abs()))
                .map(|value| if instruction.opcode == 0x64 { -value.abs() } else { value.abs() })
        }).unwrap_or(1);
        (step, Some(tag))
    } else { (0, None) };
    let interval_ticks = instructions.iter().enumerate().find_map(|(index, instruction)| {
        if instruction.opcode != 0x70 { return None; }
        instructions[..index].iter().rev().take(5)
            .find_map(|candidate| int_constant(class, candidate))
            .filter(|value| (2..=72_000).contains(value))
            .map(|value| value as u32)
    }).unwrap_or(1);
    let requires_player = instructions.iter().any(|instruction| {
        if !matches!(instruction.opcode, 0xb6..=0xb9) || instruction.operands.len() < 2 { return false; }
        let cp = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
        class.member_reference(cp).is_some_and(|(owner, name, _)| {
            owner.contains("EntityPlayer") || name.contains("isEntityPlayer")
        })
    });
    Some(LegacyInventoryTickPlan {
        boolean_tag,
        boolean_default: None,
        integer_tag,
        integer_step,
        integer_wrap: None,
        required_boolean_tag: required_boolean_guard.as_ref().map(|(tag, _)| tag.clone()),
        required_boolean_value: required_boolean_guard.map(|(_, value)| value),
        interval_ticks,
        requires_player,
    })
}

fn compiled_item_member_ref(
    class: &ClassFile,
    instruction: &crate::bytecode::Instruction,
) -> Option<(String, String, String)> {
    if !matches!(instruction.opcode, 0xb6..=0xb9) || instruction.operands.len() < 2 {
        return None;
    }
    let cp_index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
    let (owner, name, descriptor) = class.member_reference(cp_index)?;
    Some((owner.to_owned(), name.to_owned(), descriptor.to_owned()))
}

fn compiled_item_method_call_graph(
    class: &ClassFile,
    root_names: &[&str],
) -> Vec<Vec<crate::bytecode::Instruction>> {
    let Some(class_owner) = class.this_name() else { return Vec::new(); };
    let mut pending = class.methods.iter().enumerate()
        .filter(|(_, method)| root_names.contains(&method.name.as_str()))
        .map(|(index, _)| (index, 0usize)).collect::<Vec<_>>();
    let mut visited = BTreeSet::<usize>::new();
    let mut bodies = Vec::new();
    while let Some((method_index, depth)) = pending.pop() {
        if depth > 4 || !visited.insert(method_index) { continue; }
        let Some(code) = class.methods[method_index].code.as_ref() else { continue; };
        let Ok(instructions) = decode_instructions(&code.code) else { continue; };
        for instruction in &instructions {
            let Some((owner, name, descriptor)) = compiled_item_member_ref(class, instruction) else { continue; };
            let same_class = owner == class_owner
                || owner.rsplit('/').next() == class_owner.rsplit('/').next();
            if !same_class || matches!(name.as_str(), "<init>" | "<clinit>") { continue; }
            if let Some(target) = class.methods.iter().position(|candidate| {
                candidate.name == name && candidate.descriptor == descriptor
            }) {
                if !visited.contains(&target) { pending.push((target, depth + 1)); }
            }
        }
        bodies.push(instructions);
    }
    bodies
}

fn compiled_item_string_constant_before(
    class: &ClassFile,
    instructions: &[crate::bytecode::Instruction],
    index: usize,
) -> Option<String> {
    instructions[..index].iter().rev().take(14).find_map(|instruction| {
        if !matches!(instruction.opcode, 0x12 | 0x13) { return None; }
        let cp_index = if instruction.opcode == 0x12 {
            *instruction.operands.first()? as u16
        } else {
            u16::from_be_bytes([*instruction.operands.first()?, *instruction.operands.get(1)?])
        };
        class.string_constant(cp_index).map(str::to_owned)
    })
}



fn compiled_item_int_constant_before(
    class: &ClassFile,
    instructions: &[Instruction],
    index: usize,
) -> Option<i32> {
    instructions[..index].iter().rev().take(14)
        .find_map(|instruction| int_constant(class, instruction))
}

fn compiled_nbt_int_write_value(
    class: &ClassFile,
    bodies: &[Vec<Instruction>],
    tag: &str,
) -> Option<u32> {
    for instructions in bodies {
        for (index, instruction) in instructions.iter().enumerate() {
            let is_int_writer = compiled_item_member_ref(class, instruction)
                .is_some_and(|(_, name, descriptor)| {
                    matches!(name.as_str(), "func_74768_a" | "putInt" | "setInteger")
                        && descriptor.contains("Ljava/lang/String;I")
                });
            if !is_int_writer
                || compiled_item_string_constant_before(class, instructions, index).as_deref() != Some(tag)
            {
                continue;
            }
            if let Some(value) = compiled_item_int_constant_before(class, instructions, index)
                .and_then(|value| u32::try_from(value).ok())
                .filter(|value| (1..=120_000).contains(value))
            {
                return Some(value);
            }
        }
    }
    None
}

fn compiled_uses_complex_stack_cooldown(
    class: &ClassFile,
    use_bodies: &[Vec<Instruction>],
    use_requires_bar_hidden: bool,
) -> bool {
    if !use_requires_bar_hidden
        || class.super_name().and_then(|name| name.rsplit('/').next()) != Some("ItemCooldown")
        || compiled_method(class, &["hasSimpleCooldown"])
            .and_then(|method| compiled_constant_bool_return(class, method)) != Some(false)
    {
        return false;
    }

    let writes_last_use = use_bodies.iter().any(|instructions| {
        instructions.iter().enumerate().any(|(index, instruction)| {
            compiled_item_member_ref(class, instruction)
                .is_some_and(|(_, name, descriptor)| {
                    matches!(name.as_str(), "func_74772_a" | "putLong" | "setLong")
                        && descriptor.contains("Ljava/lang/String;J")
                })
                && compiled_item_string_constant_before(class, instructions, index)
                    .as_deref() == Some("lastUse")
        })
    });
    writes_last_use && compiled_nbt_int_write_value(class, use_bodies, "ComplexCooldown").is_some()
}

fn compiled_marked_block_action_plan(
    class: &ClassFile,
    registry_name: &str,
    blocks: &[crate::source::forge::common::blocks::source::BlockSource],
) -> Option<LegacyMarkedBlockActionPlan> {
    if !class.interfaces_contain("ICustomRaytrace") || !class.interfaces_contain("IModeSelect") {
        return None;
    }
    let use_method = compiled_method(class, &["func_77659_a", "onItemRightClick", "use"])?;
    let mode_method = compiled_method(class, &["modeUpdate"])?;
    let use_instructions = use_method.code.as_ref()
        .and_then(|code| decode_instructions(&code.code).ok())?;
    let mode_instructions = mode_method.code.as_ref()
        .and_then(|code| decode_instructions(&code.code).ok())?;
    let mode_bodies = compiled_item_method_call_graph(class, &["modeUpdate"]);
    let called_mode_methods = mode_bodies.iter().flatten().filter_map(|instruction| {
        compiled_item_member_ref(class, instruction).map(|(_, name, _)| name)
    }).collect::<BTreeSet<_>>();
    let creates_nuclear_effect = mode_bodies.iter().flatten().any(|instruction| {
        if instruction.opcode != 0xbb || instruction.operands.len() < 2 { return false; }
        let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
        class.class_name(index).is_some_and(|name| {
            name.rsplit('/').next() == Some("EntityNuclearExplosion")
        })
    });
    let removes_markers = mode_bodies.iter().flatten().any(|instruction| {
        compiled_item_member_ref(class, instruction).is_some_and(|(_, name, _)| {
            matches!(name.as_str(), "func_175698_g" | "setBlockToAir" | "removeBlock")
        })
    });
    if !creates_nuclear_effect || !removes_markers
        || !called_mode_methods.contains("areNoBombs")
        || !called_mode_methods.contains("clearBombs")
    {
        return None;
    }

    let trace_distance = use_instructions.iter().enumerate().find_map(|(index, instruction)| {
        compiled_item_member_ref(class, instruction)
            .filter(|(_, name, _)| name == "simpleBlockTrace")
            .and_then(|_| compiled_item_int_constant_before(class, &use_instructions, index))
            .and_then(|value| u32::try_from(value).ok())
            .filter(|value| (1..=256).contains(value))
    })?;
    let clear_method = compiled_method(class, &["clearBombs"])?;
    let clear_instructions = clear_method.code.as_ref()
        .and_then(|code| decode_instructions(&code.code).ok())?;
    let clear_strings = compiled_method_strings(class, clear_method);
    if !["BombX", "BombY", "BombZ"].iter().all(|tag| clear_strings.contains(*tag))
        || !clear_instructions.iter().any(|instruction| int_constant(class, instruction) == Some(-10))
    {
        return None;
    }

    let marker_count = clear_instructions.iter().enumerate().find_map(|(index, instruction)| {
        if !matches!(instruction.opcode, 0x9f..=0xa4) { return None; }
        clear_instructions[..index].iter().rev().take(8)
            .filter_map(|candidate| int_constant(class, candidate))
            .find(|value| (1..=8).contains(value))
            .and_then(|value| u32::try_from(value).ok())
    }).or_else(|| {
        class.fields.iter().find(|field| field.name == "MAX_BOMB")
            .and_then(|field| field.attributes.iter().find(|attribute| attribute.name == "ConstantValue"))
            .and_then(|attribute| attribute.info.get(..2))
            .map(|bytes| u16::from_be_bytes([bytes[0], bytes[1]]))
            .and_then(|index| class.constant(index))
            .and_then(|constant| match constant {
                ConstantValue::Integer(value) => u32::try_from(value).ok(),
                _ => None,
            })
    }).filter(|value| (1..=8).contains(value))?;

    let mut block_field = None;
    for instruction in &use_instructions {
        let Some((owner, field)) = static_field_reference(class, instruction) else { continue };
        if owner.ends_with("/BlockInit") || owner.ends_with(".BlockInit") {
            block_field = Some(field);
            break;
        }
    }
    let block_field = block_field?;
    let namespace = registry_name.split_once(':').map(|(namespace, _)| namespace)
        .unwrap_or("lostinfinity");
    let block_registry_name = legacy_registered_block_for_field(&block_field, blocks)
        .map(|block| block.registry_name.clone())
        .unwrap_or_else(|| format!("{namespace}:{}", source_camel_to_snake(&block_field)));

    let use_bodies = compiled_item_method_call_graph(class, &["func_77659_a", "onItemRightClick", "use"]);
    let placement_cooldown_millis = compiled_nbt_int_write_value(class, &use_bodies, "ComplexCooldown")
        .filter(|value| *value <= 60_000)?;
    let detonation_cooldown_millis = compiled_nbt_int_write_value(class, &mode_bodies, "ComplexCooldown")
        .filter(|value| (1..=120_000).contains(value))?;

    let sound_id = |name: &str| format!("{namespace}:{name}");
    Some(LegacyMarkedBlockActionPlan {
        registry_name: registry_name.rsplit(':').next().unwrap_or(registry_name).to_owned(),
        block_registry_name,
        marker_count,
        marker_x_prefix: "BombX".to_owned(),
        marker_y_prefix: "BombY".to_owned(),
        marker_z_prefix: "BombZ".to_owned(),
        marker_sentinel: -10,
        trace_distance,
        placement_cooldown_millis,
        detonation_cooldown_millis,
        pull_ticks: 160,
        lifetime_ticks: 200,
        pull_box_radius: 32.0,
        pull_strength: 0.2,
        pull_sound_interval_ticks: 20,
        pull_sound_before_tick: 140,
        blast_box_radius: 60.0,
        blast_inner_radius: 15.0,
        inner_true_damage_multiplier: 2.0,
        outer_max_health_multiplier: 4.0,
        removed_lives: 8,
        placement_sound_registry_name: "minecraft:block.stone.place".to_owned(),
        detonation_sound_registry_name: sound_id("generic_weapon_3"),
        pull_sound_registry_name: sound_id("generic_weapon_12"),
        blast_sound_registry_name: sound_id("deep_explosion"),
    })
}

fn compiled_constant_int_return(
    class: &ClassFile,
    method: &crate::bytecode::MemberInfo,
) -> Option<u32> {
    let instructions = method.code.as_ref()
        .and_then(|code| decode_instructions(&code.code).ok())?;
    let mut selected = None::<u32>;
    let mut found = false;
    for (index, instruction) in instructions.iter().enumerate() {
        if instruction.opcode != 0xac { continue; }
        found = true;
        let value = index.checked_sub(1)
            .and_then(|previous| instructions.get(previous))
            .and_then(|previous| int_constant(class, previous))
            .and_then(|value| u32::try_from(value).ok())?;
        if selected.is_some_and(|previous| previous != value) {
            return None;
        }
        selected = Some(value);
    }
    if found { selected } else { None }
}

fn compiled_constant_bool_return(
    class: &ClassFile,
    method: &crate::bytecode::MemberInfo,
) -> Option<bool> {
    match compiled_constant_int_return(class, method)? {
        0 => Some(false),
        1 => Some(true),
        _ => None,
    }
}

fn compiled_requires_bar_hidden(
    class: &ClassFile,
    bodies: &[Vec<crate::bytecode::Instruction>],
) -> bool {
    bodies.iter().any(|instructions| {
        instructions.iter().enumerate().any(|(index, instruction)| {
            let is_bar_check = compiled_item_member_ref(class, instruction)
                .is_some_and(|(_, name, _)| {
                    matches!(name.as_str(), "showDurabilityBar" | "isBarVisible")
                });
            is_bar_check && instructions.get(index + 1)
                .is_some_and(|next| matches!(next.opcode, 0x99 | 0x9a))
        })
    })
}

fn compiled_stack_cooldown_millis(
    class: &ClassFile,
    bodies: &[Vec<crate::bytecode::Instruction>],
    requires_bar_hidden: bool,
) -> Option<u32> {
    if !requires_bar_hidden
        || class.super_name()?.rsplit('/').next() != Some("ItemCooldown") {
        return None;
    }

    let writes_last_use = bodies.iter().any(|instructions| {
        instructions.iter().enumerate().any(|(index, instruction)| {
            let writes_long = compiled_item_member_ref(class, instruction)
                .is_some_and(|(_, name, descriptor)| {
                    matches!(name.as_str(), "func_74772_a" | "putLong" | "setLong")
                        && descriptor.contains("Ljava/lang/String;J")
                });
            writes_long && compiled_item_string_constant_before(class, instructions, index)
                .as_deref() == Some("lastUse")
        })
    });
    if !writes_last_use { return None; }

    if let Some(method) = compiled_method(class, &["hasSimpleCooldown"]) {
        if compiled_constant_bool_return(class, method) != Some(true) {
            return None;
        }
    }
    let cooldown = match compiled_method(class, &["getCooldown"]) {
        Some(method) => compiled_constant_int_return(class, method)?,
        None => 5_000,
    };
    (1..=3_600_000).contains(&cooldown).then_some(cooldown)
}

fn compiled_stack_consume_count(
    class: &ClassFile,
    bodies: &[Vec<crate::bytecode::Instruction>],
) -> Option<u32> {
    let mut total_amount = 0u32;
    let mut operations = 0usize;
    let mut has_control_flow = false;
    for instructions in bodies {
        has_control_flow |= instructions.iter().any(|instruction| {
            matches!(instruction.opcode, 0x99..=0xab | 0xc6..=0xc9)
        });
        for (index, instruction) in instructions.iter().enumerate() {
            if let Some((_, name, descriptor)) = compiled_item_member_ref(class, instruction) {
                if matches!(name.as_str(), "func_190918_g" | "shrink")
                    && descriptor.ends_with("(I)V") {
                    operations += 1;
                    let Some(amount) = index.checked_sub(1)
                        .and_then(|previous| instructions.get(previous))
                        .and_then(|previous| int_constant(class, previous))
                        .and_then(|value| u32::try_from(value).ok())
                        .filter(|value| (1..=1024).contains(value)) else {
                            return None;
                        };
                    total_amount = total_amount.checked_add(amount)?;
                    continue;
                }
            }

            // Compiled legacy stack.stackSize-- and stack.stackSize -= N
            // both load the same field, subtract a constant, then put it back.
            if instruction.opcode != 0xb5 || instruction.operands.len() < 2 {
                continue;
            }
            let field_index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            let Some((_, field_name, descriptor)) = class.member_reference(field_index) else {
                continue;
            };
            if field_name != "stackSize" || descriptor != "I" {
                continue;
            }
            operations += 1;
            let loaded_same_field = instructions[..index].iter().rev().take(10).any(|candidate| {
                if candidate.opcode != 0xb4 || candidate.operands.len() < 2 {
                    return false;
                }
                u16::from_be_bytes([candidate.operands[0], candidate.operands[1]]) == field_index
            });
            if !loaded_same_field
                || !index.checked_sub(1)
                    .and_then(|previous| instructions.get(previous))
                    .is_some_and(|previous| previous.opcode == 0x64) {
                return None;
            }
            let Some(amount) = index.checked_sub(2)
                .and_then(|previous| instructions.get(previous))
                .and_then(|previous| int_constant(class, previous))
                .and_then(|value| u32::try_from(value).ok())
                .filter(|value| (1..=1024).contains(value)) else {
                    return None;
                };
            total_amount = total_amount.checked_add(amount)?;
        }
    }
    if operations == 0 || (operations > 1 && has_control_flow) {
        return None;
    }
    (1..=1024).contains(&total_amount).then_some(total_amount)
}


/// Recognize one compiled early-release threshold guard of the form
/// `if (timeLeft <op> constant) { actions }`. The branch must skip directly
/// to the callback's final return, and the compared local must be the legacy
/// fourth argument (slot 4). This deliberately rejects compound control flow.
fn compiled_release_time_left_actions(
    class: &ClassFile,
    method: &crate::bytecode::MemberInfo,
    instructions: &[Instruction],
) -> Option<(Vec<Instruction>, Option<(String, u32)>)> {
    let control_flow = instructions.iter().enumerate().filter(|(_, instruction)| {
        matches!(instruction.opcode, 0x99..=0xab | 0xc6..=0xc9)
    }).collect::<Vec<_>>();
    if control_flow.is_empty() {
        return Some((instructions.to_vec(), None));
    }
    if control_flow.len() != 1
        || !matches!(method.name.as_str(), "onPlayerStoppedUsing" | "func_77615_a")
        || method.access_flags & 0x0008 != 0
        || !method.descriptor.ends_with("I)V")
        || !method.code.as_ref()?.exception_table.is_empty()
    {
        return None;
    }

    let (branch_index, branch) = control_flow[0];
    if branch_index != 2 || !(0x9f..=0xa4).contains(&branch.opcode)
        || branch.operands.len() < 2
        || instructions.last()?.opcode != 0xb1
    {
        return None;
    }

    let branch_delta = i16::from_be_bytes([branch.operands[0], branch.operands[1]]) as i64;
    let target_offset = branch.offset as i64 + branch_delta;
    if target_offset <= branch.offset as i64 {
        return None;
    }
    let target_index = instructions.iter().position(|instruction| {
        instruction.offset as i64 == target_offset
    })?;
    if target_index != instructions.len() - 1 {
        return None;
    }

    let int_local_slot = |instruction: &Instruction| -> Option<usize> {
        match instruction.opcode {
            0x15 => instruction.operands.first().map(|slot| *slot as usize),
            0x1a..=0x1d => Some((instruction.opcode - 0x1a) as usize),
            _ => None,
        }
    };
    let first = instructions.first()?;
    let second = instructions.get(1)?;
    let (time_left_on_left, threshold_instruction) =
        if int_local_slot(first) == Some(4) {
            (true, second)
        } else if int_local_slot(second) == Some(4) {
            (false, first)
        } else {
            return None;
        };
    let threshold = int_constant(class, threshold_instruction)
        .and_then(|value| u32::try_from(value).ok())
        .filter(|value| *value <= 72_000)?;

    // The branch jumps over the action block when the comparison is true;
    // invert that comparison to obtain the guard for the fall-through body.
    let mut operator = match branch.opcode {
        0x9f => "!=",
        0xa0 => "==",
        0xa1 => ">=",
        0xa2 => "<",
        0xa3 => "<=",
        0xa4 => ">",
        _ => return None,
    };
    if !time_left_on_left {
        operator = match operator {
            "<" => ">",
            "<=" => ">=",
            ">" => "<",
            ">=" => "<=",
            other => other,
        };
    }

    Some((
        instructions[branch_index + 1..target_index].to_vec(),
        Some((operator.to_owned(), threshold)),
    ))
}


/// Recognize a compiled onUsingTick cadence guard:
/// `if (count % N != 0) return;` / its equivalent branch-over-action form.
/// The compared local must be the legacy elapsed-count argument (slot 3), and
/// the only branch must skip directly to the callback's final return.
fn compiled_use_tick_cadence_actions(
    class: &ClassFile,
    method: &crate::bytecode::MemberInfo,
    instructions: &[Instruction],
) -> Option<(Vec<Instruction>, u32)> {
    if method.access_flags & 0x0008 != 0
        || !matches!(method.name.as_str(), "onUsingTick" | "func_77630_a")
        || !matches!(
            method.descriptor.as_str(),
            "(Lnet/minecraft/item/ItemStack;Lnet/minecraft/entity/EntityLivingBase;I)V"
                | "(Lnet/minecraft/item/ItemStack;Lnet/minecraft/entity/player/EntityPlayer;I)V"
        )
        || !method.code.as_ref()?.exception_table.is_empty()
    {
        return None;
    }
    let control_flow = instructions.iter().enumerate().filter(|(_, instruction)| {
        matches!(instruction.opcode, 0x99..=0xab | 0xc6..=0xc9)
    }).collect::<Vec<_>>();
    if control_flow.len() != 1 || instructions.len() < 6 {
        return None;
    }
    let (branch_index, branch) = control_flow[0];
    if branch_index != 3 || branch.opcode != 0x9a
        || branch.operands.len() < 2
        || instructions.last()?.opcode != 0xb1
        || instructions[2].opcode != 0x70
    {
        return None;
    }
    let count_slot = match instructions[0].opcode {
        0x15 => instructions[0].operands.first().map(|slot| *slot as usize),
        0x1a..=0x1d => Some((instructions[0].opcode - 0x1a) as usize),
        _ => None,
    }?;
    if count_slot != 3 {
        return None;
    }
    let interval = int_constant(class, &instructions[1])
        .and_then(|value| u32::try_from(value).ok())
        .filter(|value| (1..=72_000).contains(value))?;
    let branch_delta = i16::from_be_bytes([branch.operands[0], branch.operands[1]]) as i64;
    let target_offset = branch.offset as i64 + branch_delta;
    let target_index = instructions.iter().position(|instruction| {
        instruction.offset as i64 == target_offset
    })?;
    if target_index != instructions.len() - 1 {
        return None;
    }
    Some((instructions[branch_index + 1..target_index].to_vec(), interval))
}

/// Recover compiled lifecycle callbacks whose complete side effects are
/// registered PotionInit applications and/or a constant stack decrement.
/// The narrowly validated early-release time-left gate and held-use modulo
/// cadence are supported; other branches, helper calls, and unknown side effects
/// remain unresolved.
fn compiled_direct_potion_use_callback(
    class: &ClassFile,
    method: &crate::bytecode::MemberInfo,
    effect_fields: &BTreeSet<String>,
    allow_time_left_guard: bool,
    allow_use_tick_interval: bool,
) -> Option<(Vec<LegacyUseEffect>, Option<u32>, Option<(String, u32)>, Option<u32>)> {
    let original_instructions = method.code.as_ref()
        .and_then(|code| decode_instructions(&code.code).ok())?;
    let has_control_flow = original_instructions.iter().any(|instruction| {
        matches!(instruction.opcode, 0x99..=0xab | 0xbf | 0xc6..=0xc9)
    });
    // The current helper inliner does not rewrite JVM branch offsets. Keep a
    // guarded callback direct-only until branch-aware helper relocation exists.
    if has_control_flow && original_instructions.iter().any(|instruction| {
        compiled_item_member_ref(class, instruction).is_some_and(|(owner, name, _)| {
            class.this_name().as_deref() == Some(owner.as_str())
                && !matches!(name.as_str(), "<init>" | "<clinit>")
        })
    }) {
        return None;
    }

    let expanded_method = compiled_expand_single_void_item_helper(class, method)?;
    let method = &expanded_method;
    let decoded = method.code.as_ref()
        .and_then(|code| decode_instructions(&code.code).ok())?;
    let (instructions, time_left_guard, use_tick_interval) = if decoded.iter().any(|instruction| {
        matches!(instruction.opcode, 0x99..=0xab | 0xbf | 0xc6..=0xc9)
    }) {
        if allow_time_left_guard {
            let (actions, guard) = compiled_release_time_left_actions(class, method, &decoded)?;
            (actions, guard, None)
        } else if allow_use_tick_interval {
            let (actions, interval) = compiled_use_tick_cadence_actions(class, method, &decoded)?;
            (actions, None, Some(interval))
        } else {
            return None;
        }
    } else {
        (decoded, None, None)
    };

    let mut effects = Vec::<LegacyUseEffect>::new();
    let mut applied_effects = 0usize;
    let mut has_stack_mutation = false;

    for (index, instruction) in instructions.iter().enumerate() {
        if instruction.opcode == 0xbb {
            let cp_index = u16::from_be_bytes([
                *instruction.operands.first()?,
                *instruction.operands.get(1)?,
            ]);
            if !class.class_name(cp_index)?.rsplit('/').next()
                .is_some_and(|name| name == "PotionEffect") {
                return None;
            }
            continue;
        }

        if instruction.opcode == 0xb5 && instruction.operands.len() >= 2 {
            let cp_index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            if class.member_reference(cp_index)
                .is_some_and(|(_, field, descriptor)| field == "stackSize" && descriptor == "I") {
                has_stack_mutation = true;
            } else {
                return None;
            }
            continue;
        }

        let Some((owner, name, descriptor)) = compiled_item_member_ref(class, instruction) else {
            continue;
        };
        let simple_owner = owner.rsplit('/').next().unwrap_or(&owner);
        match name.as_str() {
            "<init>" if simple_owner == "PotionEffect"
                && (descriptor.ends_with("II)V") || descriptor.ends_with("I)V")) => {
                let new_index = instructions[..index].iter().enumerate().rev()
                    .find_map(|(candidate_index, candidate)| {
                        if candidate.opcode != 0xbb {
                            return None;
                        }
                        let cp_index = u16::from_be_bytes([
                            *candidate.operands.first()?,
                            *candidate.operands.get(1)?,
                        ]);
                        class.class_name(cp_index)?.rsplit('/').next()
                            .is_some_and(|name| name == "PotionEffect")
                            .then_some(candidate_index)
                    })?;
                let matching_fields = (new_index + 1..index).filter_map(|candidate_index| {
                    let candidate = instructions.get(candidate_index)?;
                    if candidate.opcode != 0xb2 {
                        return None;
                    }
                    let (field_owner, field_name) = static_field_reference(class, candidate)?;
                    (field_owner.ends_with("/PotionInit") || field_owner.ends_with(".PotionInit"))
                        .then_some((candidate_index, field_name))
                }).filter(|(_, field)| effect_fields.contains(field))
                    .collect::<Vec<_>>();
                if matching_fields.len() != 1 {
                    return None;
                }
                let (field_index, effect_field) = matching_fields.into_iter().next()?;
                let values = instructions[field_index + 1..index].iter()
                    .filter_map(|candidate| int_constant(class, candidate))
                    .collect::<Vec<_>>();
                let expects_amplifier = descriptor.ends_with("II)V");
                if values.len() != if expects_amplifier { 2 } else { 1 } {
                    return None;
                }
                let duration_ticks = u32::try_from(values[0]).ok()
                    .filter(|value| (1..=72_000).contains(value))?;
                let amplifier = if expects_amplifier {
                    u32::try_from(values[1]).ok().filter(|value| *value <= 255)?
                } else {
                    0
                };
                effects.push(LegacyUseEffect {
                    effect_field,
                    duration_ticks,
                    amplifier,
                });
            }
            "addPotionEffect" | "func_70690_d" => {
                applied_effects += 1;
            }
            "shrink" | "func_190918_g" if descriptor.ends_with("(I)V") => {
                has_stack_mutation = true;
            }
            _ => return None,
        }
    }

    if applied_effects != effects.len() {
        return None;
    }
    let stack_consume_count =
        compiled_stack_consume_count(class, &[instructions.clone()]);
    if has_stack_mutation != stack_consume_count.is_some()
        || (effects.is_empty() && stack_consume_count.is_none()) {
        return None;
    }
    Some((effects, stack_consume_count, time_left_guard, use_tick_interval))
}

fn compiled_use_tick_plan(
    class: &ClassFile,
    method: &crate::bytecode::MemberInfo,
    effect_fields: &BTreeSet<String>,
) -> Option<LegacyUseTickPlan> {
    let (effects, consumes_item, time_left_guard, use_tick_interval) =
        compiled_direct_potion_use_callback(class, method, effect_fields, false, true)?;
    if consumes_item.is_some() || effects.is_empty() || time_left_guard.is_some() {
        return None;
    }
    let first = effects.first()?;
    Some(LegacyUseTickPlan {
        effect_field: first.effect_field.clone(),
        effect_duration_ticks: first.duration_ticks,
        effect_amplifier: first.amplifier,
        effects,
        // A recovered cadence uses elapsed legacy use ticks, matching the
        // source scanner's modulo-count behavior.
        interval_ticks: use_tick_interval,
    })
}

fn compiled_release_using_plan(
    class: &ClassFile,
    method: &crate::bytecode::MemberInfo,
    effect_fields: &BTreeSet<String>,
) -> Option<LegacyUseReleasePlan> {
    let (effects, consume_count, time_left_guard, use_tick_interval) =
        compiled_direct_potion_use_callback(class, method, effect_fields, true, false)?;
    if use_tick_interval.is_some() {
        return None;
    }
    if effects.is_empty() && consume_count.is_none() {
        return None;
    }
    let first = effects.first();
    Some(LegacyUseReleasePlan {
        effect_field: first.map(|effect| effect.effect_field.clone()),
        effect_duration_ticks: first.map(|effect| effect.duration_ticks).unwrap_or(0),
        effect_amplifier: first.map(|effect| effect.amplifier).unwrap_or(0),
        effects,
        consumes_item: consume_count.is_some(),
        consume_count: consume_count.unwrap_or(0),
        time_left_operator: time_left_guard.as_ref().map(|(operator, _)| operator.clone()),
        time_left_threshold: time_left_guard.map(|(_, threshold)| threshold),
    })
}

fn compiled_item_stack_mode_state(
    class: &ClassFile,
    bodies: &[Vec<crate::bytecode::Instruction>],
) -> (Option<String>, Option<bool>, Option<String>, i32, Option<(i32, bool)>, bool, bool, bool) {
    let mut boolean_writes = BTreeSet::<String>::new();
    let mut boolean_reads = BTreeSet::<String>::new();
    let mut integer_writes = BTreeSet::<String>::new();
    let mut integer_reads = BTreeSet::<String>::new();
    let mut integer_steps = BTreeMap::<String, i32>::new();
    let mut default_true = BTreeSet::<String>::new();
    let mut default_false = BTreeSet::<String>::new();
    let mut requires_sneaking = false;
    let mut requires_not_sneaking = false;
    let mut consumes_item = false;

    for instructions in bodies {
        for (index, instruction) in instructions.iter().enumerate() {
            let Some((_, name, _)) = compiled_item_member_ref(class, instruction) else { continue; };
            if matches!(name.as_str(), "func_70093_af" | "isSneaking" | "isShiftKeyDown") {
                // JVM IFEQ immediately following the boolean getter skips the action
                // when the player is not sneaking. IFNE commonly represents the
                // inverse condition (action only while not sneaking), so do not
                // classify it as a sneak requirement.
                if instructions.get(index + 1).is_some_and(|next| next.opcode == 0x99) {
                    requires_sneaking = true;
                } else if instructions.get(index + 1).is_some_and(|next| next.opcode == 0x9a) {
                    requires_not_sneaking = true;
                }
            }
            if matches!(name.as_str(), "func_190918_g" | "shrink") {
                consumes_item = true;
            }
            if matches!(name.as_str(), "func_74757_a" | "putBoolean" | "setBoolean") {
                if let Some(tag) = compiled_item_string_constant_before(class, instructions, index) {
                    boolean_writes.insert(tag.clone());
                    if instructions[..index].iter().rev().take(6).any(|candidate| candidate.opcode == 0x04) {
                        default_true.insert(tag.clone());
                    } else if instructions[..index].iter().rev().take(6).any(|candidate| candidate.opcode == 0x03) {
                        default_false.insert(tag.clone());
                    }
                }
            }
            if matches!(name.as_str(), "func_74767_n" | "getBoolean") {
                if let Some(tag) = compiled_item_string_constant_before(class, instructions, index) {
                    boolean_reads.insert(tag);
                }
            }
            if matches!(name.as_str(), "func_74768_a" | "putInt" | "putInteger" | "setInteger") {
                if let Some(tag) = compiled_item_string_constant_before(class, instructions, index) {
                    integer_writes.insert(tag.clone());
                    if let Some((math_index, math)) = instructions[..index].iter().enumerate().rev()
                        .find(|(_, candidate)| matches!(candidate.opcode, 0x60 | 0x64)) {
                        let amount = instructions[..math_index].iter().rev().take(5)
                            .find_map(|candidate| int_constant(class, candidate))
                            .filter(|value| (1..=64).contains(&value.abs()))
                            .map(|value| if math.opcode == 0x64 { -value.abs() } else { value.abs() });
                        if let Some(amount) = amount { integer_steps.insert(tag, amount); }
                    }
                }
            }
            if matches!(name.as_str(), "func_74762_e" | "getInteger" | "getInt") {
                if let Some(tag) = compiled_item_string_constant_before(class, instructions, index) {
                    integer_reads.insert(tag);
                }
            }
        }
    }
    let boolean_tag = boolean_writes.intersection(&boolean_reads).next().cloned();
    let integer_tag = integer_writes.intersection(&integer_reads).next().cloned();
    let boolean_default = boolean_tag.as_ref().and_then(|tag| {
        if default_true.contains(tag) { Some(true) }
        else if default_false.contains(tag) { Some(false) }
        else { None }
    });
    let integer_step = integer_tag.as_ref()
        .and_then(|tag| integer_steps.get(tag).copied()).unwrap_or(0);
    (boolean_tag, boolean_default, integer_tag, integer_step, None,
        requires_sneaking, requires_not_sneaking, consumes_item)
}



fn compiled_constructor_int_field_value(class: &ClassFile, field_name: &str) -> Option<u32> {
    let mut values = BTreeSet::new();
    for method in class.methods.iter().filter(|method| method.name == "<init>") {
        let Some(instructions) = method.code.as_ref()
            .and_then(|code| decode_instructions(&code.code).ok()) else { continue; };
        for (index, instruction) in instructions.iter().enumerate() {
            if instruction.opcode != 0xb5 || instruction.operands.len() < 2 { continue; }
            let cp_index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            let Some((_, name, _)) = class.member_reference(cp_index) else { continue; };
            if name != field_name { continue; }
            let Some(value) = index.checked_sub(1)
                .and_then(|previous| instructions.get(previous))
                .and_then(|previous| int_constant(class, previous))
                .and_then(|value| u32::try_from(value).ok())
                .filter(|value| (2..=64).contains(value)) else {
                    continue;
                };
            values.insert(value);
        }
    }
    (values.len() == 1).then(|| *values.first().unwrap())
}

fn compiled_integer_mode_update_plan(
    class: &ClassFile,
    registry_name: &str,
) -> Option<LegacyItemModeUpdatePlan> {
    compiled_method(class, &["modeUpdate"])?;
    let bodies = compiled_item_method_call_graph(class, &["modeUpdate"]);
    let mut reads = BTreeSet::<String>::new();
    let mut writes = BTreeSet::<String>::new();
    let mut incremented = BTreeSet::<String>::new();
    let mut bounded_compare = BTreeSet::<String>::new();
    let mut reset_state = BTreeSet::<String>::new();

    for instructions in &bodies {
        for (index, instruction) in instructions.iter().enumerate() {
            let Some((_, name, _)) = compiled_item_member_ref(class, instruction) else { continue; };
            if matches!(name.as_str(), "func_74762_e" | "getInteger" | "getInt") {
                if let Some(tag) = compiled_item_string_constant_before(class, instructions, index) {
                    reads.insert(tag.clone());
                    let compare_follows = instructions.iter().skip(index + 1).take(16)
                        .any(|candidate| matches!(candidate.opcode, 0xa2..=0xa4));
                    if compare_follows {
                        bounded_compare.insert(tag);
                    }
                }
            }
            if matches!(name.as_str(), "func_74768_a" | "putInt" | "putInteger" | "setInteger") {
                let Some(tag) = compiled_item_string_constant_before(class, instructions, index) else { continue; };
                writes.insert(tag.clone());
                if instructions[..index].iter().rev().take(12).any(|candidate| {
                    matches!(candidate.opcode, 0x60 | 0x64)
                }) {
                    incremented.insert(tag.clone());
                }
                if instructions[..index].iter().rev().take(8)
                    .any(|candidate| int_constant(class, candidate) == Some(0))
                {
                    reset_state.insert(tag);
                }
            }
        }
    }

    let states = incremented.intersection(&reads).cloned().collect::<Vec<_>>();
    if states.len() != 1 { return None; }
    let state_tag = states[0].clone();
    if !writes.contains(&state_tag) || !reset_state.contains(&state_tag) { return None; }

    let limits = bounded_compare.iter()
        .filter(|tag| *tag != &state_tag)
        .cloned()
        .collect::<Vec<_>>();
    if limits.len() != 1 { return None; }
    let limit_tag = limits[0].clone();
    let cycle_limit = compiled_constructor_int_field_value(class, &limit_tag)?;

    Some(LegacyItemModeUpdatePlan {
        registry_name: registry_name.rsplit(':').next().unwrap_or(registry_name).to_owned(),
        tag: state_tag,
        integer_mode: true,
        model_data_offset: 0,
        cycle_limit_tag: Some(limit_tag),
        cycle_limit: Some(cycle_limit),
        mode_tooltip_lines: Vec::new(),
        paired_item_registry_name: None,
        unpaired_tooltip_lines: Vec::new(),
        paired_tooltip_lines: Vec::new(),
    })
}

fn compiled_boolean_mode_update_plan(
    class: &ClassFile,
    registry_name: &str,
) -> Option<LegacyItemModeUpdatePlan> {
    // Only recover compiled modeUpdate callbacks when the callback itself
    // performs one unambiguous boolean toggle. Integer counters need a
    // separately recovered upper bound; otherwise the key could create an
    // unbounded selection or silently truncate a multi-state mode.
    compiled_method(class, &["modeUpdate"])?;
    let bodies = compiled_item_method_call_graph(class, &["modeUpdate"]);
    if let Some(integer_plan) = compiled_integer_mode_update_plan(class, registry_name) {
        return Some(integer_plan);
    }
    let (boolean_tag, _, integer_tag, _, _, _, _, _) =
        compiled_item_stack_mode_state(class, &bodies);
    if integer_tag.is_some() {
        return None;
    }
    let tag = boolean_tag?;
    Some(LegacyItemModeUpdatePlan {
        registry_name: registry_name.rsplit(':').next().unwrap_or(registry_name).to_owned(),
        tag,
        integer_mode: false,
        model_data_offset: 0,
        cycle_limit_tag: None,
        cycle_limit: None,
        mode_tooltip_lines: Vec::new(),
        paired_item_registry_name: None,
        unpaired_tooltip_lines: Vec::new(),
        paired_tooltip_lines: Vec::new(),
    })
}


fn compiled_state_tick_fallback_is_unconditional(
    bodies: &[Vec<Instruction>],
) -> bool {
    !bodies.is_empty() && bodies.iter().all(|instructions| {
        instructions.iter().all(|instruction| {
            !matches!(
                instruction.opcode,
                0x99..=0xa9 | 0xaa | 0xab | 0xc6 | 0xc7 | 0xc8 | 0xc9
            )
        })
    })
}

fn source_finish_returns_empty(body: &str) -> bool {
    let Ok(returns) = crate::parsing::regex_cache::cached_regex(r"(?is)\breturn\s+([^;]+)\s*;") else {
        return false;
    };
    let mut found_return = false;
    for capture in returns.captures_iter(body) {
        found_return = true;
        let Some(expression) = capture.get(1).map(|value| value.as_str().trim()) else {
            return false;
        };
        let Ok(empty_expression) = crate::parsing::regex_cache::cached_regex(
            r"(?is)^(?:null|ItemStack\s*\.\s*(?:EMPTY|field_190927_a)|ItemStack\s*\.\s*empty\s*\(\s*\))$"
        ) else {
            return false;
        };
        if !empty_expression.is_match(expression) {
            return false;
        }
    }
    found_return
}

fn compiled_finish_returns_empty(class: &ClassFile, method: &crate::bytecode::MemberInfo) -> bool {
    let Some(instructions) = method.code.as_ref()
        .and_then(|code| decode_instructions(&code.code).ok()) else {
            return false;
        };
    let mut found_return = false;
    for (index, instruction) in instructions.iter().enumerate() {
        if instruction.opcode != 0xb0 {
            continue;
        }
        found_return = true;
        let Some(value) = index.checked_sub(1).and_then(|previous| instructions.get(previous)) else {
            return false;
        };
        let returns_empty = match value.opcode {
            0x01 => true, // aconst_null; areturn
            0xb2 => static_field_reference(class, value).is_some_and(|(owner, field)| {
                owner.ends_with("ItemStack")
                    && matches!(field.as_str(), "EMPTY" | "field_190927_a")
            }),
            0xb8 if value.operands.len() >= 2 => class.member_reference(u16::from_be_bytes([
                value.operands[0], value.operands[1],
            ])).is_some_and(|(owner, name, descriptor)| {
                owner.ends_with("ItemStack") && name == "empty"
                    && descriptor.starts_with("()L")
            }),
            _ => false,
        };
        if !returns_empty {
            return false;
        }
    }
    found_return
}

fn compiled_held_plan_with_blocks(
    class: &ClassFile,
    registry_name: &str,
    class_name: &str,
    effect_fields: &BTreeSet<String>,
    blocks: &[crate::source::forge::common::blocks::source::BlockSource],
) -> Option<LegacyHeldItemPlan> {
    let held_method = compiled_method(class, &["heldTick"]);
    let held_sound = held_method.and_then(|method| compiled_sound_call(class, method));
    let interval = held_method.map(|method| compiled_interval(class, method)).unwrap_or(60);
    let held_state_tick = held_method.and_then(|method| compiled_inventory_tick_plan(class, method));

    let use_animation = compiled_method(
        class, &["getItemUseAction", "func_77661_b", "getUseAnimation"]
    ).and_then(|method| compiled_item_use_animation(class, method));
    let use_duration_ticks = compiled_method(
        class, &["getMaxItemUseDuration", "func_77626_a", "getUseDuration"]
    ).and_then(|method| compiled_item_use_duration(class, method));
    let can_continue_using = compiled_method(class, &["canContinueUsing"])
        .and_then(|method| compiled_item_continue_use_behavior(class, method));
    let compiled_use_tick = compiled_method(class, &["onUsingTick", "func_77630_a"])
        .and_then(|method| compiled_use_tick_plan(class, method, effect_fields));
    let mode_update = compiled_boolean_mode_update_plan(class, registry_name);
    let marked_block_action = compiled_marked_block_action_plan(class, registry_name, blocks);
    let compiled_release_using = compiled_method(class, &["onPlayerStoppedUsing", "func_77615_a"])
        .and_then(|method| compiled_release_using_plan(class, method, effect_fields));
    let entity_interaction = compiled_method(class, &["itemInteractionForEntity"])
        .and_then(|method| compiled_item_entity_interaction(class, method, effect_fields));
    let hit_entity = compiled_method(class, &["hitEntity", "func_77644_a"])
        .and_then(|method| compiled_item_hit_entity_interaction(class, method, effect_fields));
    let left_click_entity = compiled_method(class, &["onLeftClickEntity", "func_184609_a"])
        .and_then(|method| compiled_item_entity_interaction(class, method, effect_fields))
        .map(|interaction| LegacyLeftClickEntityPlan {
            cancels_attack: interaction.succeeds,
            target_effects: interaction.target_effects,
            player_effects: interaction.player_effects,
            consumes_item: interaction.consumes_item,
            consume_count: interaction.consume_count,
            damage_amount: interaction.damage_amount,
        });
    let use_method = compiled_method(class, &["func_77659_a", "onItemRightClick", "use"]);
    let use_helper_bodies = compiled_item_method_call_graph(class, &["func_77659_a", "onItemRightClick", "use"]);
    let use_starts_active_use = use_duration_ticks.is_some()
        && use_helper_bodies.iter().flatten().any(|instruction| {
            compiled_item_member_ref(class, instruction).is_some_and(|(_, name, _)| {
                matches!(name.as_str(), "func_184598_c" | "setActiveHand" | "startUsingItem")
            })
        });
    let use_requires_bar_hidden = compiled_requires_bar_hidden(class, &use_helper_bodies);
    let stack_uses_complex_cooldown =
        compiled_uses_complex_stack_cooldown(class, &use_helper_bodies, use_requires_bar_hidden);
    let stack_cooldown_millis =
        compiled_stack_cooldown_millis(class, &use_helper_bodies, use_requires_bar_hidden);
    let (use_toggle_boolean_tag, use_toggle_default_value, use_integer_mode_tag,
        use_integer_mode_step, use_integer_mode_wrap, mode_requires_sneaking,
        mode_requires_not_sneaking, helper_consumes_item) =
        compiled_item_stack_mode_state(class, &use_helper_bodies);
    let use_on_block = compiled_item_block_placement(class, blocks);
    let inventory_tick = compiled_method(class, &["onUpdate", "func_77663_a"])
        .and_then(|method| compiled_inventory_tick_plan(class, method))
        .or_else(|| {
            let update_helpers = compiled_item_method_call_graph(class, &["onUpdate", "func_77663_a"]);
            // This fallback has no interval, server-side, or activation-guard
            // reconstruction. Only use it when every reachable helper body
            // is straight-line bytecode; otherwise it could make a guarded
            // inventory mutation unconditional.
            if !compiled_state_tick_fallback_is_unconditional(&update_helpers) {
                return None;
            }
            let (boolean_tag, boolean_default, integer_tag, integer_step, integer_wrap, _, _, _) =
                compiled_item_stack_mode_state(class, &update_helpers);
            if boolean_tag.is_none() && integer_tag.is_none() { return None; }
            Some(LegacyInventoryTickPlan {
                boolean_tag,
                boolean_default,
                integer_tag,
                integer_step,
                integer_wrap,
                required_boolean_tag: None,
                required_boolean_value: None,
                interval_ticks: 1,
                requires_player: false,
            })
        });
    let use_sound = use_method.and_then(|method| compiled_sound_call(class, method))
        .or_else(|| use_helper_bodies.iter().find_map(|body| compiled_sound_call_instructions(class, body)));
    let finish_method = compiled_method(
        class, &["onItemUseFinish", "func_77654_b", "finishUsingItem"]
    );
    let finish_returns_empty = finish_method
        .is_some_and(|method| compiled_finish_returns_empty(class, method));
    let finish_helper_bodies = compiled_item_method_call_graph(
        class, &["onItemUseFinish", "func_77654_b", "finishUsingItem"]
    );
    let finish_direct_effects = finish_method.and_then(|method| {
        compiled_direct_potion_use_callback(class, method, effect_fields, false, false)
            .map(|(effects, _, _, _)| effects)
    }).unwrap_or_default();
    let finish_effects = if !finish_direct_effects.is_empty() {
        finish_direct_effects
    } else {
        let fallback_field = finish_helper_bodies.iter().flatten().find_map(|instruction| {
            let (owner, field) = static_field_reference(class, instruction)?;
            (owner.ends_with("/PotionInit") || owner.ends_with(".PotionInit"))
                .then_some(field)
                .filter(|field| effect_fields.contains(field))
        });
        let finish_ints = finish_helper_bodies.iter().flatten()
            .filter_map(|instruction| int_constant(class, instruction))
            .collect::<Vec<_>>();
        fallback_field.map(|effect_field| vec![LegacyUseEffect {
            effect_field,
            duration_ticks: finish_ints.iter().copied()
                .find(|value| (20..=72_000).contains(value))
                .unwrap_or(0).max(0) as u32,
            amplifier: finish_ints.iter().copied().rev()
                .find(|value| (0..=255).contains(value))
                .unwrap_or(0).max(0) as u32,
        }]).unwrap_or_default()
    };
    let finish_first_effect = finish_effects.first();
    let finish_effect_field = finish_first_effect.map(|effect| effect.effect_field.clone());
    let finish_effect_duration_ticks = finish_first_effect
        .map(|effect| effect.duration_ticks).unwrap_or(0);
    let finish_effect_amplifier = finish_first_effect
        .map(|effect| effect.amplifier).unwrap_or(0);
    let finish_stack_consume_count =
        compiled_stack_consume_count(class, &finish_helper_bodies);
    let finish_consumes_item = finish_helper_bodies.iter().flatten().any(|instruction| {
        compiled_item_member_ref(class, instruction).is_some_and(|(_, name, _)| {
            matches!(name.as_str(), "func_190918_g" | "shrink")
        })
    }) || finish_stack_consume_count.is_some();
    let finish_consume_count = finish_stack_consume_count.unwrap_or(1);
    let held_instructions = held_method.and_then(|method| method.code.as_ref())
        .and_then(|code| decode_instructions(&code.code).ok()).unwrap_or_default();
    let held_effect_field = held_instructions.iter().find_map(|instruction| {
        let (owner, field) = static_field_reference(class, instruction)?;
        (owner.ends_with("/MobEffects") || owner.ends_with(".MobEffects"))
            .then_some(field)
    });
    let held_effect_registry_id = held_effect_field.as_deref()
        .and_then(legacy_vanilla_effect_id).map(str::to_owned);
    let held_effect_tag = use_method.and_then(|writer| {
        class.methods.iter().find_map(|reader| compiled_boolean_tag(class, reader, writer))
    });
    let mut held_effect_duration_ticks = held_instructions.iter()
        .filter_map(|instruction| int_constant(class, instruction))
        .find(|value| (20..=12000).contains(value)).unwrap_or(0) as u32;
    if held_effect_registry_id.is_none() {
        held_effect_duration_ticks = 0;
    }
    let mut effect_field = None;
    let mut effect_duration_ticks = 0;
    let mut effect_amplifier = 0;
    for instruction in use_helper_bodies.iter().flatten() {
        if let Some((owner, name)) = static_field_reference(class, instruction) {
            if owner.ends_with("/PotionInit") || owner.ends_with(".PotionInit") {
                if effect_fields.contains(&name) { effect_field = Some(name); }
            }
        }
    }
    if effect_field.is_some() {
        let ints = use_helper_bodies.iter().flatten()
            .filter_map(|instruction| int_constant(class, instruction))
            .collect::<Vec<_>>();
        effect_duration_ticks = ints.iter().copied()
            .find(|value| (20..=12000).contains(value)).unwrap_or(0) as u32;
        effect_amplifier = ints.iter().copied()
            .filter(|value| (0..=9).contains(value)).last().unwrap_or(0) as u32;
    }
    let cooldown_ticks = if stack_cooldown_millis.is_some() {
        0
    } else {
        compiled_method(class, &["getCooldown"])
            .and_then(|method| method.code.as_ref().and_then(|code| decode_instructions(&code.code).ok())
                .and_then(|instructions| instructions.iter().rev().find_map(|instruction| int_constant(class, instruction))))
            .filter(|value| *value > 0)
            .map(|value| ((value as u32 + 49) / 50).min(72_000))
            .unwrap_or(0)
    };
    let mut warnings = Vec::new();
    if held_method.is_some() && held_sound.is_none() {
        warnings.push("Compiled IHeldTick implementation was found, but its heldTick SoundInit reference was not recovered.".to_owned());
    }
    let use_stack_consume_count = compiled_stack_consume_count(class, &use_helper_bodies);
    let use_consumes_item = helper_consumes_item || use_stack_consume_count.is_some();
    let use_consume_count = use_stack_consume_count.unwrap_or(1);
    let use_damage_amount = use_helper_bodies.iter().find_map(|instructions| {
        instructions.iter().enumerate().find_map(|(index, instruction)| {
            let called = compiled_item_member_ref(class, instruction).map(|(_, name, _)| name);
            if !called.as_deref().is_some_and(|name| {
                matches!(name, "damageItem" | "func_77972_a" | "attemptDamageItem")
            }) {
                return None;
            }
            instructions[..index].iter().rev().take(8)
                .find_map(|candidate| int_constant(class, candidate))
                .filter(|value| (1..=10_000).contains(value))
                .map(|value| value as u32)
        })
    }).unwrap_or(0);
    if held_method.is_none() && (
        use_sound.is_none() && effect_field.is_none() && held_effect_tag.is_none()
            && cooldown_ticks == 0 && !use_consumes_item && !mode_requires_sneaking
            && !mode_requires_not_sneaking && use_damage_amount == 0
            && use_on_block.is_none() && inventory_tick.is_none()
            && use_toggle_boolean_tag.is_none() && use_integer_mode_tag.is_none()
            && finish_effect_field.is_none() && !finish_consumes_item && !finish_returns_empty
            && use_animation.is_none() && use_duration_ticks.is_none()
            && !use_starts_active_use && !use_requires_bar_hidden
            && can_continue_using.is_none()
            && compiled_release_using.is_none()
            && compiled_use_tick.is_none()
            && entity_interaction.is_none()
            && hit_entity.is_none()
            && left_click_entity.is_none()
            && stack_cooldown_millis.is_none()
            && mode_update.is_none()
            && marked_block_action.is_none()
            && !stack_uses_complex_cooldown
    ) {
        return None;
    }
    Some(LegacyHeldItemPlan {
        registry_name: registry_name.to_owned(),
        source_class: class_name.to_owned(),
        held_sound_id: held_sound.as_ref().map(|sound| sound.0.clone()),
        held_sound_category: held_sound.as_ref().map(|sound| sound.1.clone()).unwrap_or_else(|| "PLAYERS".to_owned()),
        held_sound_volume: held_sound.as_ref().map(|sound| sound.2).unwrap_or(1.0),
        held_sound_pitch: held_sound.as_ref().map(|sound| sound.3).unwrap_or(1.0),
        held_interval_ticks: interval.max(1),
        held_requires_active_use: false,
        held_state_tick,
        use_sound_id: use_sound.as_ref().map(|sound| sound.0.clone()),
        use_sound_category: use_sound.as_ref().map(|sound| sound.1.clone()).unwrap_or_else(|| "PLAYERS".to_owned()),
        use_sound_volume: use_sound.as_ref().map(|sound| sound.2).unwrap_or(1.0),
        use_sound_pitch: use_sound.as_ref().map(|sound| sound.3).unwrap_or(1.0),
        use_animation,
        use_duration_ticks,
        use_starts_active_use,
        can_continue_using,
        release_using: compiled_release_using,
        use_tick: compiled_use_tick,
        cooldown_ticks,
        stack_cooldown_millis,
        stack_uses_complex_cooldown,
        stack_cooldown_mode: None,
        mode_update,
        marked_block_action,
        use_requires_bar_hidden,
        use_requires_sneaking: mode_requires_sneaking,
        use_requires_not_sneaking: mode_requires_not_sneaking,
        use_requires_main_hand: false,
        effect_field,
        effect_duration_ticks,
        effect_amplifier,
        held_effect_registry_id,
        held_effect_tag: held_effect_tag.clone(),
        held_effect_duration_ticks,
        held_effect_amplifier: 0,
        held_effect_interval_ticks: interval.max(1),
        held_effect_list: None,
        held_movement: None,
        use_toggle_boolean_tag: held_effect_tag,
        use_toggle_default_value: None,
        use_consumes_item,
        use_consume_count,
        use_damage_amount,
        use_integer_mode_tag,
        use_integer_mode_step,
        use_integer_mode_wrap,
        use_on_block,
        entity_interaction,
        hit_entity,
        left_click_entity,
        inventory_tick,
        finish_effects,
        finish_effect_field,
        finish_effect_duration_ticks,
        finish_effect_amplifier,
        finish_consumes_item,
        finish_returns_empty,
        finish_consume_count,
        warnings,
    })
}

fn compiled_held_plan(
    class: &ClassFile,
    registry_name: &str,
    class_name: &str,
    effect_fields: &BTreeSet<String>,
) -> Option<LegacyHeldItemPlan> {
    compiled_held_plan_with_blocks(class, registry_name, class_name, effect_fields, &[])
}

pub fn scan_legacy_held_items(
    roots: &[PathBuf],
    equipment: &[EquipmentSource],
    effect_fields: &BTreeSet<String>,
) -> Vec<LegacyHeldItemPlan> {
    scan_legacy_held_items_with_blocks(roots, equipment, effect_fields, &[])
}


fn source_class_superclass(source: &str) -> Option<String> {
    let source = crate::source::java::strip_java_comments(source);
    let class_pattern = crate::parsing::regex_cache::cached_regex(
        r"(?is)\bclass\s+[A-Za-z_$][A-Za-z0-9_$]*(?:\s*<[^{}]+>)?[^{}]*?\bextends\s+([A-Za-z_$][A-Za-z0-9_$.]*)"
    ).ok()?;
    class_pattern.captures(&source)
        .and_then(|capture| capture.get(1))
        .map(|value| value.as_str().rsplit('.').next().unwrap_or(value.as_str()).to_owned())
}

fn index_legacy_java_sources(roots: &[PathBuf]) -> HashMap<String, String> {
    let mut sources = HashMap::new();
    for root in roots {
        if !root.is_dir() { continue; }
        for entry in WalkDir::new(root).follow_links(false).into_iter().filter_map(Result::ok) {
            let path = entry.path();
            if !entry.file_type().is_file()
                || path.extension().and_then(|value| value.to_str()) != Some("java") {
                continue;
            }
            let Some(name) = path.file_stem().and_then(|value| value.to_str()) else {
                continue;
            };
            if let Ok(source) = fs::read_to_string(path) {
                sources.entry(name.to_owned()).or_insert(source);
            }
        }
    }
    sources
}

fn expand_legacy_source_hierarchy(
    source: &str,
    source_index: &HashMap<String, String>,
) -> String {
    let mut expanded = source.to_owned();
    let mut current = source.to_owned();
    let mut seen = BTreeSet::new();
    for _ in 0..8 {
        let Some(parent) = source_class_superclass(&current) else { break; };
        if !seen.insert(parent.clone()) { break; }
        let Some(parent_source) = source_index.get(&parent) else { break; };
        expanded.push_str("\n\n");
        expanded.push_str(parent_source);
        current = parent_source.clone();
    }
    expanded
}

fn resolve_offhand_item_registry_names(
    classes: &[String], equipment: &[EquipmentSource],
) -> Option<Vec<String>> {
    let mut resolved = Vec::new();
    for class_name in classes {
        let candidate = equipment.iter().find(|item| {
            item.element_type == "item"
                && item.class_name.rsplit(['.', '$']).next().unwrap_or(&item.class_name) == class_name
        })?;
        let registry_name = candidate.registry_name.rsplit(':').next()
            .unwrap_or(&candidate.registry_name).to_ascii_lowercase();
        if registry_name.is_empty() { return None; }
        resolved.push(registry_name);
    }
    resolved.sort();
    resolved.dedup();
    (resolved.len() == classes.len()).then_some(resolved)
}

fn source_item_mode_model_data_offset(roots: &[PathBuf], registry_name: &str) -> i32 {
    let (namespace, item_id) = registry_name.split_once(':').unwrap_or(("", registry_name));
    let wanted_file = format!("{}.json", item_id);
    for root in roots {
        for entry in WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if !entry.file_type().is_file() || !entry.file_name().to_string_lossy().eq_ignore_ascii_case(&wanted_file) { continue; }
            let path = entry.path();
            if path.parent().and_then(|p| p.file_name()).and_then(|v| v.to_str()) != Some("item")
                || path.parent().and_then(|p| p.parent()).and_then(|p| p.file_name()).and_then(|v| v.to_str()) != Some("models") {
                continue;
            }
            if !namespace.is_empty() && !path.components().any(|part| part.as_os_str().to_string_lossy().eq_ignore_ascii_case(namespace)) { continue; }
            let Ok(bytes) = fs::read(path) else { continue; };
            let Ok(model) = serde_json::from_slice::<serde_json::Value>(&bytes) else { continue; };
            let has_base_texture = model.get("textures").and_then(|v| v.get("layer0")).and_then(serde_json::Value::as_str).is_some();
            let has_legacy_overrides = model.get("overrides").and_then(serde_json::Value::as_array).is_some_and(|items| !items.is_empty());
            if !has_base_texture && has_legacy_overrides { return 1; }
            return 0;
        }
    }
    0
}
pub fn scan_legacy_held_items_with_blocks(
    roots: &[PathBuf],
    equipment: &[EquipmentSource],
    effect_fields: &BTreeSet<String>,
    blocks: &[crate::source::forge::common::blocks::source::BlockSource],
) -> Vec<LegacyHeldItemPlan> {
    let compiled = crate::discovery::compiled_registry::scan_compiled_registrations(roots).ok();
    let classes = compiled.as_ref().map(|index| class_index(&index.parsed_classes)).unwrap_or_default();
    let source_index = index_legacy_java_sources(roots);
    let mut found = BTreeMap::<String, LegacyHeldItemPlan>::new();

    for item in equipment.iter().filter(|source| source.element_type == "item" || source.element_type == "tool") {
        let is_tool = item.element_type == "tool";
        let inherited_source = expand_legacy_source_hierarchy(&item.source_text, &source_index);
        if let Some(mut plan) = source_held_plan_with_blocks(
            &item.registry_name, &item.class_name, &inherited_source, effect_fields, blocks
        ) {
            // Source may be partial or decompiler-backed; retain bytecode-recovered callbacks when available.
            if plan.marked_block_action.is_none() {
                if let Some(class) = classes.get(&item.class_name) {
                    plan.marked_block_action = compiled_marked_block_action_plan(
                        class, &item.registry_name, blocks
                    );
                    if !plan.stack_uses_complex_cooldown {
                        let bodies = compiled_item_method_call_graph(
                            class, &["func_77659_a", "onItemRightClick", "use"]
                        );
                        plan.stack_uses_complex_cooldown = compiled_uses_complex_stack_cooldown(
                            class, &bodies, plan.use_requires_bar_hidden
                        );
                    }
                }
            }
            // Tool-class weapons keep their own registration; only recovered mode/action key plans are attached.
            if is_tool && plan.mode_update.is_none() && plan.marked_block_action.is_none() { continue; }
            if let Some(mode) = plan.mode_update.as_mut() {
                mode.model_data_offset = source_item_mode_model_data_offset(roots, &item.registry_name);
                if mode.cycle_limit.is_none() {
                    mode.cycle_limit = mode.cycle_limit_tag.as_deref().and_then(|limit_tag| {
                        source_mode_cycle_limit(
                            roots, &item.class_name, &item.source_text, &item.registry_name, limit_tag
                        )
                    });
                }
            }
            if let Some(mode) = plan.stack_cooldown_mode.as_mut() {
                if !mode.offhand_item_classes.is_empty() {
                    let Some(names) = resolve_offhand_item_registry_names(&mode.offhand_item_classes, equipment)
                    else { continue; };
                    mode.offhand_item_registry_names = names;
                }
            }
            found.entry(item.registry_name.clone()).or_insert(plan);
            continue;
        }
        if is_tool { continue; }
        let Some(class) = classes.get(&item.class_name) else { continue };
        if let Some(mut plan) = compiled_held_plan_with_blocks(
            class, &item.registry_name, &item.class_name, effect_fields, blocks
        ) {
            if let Some(mode) = plan.mode_update.as_mut() {
                mode.model_data_offset = source_item_mode_model_data_offset(roots, &item.registry_name);
            }
            found.entry(item.registry_name.clone()).or_insert(plan);
        }
    }
    found.into_values().collect()
}

fn extract_block_body(source: &str, open_brace: usize) -> Option<&str> {
    let mut depth = 0usize;
    for (offset, ch) in source[open_brace..].char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return source.get(open_brace + 1..open_brace + offset);
                }
            }
            _ => {}
        }
    }
    None
}

fn compiled_effect_tick_plan(
    class: &ClassFile,
    projectile_classes: &BTreeMap<String, String>,
    effect_fields: &BTreeSet<String>,
) -> Option<LegacyEffectTickPlan> {
    for method in &class.methods {
        let Some(code) = method.code.as_ref() else { continue; };
        let Ok(instructions) = decode_instructions(&code.code) else { continue; };
        let mut effect_field = None;
        let mut projectile_effect_field = None;
        let mut projectile_class_name = None;
        let mut projectile_registry_name = None;
        let mut sound_id = None;
        let mut sound_category = None;
        let mut floats = Vec::new();
        let mut modulo_windows = Vec::<Vec<i32>>::new();
        let mut maximum_amplifier = None;
        let mut shoot_values = None;

        for (index, instruction) in instructions.iter().enumerate() {
            if let Some((owner, field)) = static_field_reference(class, instruction) {
                if (owner.ends_with("/PotionInit") || owner.ends_with(".PotionInit"))
                    && effect_fields.contains(&field) {
                    effect_field = Some(field);
                } else if owner.ends_with("/SoundInit") || owner.ends_with(".SoundInit") {
                    sound_id = Some(field.to_ascii_lowercase());
                } else if owner.ends_with("/SoundCategory") || owner.ends_with(".SoundCategory")
                    || owner.ends_with("/SoundSource") || owner.ends_with(".SoundSource") {
                    sound_category = Some(field);
                }
            }
            if instruction.opcode == 0xbb && instruction.operands.len() >= 2 {
                let cp_index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                if let Some(simple) = class.class_name(cp_index).map(simple_class_name) {
                    if let Some((name, id)) = projectile_classes.iter().find(|(name, _)| {
                        simple_class_name(name) == simple
                    }) {
                        projectile_class_name = Some((*name).clone());
                        projectile_registry_name = Some((*id).clone());
                        // The effect guarding this projectile is the last one referenced before it;
                        // a whole event method references many unrelated effects (Miasma comes after Unleashing).
                        projectile_effect_field = effect_field.clone();
                    }
                }
            }
            if let Some(value) = float_constant(class, instruction) {
                floats.push(value);
            }
            if instruction.opcode == 0x70 {
                let begin = index.saturating_sub(10);
                let constants = instructions[begin..index].iter()
                    .filter_map(|candidate| int_constant(class, candidate))
                    .filter(|value| (1..=12000).contains(value))
                    .collect::<Vec<_>>();
                if !constants.is_empty() {
                    modulo_windows.push(constants);
                }
            }
            if matches!(instruction.opcode, 0xb6 | 0xb7 | 0xb8 | 0xb9)
                && instruction.operands.len() >= 2 {
                let cp_index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                if let Some((_, called, _)) = class.member_reference(cp_index) {
                    if called == "min" {
                        maximum_amplifier = instructions[index.saturating_sub(8)..index].iter()
                            .rev().find_map(|candidate| int_constant(class, candidate))
                            .filter(|value| (1..=16).contains(value));
                    } else if called == "shootNoVel" {
                        let values = instructions[index.saturating_sub(12)..index].iter()
                            .filter_map(|candidate| float_constant(class, candidate))
                            .collect::<Vec<_>>();
                        if values.len() >= 3 {
                            shoot_values = Some(values[values.len()-3..].to_vec());
                        }
                    }
                }
            }
        }

        let (Some(effect_field), Some(projectile_class_name), Some(projectile_registry_name),
             Some(sound_id)) = (projectile_effect_field.or(effect_field), projectile_class_name, projectile_registry_name, sound_id)
        else { continue; };

        let mut refresh_interval = 0u32;
        let mut burst_interval_base = 21u32;
        let mut burst_interval_level_scale = 2u32;
        for constants in modulo_windows {
            if constants.len() == 1 {
                let candidate = constants[0] as u32;
                if (1..=12000).contains(&candidate) {
                    refresh_interval = candidate;
                }
            } else if constants.len() >= 2 {
                let first = constants[constants.len()-2].unsigned_abs();
                let second = constants[constants.len()-1].unsigned_abs();
                if first > 0 && second > 0 && first <= 12000 && second <= 12000 {
                    burst_interval_base = first.max(second);
                    burst_interval_level_scale = first.min(second);
                }
            }
        }

        let mut warnings = Vec::new();
        if refresh_interval == 0 {
            warnings.push("Compiled potion tick handler was found, but its periodic effect refresh interval could not be recovered.".to_owned());
        }
        if maximum_amplifier.is_none() {
            warnings.push("Compiled potion tick handler was found, but its maximum amplifier could not be recovered.".to_owned());
        }
        if shoot_values.is_none() {
            warnings.push("Compiled potion tick handler was found, but its projectile trajectory values could not be recovered.".to_owned());
        }
        if sound_category.is_none() {
            warnings.push("Compiled potion tick handler did not expose a recognized sound category; PLAYERS is used.".to_owned());
        }
        let Some(shoot_values) = shoot_values else { continue };
        if refresh_interval == 0 || maximum_amplifier.is_none() {
            continue;
        }
        let volume = floats.first().copied().unwrap_or(0.4);
        let pitch_base = floats.get(1).copied().unwrap_or(1.0);
        let pitch_variance = floats.get(2).copied().unwrap_or(0.0);
        return Some(LegacyEffectTickPlan {
            effect_field,
            refresh_interval_ticks: refresh_interval.max(1),
            maximum_amplifier: maximum_amplifier.unwrap_or(1) as u32,
            burst_interval_base,
            burst_interval_level_scale,
            projectile_registry_name,
            projectile_class_name,
            burst_sound_id: sound_id,
            burst_sound_category: sound_category.unwrap_or_else(|| "PLAYERS".to_owned()),
            burst_sound_volume: volume,
            burst_pitch_base: pitch_base,
            burst_pitch_variance: pitch_variance,
            burst_roll: shoot_values.get(0).copied().unwrap_or(0.0),
            burst_speed: shoot_values.get(1).copied().unwrap_or(2.0),
            burst_inaccuracy: shoot_values.get(2).copied().unwrap_or(0.0),
            warnings,
        });
    }
    None
}

/// Source-first Unleashing-style effect runtime recovery. The compiled pass
/// fills in behavior that cannot be read from Java source in a decompiled JAR.
pub fn scan_legacy_effect_tick_runtime_with_classes(
    roots: &[PathBuf],
    effect_fields: &BTreeSet<String>,
    projectile_classes: &BTreeMap<String, String>,
    class_files: &BTreeMap<String, PathBuf>,
) -> Vec<LegacyEffectTickPlan> {
    let mut plans = scan_legacy_effect_tick_runtime(roots, effect_fields, projectile_classes)
        .into_iter().map(|plan| (plan.effect_field.clone(), plan))
        .collect::<BTreeMap<_, _>>();
    for path in class_files.values() {
        let Ok(bytes) = fs::read(path) else { continue; };
        let Ok(class) = ClassFile::parse(&bytes) else { continue; };
        if let Some(plan) = compiled_effect_tick_plan(&class, projectile_classes, effect_fields) {
            plans.entry(plan.effect_field.clone()).or_insert(plan);
        }
    }
    plans.into_values().collect()
}

pub fn scan_legacy_effect_tick_runtime(
    roots: &[PathBuf],
    effect_fields: &BTreeSet<String>,
    projectile_classes: &BTreeMap<String, String>,
) -> Vec<LegacyEffectTickPlan> {
    let mut discovered = BTreeMap::<String, LegacyEffectTickPlan>::new();
    let sound_regex = crate::parsing::regex_cache::cached_regex(
        r"(?is)\bSoundInit\s*\.\s*([A-Z0-9_]+)\s*,\s*(?:SoundCategory|SoundSource)\s*\.\s*([A-Z0-9_]+)\s*,\s*(-?\d+(?:\.\d+)?)[fFdD]?\s*,\s*(-?\d+(?:\.\d+)?)[fFdD]?"
    ).unwrap();
    let pitch_regex = crate::parsing::regex_cache::cached_regex(
        r"(?is)(-?\d+(?:\.\d+)?)[fF]?\s*\+\s*[A-Za-z_$][A-Za-z0-9_$.]*\s*\.\s*nextFloat\s*\(\s*\)\s*\*\s*(-?\d+(?:\.\d+)?)[fF]?"
    ).unwrap();
    let refresh_regex = crate::parsing::regex_cache::cached_regex(
        r"(?is)(?:field_70173_aa|ticksExisted|tickCount)\s*%\s*(\d+)\s*==\s*0"
    ).unwrap();
    let burst_regex = crate::parsing::regex_cache::cached_regex(
        r"(?is)%\s*\(\s*(\d+)\s*-\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\*\s*(\d+)\s*\)"
    ).unwrap();
    let max_level_regex = crate::parsing::regex_cache::cached_regex(
        r"(?is)Math\s*\.\s*min\s*\([^,]+,\s*(\d+)\s*\)"
    ).unwrap();
    let shoot_regex = crate::parsing::regex_cache::cached_regex(
        r"(?is)\bshootNoVel\s*\([^)]*?,\s*(-?\d+(?:\.\d+)?)[fF]?\s*,\s*(-?\d+(?:\.\d+)?)[fF]?\s*,\s*(-?\d+(?:\.\d+)?)[fF]?\s*\)"
    ).unwrap();

    let mut files = Vec::<PathBuf>::new();
    for root in roots {
        if root.is_dir() {
            for entry in WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
                if entry.file_type().is_file()
                    && entry.path().extension().is_some_and(|ext| ext.to_string_lossy().eq_ignore_ascii_case("java"))
                {
                    files.push(entry.into_path());
                }
            }
        }
    }
    files.sort();
    files.dedup();

    for path in files {
        let Ok(raw) = fs::read_to_string(&path) else { continue };
        let source = crate::source::java::strip_java_comments(&raw);
        for field in effect_fields {
            let condition = crate::parsing::regex_cache::cached_regex(&format!(
                r"(?is)if\s*\([^{{}}]*\bPotionInit\s*\.\s*{}\s*\)[^{{}}]*\{{",
                regex::escape(field)
            )).unwrap();
            for capture in condition.captures_iter(&source) {
                let Some(matched) = capture.get(0) else { continue };
                let Some(open_brace) = source[matched.start()..matched.end()].rfind('{')
                    .map(|offset| matched.start() + offset) else { continue };
                let Some(body) = extract_block_body(&source, open_brace) else { continue };

                let projectile_class = projectile_classes.keys()
                    .find(|name| body.contains(&format!("new {name}(")))
                    .cloned();
                let Some(projectile_class_name) = projectile_class else { continue };
                let Some(projectile_registry_name) = projectile_classes.get(&projectile_class_name).cloned() else { continue };
                let Some(sound) = sound_regex.captures(body) else { continue };
                let Some(burst_interval) = burst_regex.captures(body) else { continue };
                let refresh_interval = refresh_regex.captures(body)
                    .and_then(|capture| capture.get(1))
                    .and_then(|value| value.as_str().parse::<u32>().ok())
                    .unwrap_or(0);
                let maximum_amplifier = max_level_regex.captures(body)
                    .and_then(|capture| capture.get(1))
                    .and_then(|value| value.as_str().parse::<u32>().ok())
                    .unwrap_or(0);
                let shoot = shoot_regex.captures(body);
                let mut warnings = Vec::new();
                if refresh_interval == 0 || maximum_amplifier == 0 || shoot.is_none() {
                    warnings.push("Some Unleashing scaling/trajectory values were not recovered completely from its living-tick handler.".to_owned());
                }
                let sound_id = sound.get(1).map(|value| value.as_str().to_ascii_lowercase()).unwrap_or_default();
                let sound_category = sound.get(2).map(|value| value.as_str().to_owned()).unwrap_or_else(|| "PLAYERS".to_owned());
                let sound_volume = sound.get(3).and_then(|value| value.as_str().parse().ok()).unwrap_or(0.4);
                let pitch_base = sound.get(4).and_then(|value| value.as_str().parse().ok()).unwrap_or(1.0);
                let (pitch_base, pitch_variance) = pitch_regex.captures(body).map(|capture| (
                    capture.get(1).and_then(|value| value.as_str().parse().ok()).unwrap_or(pitch_base),
                    capture.get(2).and_then(|value| value.as_str().parse().ok()).unwrap_or(0.0),
                )).unwrap_or((pitch_base, 0.0));
                let (roll, speed, inaccuracy) = shoot.map(|capture| (
                    capture.get(1).and_then(|value| value.as_str().parse::<f32>().ok()).unwrap_or(0.0),
                    capture.get(2).and_then(|value| value.as_str().parse::<f32>().ok()).unwrap_or(2.0),
                    capture.get(3).and_then(|value| value.as_str().parse::<f32>().ok()).unwrap_or(0.0),
                )).unwrap_or((0.0, 2.0, 0.0));
                let plan = LegacyEffectTickPlan {
                    effect_field: field.clone(),
                    refresh_interval_ticks: refresh_interval.max(1),
                    maximum_amplifier,
                    burst_interval_base: burst_interval.get(1).and_then(|value| value.as_str().parse().ok()).unwrap_or(21),
                    burst_interval_level_scale: burst_interval.get(2).and_then(|value| value.as_str().parse().ok()).unwrap_or(2),
                    projectile_registry_name,
                    projectile_class_name,
                    burst_sound_id: sound_id,
                    burst_sound_category: sound_category,
                    burst_sound_volume: sound_volume,
                    burst_pitch_base: pitch_base,
                    burst_pitch_variance: pitch_variance,
                    burst_roll: roll,
                    burst_speed: speed,
                    burst_inaccuracy: inaccuracy,
                    warnings,
                };
                discovered.entry(field.clone()).or_insert(plan);
            }
        }
    }

    discovered.into_values().collect()
}

fn java_field_name(raw: &str, prefix: &str) -> String {
    let mut out = prefix.to_owned();
    let mut separator = !prefix.is_empty();
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() {
            if separator && !out.ends_with('_') { out.push('_'); }
            out.push(ch.to_ascii_uppercase());
            separator = false;
        } else {
            separator = true;
        }
    }
    if out.ends_with('_') { out.pop(); }
    out
}

fn java_type_name(raw: &str) -> String {
    let mut out = String::new();
    let mut upper = true;
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() {
            if upper { out.push(ch.to_ascii_uppercase()); upper = false; }
            else { out.push(ch); }
        } else {
            upper = true;
        }
    }
    if out.is_empty() { "Unknown".to_owned() } else { out }
}

pub fn held_item_class_name(registry_name: &str) -> String {
    format!("HeldItem{}", java_type_name(registry_name))
}

pub fn sound_field_name(sound_id: &str) -> String {
    java_field_name(sound_id, "SND")
}

pub fn projectile_field_name(registry_name: &str) -> String {
    java_field_name(registry_name, "PROJECTILE")
}

pub fn generate_held_item_interface_java(package: &str) -> String {
    format!(r#"package {package}.item;

import net.minecraft.world.entity.player.Player;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.item.ItemStack;

/** Adapter for legacy items that run behavior while kept in a hand. */
public interface LegacyHeldItem {{
    default void startHolding(Player player, InteractionHand hand, ItemStack stack) {{}}
    default void heldTick(Player player, InteractionHand hand, ItemStack stack) {{}}
    default void stopHolding(Player player, InteractionHand hand, ItemStack stack) {{}}
}}
"#)
}

fn java_string(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
}

fn lore_line_state(line: &str) -> Option<bool> {
    let lower = line.to_ascii_lowercase();
    let words = lower.split(|ch: char| !ch.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty()).collect::<BTreeSet<_>>();
    let negative = words.iter().any(|word| matches!(
        *word, "inactive" | "deactivated" | "disabled" | "off" | "false"
            | "uncloaked" | "visible"
    )) || (words.contains("not") && words.iter().any(|word| matches!(
        *word, "active" | "activated" | "enabled" | "cloaking" | "cloaked"
            | "invisible" | "on"
    )));
    if negative { return Some(false); }
    let positive = words.iter().any(|word| matches!(
        *word, "active" | "activated" | "enabled" | "on" | "true"
            | "cloaked" | "invisible" | "hidden" | "stealth"
    )) || (words.len() == 1 && words.contains("cloaking"));
    positive.then_some(true)
}

fn dynamic_lore_state_pair(lore: &[String]) -> Option<(usize, usize)> {
    const TOPICS: &[&str] = &[
        "cloak", "cloaking", "cloaked", "invisibility", "invisible", "stealth",
    ];
    let states = lore.iter().enumerate()
        .filter_map(|(index, line)| lore_line_state(line).map(|state| (index, state, line.to_ascii_lowercase())))
        .collect::<Vec<_>>();
    for (active_index, active_state, active_line) in &states {
        if !*active_state { continue; }
        for (inactive_index, inactive_state, inactive_line) in &states {
            if *inactive_state || active_index == inactive_index { continue; }
            let shares_topic = TOPICS.iter().any(|topic| {
                active_line.contains(*topic) && inactive_line.contains(*topic)
            });
            if shares_topic {
                return Some((*active_index, *inactive_index));
            }
        }
    }
    None
}

pub fn generate_held_item_java(
    package: &str,
    class_name: &str,
    plan: &LegacyHeldItemPlan,
    lore: &[String],
) -> String {
    generate_held_item_java_with_projectile(package, class_name, plan, lore, None)
}

/// Generate a held-item wrapper without dropping an unambiguous single-projectile
/// launch discovered in the same legacy right-click method.
pub fn generate_held_item_java_with_projectile(
    package: &str,
    class_name: &str,
    plan: &LegacyHeldItemPlan,
    lore: &[String],
    projectile_use: Option<&LegacyHeldProjectileUse>,
) -> String {
    let dynamic_lore_tag = plan.use_toggle_boolean_tag.as_ref()
        .or(plan.held_effect_tag.as_ref())
        .or_else(|| plan.held_state_tick.as_ref().and_then(|tick| tick.boolean_tag.as_ref()));
    let mut imports = String::new();
    if plan.held_sound_id.is_some() || plan.use_sound_id.is_some() || projectile_use.is_some() {
        imports.push_str(&format!("import {package}.registry.ModEntities;\n"));
        if plan.held_sound_id.is_some() || plan.use_sound_id.is_some() {
            imports.push_str("import net.minecraft.sounds.SoundSource;\n");
        }
    }
    if let Some(projectile) = projectile_use {
        let classes = if projectile.variants.is_empty() {
            BTreeSet::from([projectile.generated_projectile_class.clone()])
        } else {
            projectile.variants.iter()
                .map(|variant| variant.generated_projectile_class.clone())
                .collect::<BTreeSet<_>>()
        };
        for class_name in classes {
            imports.push_str(&format!("import {package}.entity.{class_name};\n"));
        }
    }
    let uses_registered_effects = plan.effect_field.is_some()
        || plan.release_using.as_ref().is_some_and(|release| release.effect_field.is_some())
        || plan.use_tick.is_some()
        || plan.finish_effect_field.is_some()
        || !plan.finish_effects.is_empty()
        || plan.entity_interaction.as_ref().is_some_and(|interaction| {
            !interaction.target_effects.is_empty() || !interaction.player_effects.is_empty()
        })
        || plan.hit_entity.as_ref().is_some_and(|interaction| {
            !interaction.target_effects.is_empty() || !interaction.attacker_effects.is_empty()
        })
        || plan.left_click_entity.as_ref().is_some_and(|interaction| {
            !interaction.target_effects.is_empty() || !interaction.player_effects.is_empty()
        });
    if uses_registered_effects {
        imports.push_str(&format!("import {package}.registry.ModEffects;\n"));
    }
    if uses_registered_effects || plan.held_effect_registry_id.is_some() || plan.held_effect_list.is_some() {
        imports.push_str("import net.minecraft.world.effect.MobEffectInstance;\n");
    }
    if plan.held_effect_list.is_some() || plan.held_movement.is_some() {
        imports.push_str("import net.minecraft.world.phys.AABB;\n");
    }
    if plan.held_movement.is_some() {
        imports.push_str("import net.minecraft.world.phys.Vec3;\n");
    }
    if plan.held_effect_list.is_some() {
        imports.push_str("import net.minecraft.nbt.ListTag;\nimport net.minecraft.nbt.Tag;\n");
    }
    if plan.held_effect_registry_id.is_some() {
        imports.push_str("import net.minecraft.world.effect.MobEffects;\n");
    }
    if plan.use_on_block.is_some() {
        imports.push_str(&format!("import {package}.registry.ModBlocks;\n"));
        imports.push_str("import net.minecraft.core.BlockPos;\nimport net.minecraft.world.InteractionResult;\nimport net.minecraft.world.item.context.UseOnContext;\n");
    } else if plan.entity_interaction.is_some() {
        imports.push_str("import net.minecraft.world.InteractionResult;\n");
    }
    if plan.finish_effect_field.is_some() || plan.finish_consumes_item || plan.finish_returns_empty
        || plan.release_using.is_some() || plan.use_tick.is_some()
        || plan.entity_interaction.is_some()
        || plan.hit_entity.is_some() || plan.held_effect_list.is_some()
        || plan.left_click_entity.as_ref().is_some_and(|interaction| {
            !interaction.target_effects.is_empty() || interaction.damage_amount > 0
        })
        || plan.use_duration_ticks.is_some() || plan.use_damage_amount > 0
        || plan.use_on_block.as_ref().is_some_and(|placement| placement.damage_amount > 0)
        || plan.held_movement.is_some() {
        imports.push_str("import net.minecraft.world.entity.LivingEntity;\n");
    }
    if plan.left_click_entity.is_some() {
        imports.push_str("import net.minecraft.world.entity.Entity;\n");
    }
    if plan.left_click_entity.as_ref().is_some_and(|interaction| interaction.damage_amount > 0)
        || plan.hit_entity.as_ref().is_some_and(|interaction| interaction.damage_amount > 0) {
        imports.push_str("import net.minecraft.world.entity.EquipmentSlot;\n");
    }
    if plan.use_animation.is_some() {
        imports.push_str("import net.minecraft.world.item.UseAnim;\n");
    }
    if plan.inventory_tick.is_some() && plan.left_click_entity.is_none() {
        imports.push_str("import net.minecraft.world.entity.Entity;\n");
    }
    if dynamic_lore_tag.is_some() || plan.use_integer_mode_tag.is_some()
        || plan.inventory_tick.is_some() || plan.held_state_tick.is_some()
        || plan.held_effect_list.is_some()
        || plan.stack_cooldown_millis.is_some() || plan.stack_cooldown_mode.is_some()
        || plan.stack_uses_complex_cooldown
        || projectile_use.as_ref().is_some_and(|projectile| {
            projectile.mode_tag.is_some() || projectile.return_behavior.is_some()
                || projectile.variants.iter().any(|variant| variant.return_behavior.is_some())
        }) {
        imports.push_str("import net.minecraft.core.component.DataComponents;\nimport net.minecraft.nbt.CompoundTag;\nimport net.minecraft.world.item.component.CustomData;\nimport net.minecraft.world.item.component.CustomModelData;\n");
    }
    if !lore.is_empty() || plan.use_integer_mode_tag.is_some()
        || plan.inventory_tick.as_ref().is_some_and(|tick| tick.integer_tag.is_some())
        || plan.held_state_tick.as_ref().is_some_and(|tick| tick.integer_tag.is_some()) {
        imports.push_str("import java.util.List;\nimport net.minecraft.ChatFormatting;\nimport net.minecraft.network.chat.Component;\nimport net.minecraft.world.item.TooltipFlag;\n");
    }
    let stack_cooldown_methods = if plan.stack_uses_complex_cooldown {
        r#"
    @Override
    public boolean isBarVisible(ItemStack stack) {
        CompoundTag cooldownData = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
        long elapsed = Math.max(0L, System.currentTimeMillis() - cooldownData.getLong("lastUse"));
        int cooldown = cooldownData.getInt("ComplexCooldown");
        return cooldown > 0 && elapsed <= cooldown;
    }

    @Override
    public int getBarWidth(ItemStack stack) {
        CompoundTag cooldownData = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
        long elapsed = Math.max(0L, System.currentTimeMillis() - cooldownData.getLong("lastUse"));
        int cooldown = cooldownData.getInt("ComplexCooldown");
        if (cooldown <= 0 || elapsed > cooldown) return 0;
        return (int) Math.max(0L, Math.min(13L,
            Math.round(13.0D * (double) elapsed / (double) cooldown)));
    }
"#
        .to_owned()
    } else if plan.stack_cooldown_mode.is_some() {
        r#"
    @Override
    public boolean isBarVisible(ItemStack stack) {
        CompoundTag cooldownData = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
        long lastUse = cooldownData.getLong("lastUse");
        int cooldown = cooldownData.getInt("CooldownDuration");
        long elapsed = System.currentTimeMillis() - lastUse;
        return cooldown > 0 && elapsed <= cooldown;
    }

    @Override
    public int getBarWidth(ItemStack stack) {
        CompoundTag cooldownData = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
        long lastUse = cooldownData.getLong("lastUse");
        int cooldown = cooldownData.getInt("CooldownDuration");
        if (cooldown <= 0) return 0;
        long elapsed = System.currentTimeMillis() - lastUse;
        if (elapsed > cooldown) return 0;
        return (int) Math.max(0L, Math.min(13L,
            Math.round(13.0D * (double) elapsed / (double) cooldown)));
    }
"#
        .to_owned()
    } else {
        plan.stack_cooldown_millis.map(|cooldown| format!(r#"
    @Override
    public boolean isBarVisible(ItemStack stack) {{
        long lastUse = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY)
            .copyTag().getLong("lastUse");
        return System.currentTimeMillis() - lastUse <= {cooldown}L;
    }}

    @Override
    public int getBarWidth(ItemStack stack) {{
        long lastUse = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY)
            .copyTag().getLong("lastUse");
        long elapsed = System.currentTimeMillis() - lastUse;
        if (elapsed > {cooldown}L) return 0;
        return (int) Math.max(0L, Math.min(13L,
            Math.round(13.0D * (double) elapsed / {cooldown}.0D)));
    }}
"#, cooldown=cooldown)).unwrap_or_default()
    };

    let held_effect_call = plan.held_effect_registry_id.as_ref()
        .filter(|_| plan.held_effect_duration_ticks > 0).map(|effect_id| {
            let effect = match effect_id.as_str() {
                "minecraft:invisibility" => "INVISIBILITY",
                _ => "INVISIBILITY",
            };
            let guard = plan.held_effect_tag.as_ref().map(|tag| format!(
                "stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag().getBoolean({})",
                java_string(tag)
            )).unwrap_or_else(|| "true".to_owned());
            format!(
                "        if (player.tickCount % {interval} == 0 && ({guard})) player.addEffect(new MobEffectInstance(MobEffects.{effect}, {duration}, {amplifier}));\n",
                interval=plan.held_effect_interval_ticks.max(1),
                duration=plan.held_effect_duration_ticks,
                amplifier=plan.held_effect_amplifier
            )
        }).unwrap_or_default();

    let held_effect_list_call = plan.held_effect_list.as_ref().map(|effect_list| format!(r#"
        if (player.tickCount % {interval} == 0 && hand == InteractionHand.OFF_HAND) {{
            CompoundTag beaconData = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
            ListTag storedEffects = beaconData.getList({tag}, Tag.TAG_COMPOUND);
            if (!storedEffects.isEmpty()) {{
                AABB effectArea = player.getBoundingBox().inflate({radius}D, {radius}D, {radius}D);
                for (LivingEntity affected : player.level().getEntitiesOfClass(LivingEntity.class, effectArea)) {{
                    for (int index = 0; index < storedEffects.size(); index++) {{
                        MobEffectInstance stored = MobEffectInstance.load(storedEffects.getCompound(index));
                        if (stored != null) {{
                            affected.addEffect(new MobEffectInstance(
                                stored.getEffect(), {duration}, stored.getAmplifier(),
                                stored.isAmbient(), stored.isVisible(), stored.showIcon()
                            ));
                        }}
                    }}
                }}
            }}
        }}
"#,
        interval=effect_list.interval_ticks.max(1),
        tag=java_string(&effect_list.tag),
        radius=effect_list.radius,
        duration=effect_list.duration_ticks
    )).unwrap_or_default();

    let held_state_call = plan.held_state_tick.as_ref().map(|tick| {
        let mut actions = String::new();
        if let Some(tag) = tick.boolean_tag.as_deref() {
            actions.push_str(&format!(
                "            boolean heldEnabled = heldState.contains({tag}) ? !heldState.getBoolean({tag}) : {default_value};\n            heldState.putBoolean({tag}, heldEnabled);\n            stack.set(DataComponents.CUSTOM_MODEL_DATA, new CustomModelData(heldEnabled ? 1 : 0));\n",
                tag=java_string(tag),
                default_value=if tick.boolean_default.unwrap_or(true) { "true" } else { "false" }
            ));
        }
        if let Some(tag) = tick.integer_tag.as_deref() {
            let wrap = tick.integer_wrap.map(|(bound, inclusive)| {
                let upper = if inclusive { bound.saturating_sub(1) } else { bound };
                format!(
                    "            if (heldValue {} {}) heldValue = 0;\n            if (heldValue < 0) heldValue = {};\n",
                    if inclusive { ">=" } else { ">" }, bound, upper
                )
            }).unwrap_or_default();
            actions.push_str(&format!(
                "            int heldValue = heldState.getInt({tag}) + ({step});\n{wrap}            heldState.putInt({tag}, heldValue);\n            stack.set(DataComponents.CUSTOM_MODEL_DATA, new CustomModelData(heldValue));\n",
                tag=java_string(tag), step=tick.integer_step, wrap=wrap
            ));
        }
        let state_actions = if let Some(tag) = tick.required_boolean_tag.as_deref() {
            let condition = if tick.required_boolean_value.unwrap_or(false) {
                format!("heldState.getBoolean({})", java_string(tag))
            } else {
                format!("!heldState.getBoolean({})", java_string(tag))
            };
            format!("            if ({condition}) {{\n{actions}            }}\n")
        } else {
            actions
        };
        format!(
            "        if (player.tickCount % {interval} == 0) {{\n            CompoundTag heldState = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();\n{state_actions}            stack.set(DataComponents.CUSTOM_DATA, CustomData.of(heldState));\n        }}\n",
            interval=tick.interval_ticks.max(1),
            state_actions=state_actions
        )
    }).unwrap_or_default();

    let held_method = if plan.held_sound_id.is_some() || !held_effect_call.is_empty()
        || !held_effect_list_call.is_empty() || plan.held_movement.is_some()
        || plan.held_state_tick.is_some() || plan.held_requires_active_use {
        let active_use_guard = if plan.held_requires_active_use {
            "        if (!player.isUsingItem() || player.getUseItem() != stack) return;\n"
        } else {
            ""
        };
        let sound_tick_source = if plan.held_requires_active_use {
            "player.getTicksUsingItem()"
        } else {
            "player.tickCount"
        };

        let movement_call = plan.held_movement.as_ref().map(|movement| format!(r#"
        if (player.tickCount % {cadence} == 0) {{
            AABB movementBounds = player.getBoundingBox().inflate({radius_x}D, {radius_y}D, {radius_z}D);
            for (LivingEntity nearby : player.level().getEntitiesOfClass(LivingEntity.class,
                    movementBounds, entity -> entity != player)) {{
                if (!nearby.getUUID().equals(player.getUUID())) {{
                    nearby.push(Math.signum(player.getX() - nearby.getX()) * -{push_horizontal}D,
                        {push_vertical}D,
                        Math.signum(player.getZ() - nearby.getZ()) * -{push_horizontal}D);
                    nearby.hurtMarked = true;
                }}
            }}
        }}
        double maxSpeed = player.isSprinting() ? {sprint_max_speed}D
            : player.isShiftKeyDown() ? {sneak_max_speed}D : {base_max_speed}D;
        Vec3 movement = player.getDeltaMovement();
        if (movement.x > -maxSpeed && movement.x < maxSpeed
                && movement.z > -maxSpeed && movement.z < maxSpeed) {{
            player.setDeltaMovement(movement.x * {horizontal_acceleration}D,
                movement.y * {vertical_acceleration}D,
                movement.z * {horizontal_acceleration}D);
            player.hurtMarked = true;
        }}
"#,
            cadence=movement.interval_ticks.max(1),
            radius_x=movement.radius_x, radius_y=movement.radius_y, radius_z=movement.radius_z,
            push_horizontal=movement.push_horizontal, push_vertical=movement.push_vertical,
            base_max_speed=movement.base_max_speed, sprint_max_speed=movement.sprint_max_speed,
            sneak_max_speed=movement.sneak_max_speed,
            horizontal_acceleration=movement.horizontal_acceleration,
            vertical_acceleration=movement.vertical_acceleration
        )).unwrap_or_default();
        let sound_call = plan.held_sound_id.as_ref().map(|sound| format!(r#"
        if ({tick_source} % {interval} == 0) {{
            player.level().playSound(null, player.blockPosition(), ModEntities.{sound}.get(),
                SoundSource.{category}, {volume}F, {pitch}F);
        }}
"#,
            tick_source=sound_tick_source,
            interval=plan.held_interval_ticks.max(1),
            sound=sound_field_name(sound),
            category=plan.held_sound_category,
            volume=plan.held_sound_volume,
            pitch=plan.held_sound_pitch
        )).unwrap_or_default();
        format!(r#"
    @Override
    public void heldTick(Player player, InteractionHand hand, ItemStack stack) {{
        if (player.level().isClientSide()) return;
{active_use_guard}{sound_call}{movement_call}{held_effect_call}{held_effect_list_call}{held_state_call}    }}
"#,
            active_use_guard=active_use_guard,
            sound_call=sound_call,
            movement_call=movement_call,
            held_effect_call=held_effect_call,
            held_effect_list_call=held_effect_list_call,
            held_state_call=held_state_call
        )
    } else { String::new() };


    let has_use = plan.use_sound_id.is_some() || plan.effect_field.is_some()
        || plan.use_starts_active_use || plan.cooldown_ticks > 0 || plan.stack_cooldown_millis.is_some()
        || plan.stack_cooldown_mode.is_some() || plan.stack_uses_complex_cooldown
        || plan.use_requires_bar_hidden
        || plan.use_requires_sneaking || plan.use_requires_not_sneaking || plan.use_requires_main_hand
        || plan.use_toggle_boolean_tag.is_some() || plan.use_consumes_item
        || plan.use_damage_amount > 0 || plan.use_integer_mode_tag.is_some()
        || projectile_use.is_some();
    let use_method = if has_use {
        let mut activation_guard = String::new();
        if plan.use_requires_sneaking {
            activation_guard.push_str(" && player.isShiftKeyDown()");
        }
        if plan.use_requires_not_sneaking {
            activation_guard.push_str(" && !player.isShiftKeyDown()");
        }
        if plan.use_requires_main_hand {
            activation_guard.push_str(" && hand == InteractionHand.MAIN_HAND");
        }
        if plan.use_requires_bar_hidden {
            activation_guard.push_str(" && !this.isBarVisible(stack)");
        }
        let sound_call = plan.use_sound_id.as_ref().map(|sound| format!(
            "            level.playSound(null, player.blockPosition(), ModEntities.{}.get(), SoundSource.{}, {}F, {}F);\n",
            sound_field_name(sound), plan.use_sound_category, plan.use_sound_volume, plan.use_sound_pitch
        )).unwrap_or_default();
        let effect_call = plan.effect_field.as_ref().filter(|_| plan.effect_duration_ticks > 0).map(|field| format!(
            "            player.addEffect(new MobEffectInstance(ModEffects.{}, {}, {}));\n",
            java_field_name(field, "EFFECT"), plan.effect_duration_ticks, plan.effect_amplifier
        )).unwrap_or_default();
        let projectile_use_call = projectile_use.map(|projectile| {
            let launch_body = |projectile_class: &str, projectile_id: &str,
                               shot_count: u32, pitch_offset: f32,
                               velocity: f32, inaccuracy: f32, upgraded: bool,
                               stack_integer_updates: &[(String, i32)],
                               returning: Option<&LegacyHeldProjectileReturn>| {
                let projectile_field = projectile_field_name(projectile_id);
                let mut code = String::new();
                if let Some(returning) = returning {
                    code.push_str(&format!(
                        "                    CompoundTag returnData = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();\n                    if (!returnData.contains({tag})) returnData.putInt({tag}, 0);\n                    if (returnData.getInt({tag}) != 0) return InteractionResultHolder.fail(stack);\n                    returnData.putInt({tag}, 1);\n                    returnData.putString(\"modport_return_id\", java.util.UUID.randomUUID().toString());\n                    stack.set(DataComponents.CUSTOM_DATA, CustomData.of(returnData));\n                    stack.set(DataComponents.CUSTOM_MODEL_DATA, new CustomModelData(1));\n",
                        tag=java_string(&returning.item_lock_tag)
                    ));
                }
                if !stack_integer_updates.is_empty() {
                    code.push_str("                    CompoundTag launchData = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();\n");
                    for (tag, value) in stack_integer_updates {
                        code.push_str(&format!(
                            "                    launchData.putInt({}, {});\n",
                            java_string(tag), value
                        ));
                    }
                    code.push_str("                    stack.set(DataComponents.CUSTOM_DATA, CustomData.of(launchData));\n");
                }
                let upgrade_setup = if upgraded { "                        projectile.setUpgraded();\n" } else { "" };
                code.push_str(&format!(
                    "                    for (int shotIndex = 0; shotIndex < {shot_count}; shotIndex++) {{\n                        {projectile_class} projectile = new {projectile_class}(\n                            ModEntities.{projectile_field}.get(), player, level\n                        );\n{upgrade_setup}{return_setup}                        projectile.shootFromRotation(\n                            player, player.getXRot(), player.getYRot(), {pitch_offset}F, {velocity}F, {inaccuracy}F\n                        );\n                        projectile.setDeltaMovement(projectile.getDeltaMovement().add(player.getDeltaMovement()));\n                        projectile.hasImpulse = true;\n                        level.addFreshEntity(projectile);\n                    }}\n",
                    shot_count=shot_count.max(1),
                    projectile_class=projectile_class,
                    projectile_field=projectile_field,
                    upgrade_setup=upgrade_setup,
                    return_setup=returning.map(|returning| {
                        let essence = returning.essence_tag.as_deref().map(|tag| format!(
                            "                        projectile.setEssence(stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag().getInt({}));\n",
                            java_string(tag)
                        )).unwrap_or_default();
                        format!(
                            "                        projectile.setReturnItem({});\n                        projectile.setReturnStackId(stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag().getString(\"modport_return_id\"));\n{}",
                            java_string(&returning.return_item_id), essence
                        )
                    }).unwrap_or_default(),
                    pitch_offset=format!("{:?}", pitch_offset),
                    velocity=format!("{:?}", velocity),
                    inaccuracy=format!("{:?}", inaccuracy),
                ));
                code
            };
            if let Some(tag) = projectile.mode_tag.as_deref()
                .filter(|_| !projectile.variants.is_empty()) {
                let uses_relational_conditions = projectile.variants.iter()
                    .any(|variant| variant.mode_operator != "==");
                if uses_relational_conditions {
                    let branches = projectile.variants.iter().enumerate().map(|(index, variant)| {
                        let operator = match variant.mode_operator.as_str() {
                            "==" | "!=" | ">=" | ">" | "<=" | "<" => variant.mode_operator.as_str(),
                            _ => "==",
                        };
                        let keyword = if index == 0 { "if" } else { "else if" };
                        let launch = launch_body(
                            &variant.generated_projectile_class,
                            &variant.projectile_registry_name,
                            variant.shot_count,
                            variant.pitch_offset,
                            variant.velocity,
                            variant.inaccuracy,
                            variant.upgraded,
                            &variant.stack_integer_updates,
                            variant.return_behavior.as_ref()
                        );
                        format!(
                            "            {keyword} (projectileModeData.getInt({tag}) {operator} {value}) {{\n{launch}            }}\n",
                            tag=java_string(tag), value=variant.mode_value, launch=launch
                        )
                    }).collect::<String>();
                    format!(
                        "            CompoundTag projectileModeData = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();\n{branches}",
                        branches=branches
                    )
                } else {
                    let cases = projectile.variants.iter().map(|variant| {
                        format!(
                            "                case {} -> {{\n{}                }}\n",
                            variant.mode_value,
                            launch_body(
                                &variant.generated_projectile_class,
                                &variant.projectile_registry_name,
                                variant.shot_count,
                                variant.pitch_offset,
                                variant.velocity,
                                variant.inaccuracy,
                                variant.upgraded,
                                &variant.stack_integer_updates,
                                variant.return_behavior.as_ref()
                            )
                        )
                    }).collect::<String>();
                    format!(
                        "            CompoundTag projectileModeData = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();\n            switch (projectileModeData.getInt({})) {{\n{}                default -> {{}}\n            }}\n",
                        java_string(tag), cases
                    )
                }
            } else {
                launch_body(
                    &projectile.generated_projectile_class,
                    &projectile.projectile_registry_name,
                    projectile.shot_count,
                    projectile.pitch_offset,
                    projectile.velocity,
                    projectile.inaccuracy,
                    false,
                    &[],
                    projectile.return_behavior.as_ref()
                ).replace("                    for (", "            for (")
                    .replace("                        ", "                ")
            }
        }).unwrap_or_default();
        let has_custom_state = plan.use_toggle_boolean_tag.is_some()
            || plan.use_integer_mode_tag.is_some()
            || plan.stack_cooldown_millis.is_some()
            || plan.stack_cooldown_mode.is_some();
        let mut use_state_call = if has_custom_state {
            "            CompoundTag customData = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();\n".to_owned()
        } else { String::new() };
        if let Some(tag) = plan.use_toggle_boolean_tag.as_deref() {
            use_state_call.push_str(&format!(
                "            boolean enabled = customData.contains({tag}) ? !customData.getBoolean({tag}) : {default_value};\n            customData.putBoolean({tag}, enabled);\n            stack.set(DataComponents.CUSTOM_MODEL_DATA, new CustomModelData(enabled ? 1 : 0));\n",
                tag=java_string(tag),
                default_value=if plan.use_toggle_default_value.unwrap_or(true) { "true" } else { "false" }
            ));
        }
        if let Some(tag) = plan.use_integer_mode_tag.as_deref() {
            let wrap = plan.use_integer_mode_wrap.map(|(bound, inclusive)| {
                let upper = if inclusive { bound.saturating_sub(1) } else { bound };
                format!(
                    "            if (modeValue {} {}) modeValue = 0;\n            if (modeValue < 0) modeValue = {};\n",
                    if inclusive { ">=" } else { ">" }, bound, upper
                )
            }).unwrap_or_default();
            use_state_call.push_str(&format!(
                "            int modeValue = customData.getInt({tag}) + ({step});\n{wrap}            customData.putInt({tag}, modeValue);\n            stack.set(DataComponents.CUSTOM_MODEL_DATA, new CustomModelData(modeValue));\n",
                tag=java_string(tag), step=plan.use_integer_mode_step, wrap=wrap
            ));
        }
        if let Some(mode) = plan.stack_cooldown_mode.as_ref() {
            if !mode.offhand_item_registry_names.is_empty() {
                let offhand_ids = mode.offhand_item_registry_names.iter()
                    .map(|id| java_string(id))
                    .collect::<Vec<_>>().join(", ");
                use_state_call.push_str(&format!(
                    "            customData.putInt(\"CooldownDuration\", java.util.Set.of({offhand_ids}).contains(net.minecraft.core.registries.BuiltInRegistries.ITEM.getKey(player.getOffhandItem().getItem()).getPath()) ? {} : {});\n",
                    mode.equals_millis, mode.otherwise_millis
                ));
            } else {
                use_state_call.push_str(&format!(
                    "            customData.putInt(\"CooldownDuration\", customData.getInt({}) == {} ? {} : {});\n",
                    java_string(&mode.tag), mode.compare_value, mode.equals_millis, mode.otherwise_millis
                ));
            }
        }
        if plan.stack_cooldown_millis.is_some() || plan.stack_cooldown_mode.is_some() {
            use_state_call.push_str(
                "            customData.putLong(\"lastUse\", System.currentTimeMillis());\n"
            );
        }
        if has_custom_state {
            use_state_call.push_str("            stack.set(DataComponents.CUSTOM_DATA, CustomData.of(customData));\n");
        }
        let consume_call = if plan.use_consumes_item {
            format!("                stack.shrink({});\n", plan.use_consume_count)
        } else { String::new() };
        let damage_call = if plan.use_damage_amount > 0 {
            format!(
                "                stack.hurtAndBreak({}, player, LivingEntity.getSlotForHand(hand));\n",
                plan.use_damage_amount
            )
        } else { String::new() };
        let start_use_call = if plan.use_starts_active_use {
            "        player.startUsingItem(hand);\n"
        } else { "" };
        let cooldown_guard = if plan.stack_cooldown_millis.is_some() || plan.stack_cooldown_mode.is_some() {
            ""
        } else {
            "player.getCooldowns().isOnCooldown(this) || "
        };
        let cooldown_call = if plan.stack_cooldown_millis.is_some() || plan.stack_cooldown_mode.is_some() {
            String::new()
        } else {
            format!("        player.getCooldowns().addCooldown(this, {});\n", plan.cooldown_ticks)
        };
        format!(r#"
    @Override
    public InteractionResultHolder<ItemStack> use(Level level, Player player, InteractionHand hand) {{
        ItemStack stack = player.getItemInHand(hand);
        if ({cooldown_guard}!(true{activation_guard})) {{
            return InteractionResultHolder.pass(stack);
        }}
{cooldown_call}{start_use_call}        if (!level.isClientSide()) {{
{use_state_call}{sound_call}{effect_call}{projectile_use_call}{damage_call}{consume_call}        }}
        return InteractionResultHolder.sidedSuccess(stack, level.isClientSide());
    }}
"#, cooldown_guard=cooldown_guard, cooldown_call=cooldown_call,
        activation_guard=activation_guard, start_use_call=start_use_call,
        use_state_call=use_state_call, sound_call=sound_call, effect_call=effect_call,
        projectile_use_call=projectile_use_call,
        damage_call=damage_call, consume_call=consume_call)
    } else { String::new() };

    let use_on_block_method = plan.use_on_block.as_ref().map(|placement| {
        let block_id = placement.block_registry_name.rsplit(':').next()
            .unwrap_or(&placement.block_registry_name);
        let block_field = java_field_name(block_id, "BLOCK");
        let target = if placement.place_adjacent_to_clicked_face {
            "context.getClickedPos().relative(context.getClickedFace())"
        } else {
            "context.getClickedPos()"
        };
        let air_guard = if placement.require_air {
            "if (!level.isEmptyBlock(target)) return InteractionResult.PASS;\n"
        } else { "" };
        let sneak_guard = if placement.requires_sneaking {
            "if (player == null || !player.isShiftKeyDown()) return InteractionResult.PASS;\n"
        } else if placement.requires_not_sneaking {
            "if (player == null || player.isShiftKeyDown()) return InteractionResult.PASS;\n"
        } else { "" };
        let consume = if placement.consumes_item {
            format!("            stack.shrink({});\n", placement.consume_count)
        } else { String::new() };
        let damage = if placement.damage_amount > 0 {
            format!(
                "            if (player == null) return InteractionResult.PASS;\n            stack.hurtAndBreak({}, player, LivingEntity.getSlotForHand(context.getHand()));\n",
                placement.damage_amount
            )
        } else { String::new() };
        let success_result = format!("InteractionResult.{}", placement.success_result);
        let callback_method = if placement.before_block_use {
            "public InteractionResult onItemUseFirst(ItemStack stack, UseOnContext context)"
        } else {
            "public InteractionResult useOn(UseOnContext context)"
        };
        let stack_binding = if placement.before_block_use {
            ""
        } else {
            "ItemStack stack = context.getItemInHand();\n"
        };
        format!(r#"
    @Override
    {callback_method} {{
        Level level = context.getLevel();
        if (level.isClientSide()) return {success_result};
        Player player = context.getPlayer();
        {stack_binding}BlockPos target = {target};
{air_guard}{sneak_guard}        if (!level.setBlock(target, ModBlocks.{block_field}.get().defaultBlockState(), 3)) return InteractionResult.PASS;
{damage}{consume}        return {success_result};
    }}
"#, callback_method=callback_method, stack_binding=stack_binding,
            target=target, air_guard=air_guard, block_field=block_field,
            damage=damage, consume=consume, sneak_guard=sneak_guard,
            success_result=success_result)
    }).unwrap_or_default();

    let entity_interaction_method = plan.entity_interaction.as_ref().map(|interaction| {
        let effect_calls = |effects: &[LegacyUseEffect], receiver: &str| {
            effects.iter().map(|effect| format!(
                "            {receiver}.addEffect(new MobEffectInstance(ModEffects.{}, {}, {}));\n",
                java_field_name(&effect.effect_field, "EFFECT"),
                effect.duration_ticks,
                effect.amplifier
            )).collect::<String>()
        };
        let target_effects = effect_calls(&interaction.target_effects, "target");
        let player_effects = effect_calls(&interaction.player_effects, "player");
        let damage_call = if interaction.damage_amount > 0 {
            format!(
                "            stack.hurtAndBreak({}, player, LivingEntity.getSlotForHand(hand));\n",
                interaction.damage_amount
            )
        } else {
            String::new()
        };
        let consume_call = if interaction.consumes_item {
            format!("            stack.shrink({});\n", interaction.consume_count)
        } else {
            String::new()
        };
        let actions = format!("{target_effects}{player_effects}{damage_call}{consume_call}");
        let server_guard = if actions.is_empty() {
            String::new()
        } else {
            format!("        if (!target.level().isClientSide()) {{\n{actions}        }}\n")
        };
        let result = if interaction.succeeds {
            "InteractionResult.SUCCESS"
        } else {
            "InteractionResult.PASS"
        };
        format!(r#"
    @Override
    public InteractionResult interactLivingEntity(ItemStack stack, Player player, LivingEntity target, InteractionHand hand) {{
{server_guard}        return {result};
    }}
"#, server_guard=server_guard, result=result)
    }).unwrap_or_default();

    let hit_entity_method = plan.hit_entity.as_ref().map(|interaction| {
        let effect_calls = |effects: &[LegacyUseEffect], receiver: &str| {
            effects.iter().map(|effect| format!(
                "            {receiver}.addEffect(new MobEffectInstance(ModEffects.{}, {}, {}));\n",
                java_field_name(&effect.effect_field, "EFFECT"),
                effect.duration_ticks,
                effect.amplifier
            )).collect::<String>()
        };
        let target_effects = effect_calls(&interaction.target_effects, "target");
        let attacker_effects = effect_calls(&interaction.attacker_effects, "attacker");
        let damage_call = if interaction.damage_amount > 0 {
            format!(
                "            if (attacker.getMainHandItem() == stack) {{\n                stack.hurtAndBreak({}, attacker, EquipmentSlot.MAINHAND);\n            }} else if (attacker.getOffhandItem() == stack) {{\n                stack.hurtAndBreak({}, attacker, EquipmentSlot.OFFHAND);\n            }}\n",
                interaction.damage_amount, interaction.damage_amount
            )
        } else {
            String::new()
        };
        let consume_call = if interaction.consumes_item {
            format!("            stack.shrink({});\n", interaction.consume_count)
        } else {
            String::new()
        };
        let actions = format!("{target_effects}{attacker_effects}{damage_call}{consume_call}");
        let server_guard = if actions.is_empty() {
            String::new()
        } else {
            format!("        if (!attacker.level().isClientSide()) {{\n{actions}        }}\n")
        };
        format!(r#"
    @Override
    public boolean hurtEnemy(ItemStack stack, LivingEntity target, LivingEntity attacker) {{
{server_guard}        return {succeeds};
    }}
"#, server_guard=server_guard, succeeds=interaction.succeeds)
    }).unwrap_or_default();

    let left_click_entity_method = plan.left_click_entity.as_ref().map(|interaction| {
        let effect_calls = |effects: &[LegacyUseEffect], receiver: &str| {
            effects.iter().map(|effect| format!(
                "                {receiver}.addEffect(new MobEffectInstance(ModEffects.{}, {}, {}));\n",
                java_field_name(&effect.effect_field, "EFFECT"),
                effect.duration_ticks,
                effect.amplifier
            )).collect::<String>()
        };
        let target_effects = if interaction.target_effects.is_empty() {
            String::new()
        } else {
            format!(
                "            if (entity instanceof LivingEntity livingTarget) {{\n{}            }}\n",
                effect_calls(&interaction.target_effects, "livingTarget")
            )
        };
        let player_effects = effect_calls(&interaction.player_effects, "player");
        let damage_call = if interaction.damage_amount > 0 {
            format!(
                "            if (player.getMainHandItem() == stack) {{\n                stack.hurtAndBreak({}, player, EquipmentSlot.MAINHAND);\n            }} else if (player.getOffhandItem() == stack) {{\n                stack.hurtAndBreak({}, player, EquipmentSlot.OFFHAND);\n            }}\n",
                interaction.damage_amount, interaction.damage_amount
            )
        } else {
            String::new()
        };
        let consume_call = if interaction.consumes_item {
            format!("            stack.shrink({});\n", interaction.consume_count)
        } else {
            String::new()
        };
        let actions = format!("{target_effects}{player_effects}{damage_call}{consume_call}");
        let server_guard = if actions.is_empty() {
            String::new()
        } else {
            format!("        if (!player.level().isClientSide()) {{\n{actions}        }}\n")
        };
        format!(r#"
    @Override
    public boolean onLeftClickEntity(ItemStack stack, Player player, Entity entity) {{
{server_guard}        return {cancels_attack};
    }}
"#, server_guard=server_guard, cancels_attack=interaction.cancels_attack)
    }).unwrap_or_default();

    let use_animation_method = plan.use_animation.as_deref().map(|animation| {
        format!(r#"
    @Override
    public UseAnim getUseAnimation(ItemStack stack) {{
        return UseAnim.{animation};
    }}
"#, animation=animation)
    }).unwrap_or_default();
    let use_duration_method = plan.use_duration_ticks.map(|duration| {
        format!(r#"
    @Override
    public int getUseDuration(ItemStack stack, LivingEntity entity) {{
        return {duration};
    }}
"#, duration=duration)
    }).unwrap_or_default();


    let can_continue_using_method = plan.can_continue_using.as_deref().map(|behavior| {
        let expression = match behavior {
            "always_true" => "true",
            "always_false" => "false",
            "same_item" => "oldStack.getItem() == newStack.getItem()",
            "different_item" => "oldStack.getItem() != newStack.getItem()",
            _ => return String::new(),
        };
        format!(r#"
    @Override
    public boolean canContinueUsing(ItemStack oldStack, ItemStack newStack) {{
        return {expression};
    }}
"#, expression=expression)
    }).unwrap_or_default();

    let use_tick_method = plan.use_tick.as_ref().map(|tick| {
        let cadence_guard = tick.interval_ticks.map(|interval| format!(
            "        int elapsedUseTicks = this.getUseDuration(stack, entity) - remainingUseDuration;\n        if (elapsedUseTicks % {interval} != 0) return;\n",
            interval=interval
        )).unwrap_or_default();
        let effect_calls = if tick.effects.is_empty() {
            format!(
                "        entity.addEffect(new MobEffectInstance(ModEffects.{}, {}, {}));\n",
                java_field_name(&tick.effect_field, "EFFECT"),
                tick.effect_duration_ticks,
                tick.effect_amplifier
            )
        } else {
            tick.effects.iter().map(|effect| format!(
                "        entity.addEffect(new MobEffectInstance(ModEffects.{}, {}, {}));\n",
                java_field_name(&effect.effect_field, "EFFECT"),
                effect.duration_ticks,
                effect.amplifier
            )).collect::<String>()
        };
        format!(r#"
    @Override
    public void onUseTick(Level level, LivingEntity entity, ItemStack stack, int remainingUseDuration) {{
        if (level.isClientSide()) return;
{cadence_guard}{effect_calls}    }}
"#,
            cadence_guard=cadence_guard,
            effect_calls=effect_calls
        )
    }).unwrap_or_default();

    let release_effect_call = plan.release_using.as_ref().map(|release| {
        if !release.effects.is_empty() {
            release.effects.iter().map(|effect| format!(
                "            entity.addEffect(new MobEffectInstance(ModEffects.{}, {}, {}));\n",
                java_field_name(&effect.effect_field, "EFFECT"),
                effect.duration_ticks,
                effect.amplifier
            )).collect::<String>()
        } else {
            release.effect_field.as_deref()
                .filter(|_| release.effect_duration_ticks > 0)
                .map(|field| format!(
                    "            entity.addEffect(new MobEffectInstance(ModEffects.{}, {}, {}));\n",
                    java_field_name(field, "EFFECT"),
                    release.effect_duration_ticks,
                    release.effect_amplifier
                ))
                .unwrap_or_default()
        }
    }).unwrap_or_default();
    let release_consume_call = plan.release_using.as_ref()
        .filter(|release| release.consumes_item)
        .map(|release| format!("            stack.shrink({});\n", release.consume_count))
        .unwrap_or_default();
    let release_guard_open = plan.release_using.as_ref()
        .and_then(|release| release.time_left_operator.as_ref()
            .zip(release.time_left_threshold)
            .map(|(operator, threshold)| format!(
                "            if (timeLeft {operator} {threshold}) {{\n"
            )))
        .unwrap_or_default();
    let release_guard_close = if release_guard_open.is_empty() {
        String::new()
    } else {
        "            }\n".to_owned()
    };
    let release_using_method = if !release_effect_call.is_empty() || !release_consume_call.is_empty() {
        format!(r#"
    @Override
    public void releaseUsing(ItemStack stack, Level level, LivingEntity entity, int timeLeft) {{
        if (!level.isClientSide()) {{
{release_guard_open}{release_effect_call}{release_consume_call}{release_guard_close}        }}
    }}
"#, release_effect_call=release_effect_call, release_consume_call=release_consume_call,
        release_guard_open=release_guard_open, release_guard_close=release_guard_close)
    } else { String::new() };

    let finish_effect_call = if !plan.finish_effects.is_empty() {
        plan.finish_effects.iter().map(|effect| format!(
            "            entity.addEffect(new MobEffectInstance(ModEffects.{}, {}, {}));\n",
            java_field_name(&effect.effect_field, "EFFECT"),
            effect.duration_ticks,
            effect.amplifier
        )).collect::<String>()
    } else {
        plan.finish_effect_field.as_deref()
            .filter(|_| plan.finish_effect_duration_ticks > 0)
            .map(|field| format!(
                "            entity.addEffect(new MobEffectInstance(ModEffects.{}, {}, {}));\n",
                java_field_name(field, "EFFECT"),
                plan.finish_effect_duration_ticks,
                plan.finish_effect_amplifier
            )).unwrap_or_default()
    };
    let finish_consume_call = if plan.finish_consumes_item {
        format!("            stack.shrink({});\n", plan.finish_consume_count)
    } else { String::new() };
    let finish_result = if plan.finish_returns_empty {
        "return ItemStack.EMPTY;"
    } else {
        "return stack;"
    };
    let finish_using_item_method = if !finish_effect_call.is_empty()
        || !finish_consume_call.is_empty() || plan.finish_returns_empty {
        format!(r#"
    @Override
    public ItemStack finishUsingItem(ItemStack stack, Level level, LivingEntity entity) {{
        if (!level.isClientSide()) {{
{finish_effect_call}{finish_consume_call}        }}
        {finish_result}
    }}
"#, finish_effect_call=finish_effect_call, finish_consume_call=finish_consume_call,
        finish_result=finish_result)
    } else { String::new() };

    let inventory_tick_method = plan.inventory_tick.as_ref().map(|tick| {
        let mut actions = String::new();
        if let Some(tag) = tick.boolean_tag.as_deref() {
            actions.push_str(&format!(
                "        boolean inventoryEnabled = inventoryState.contains({tag}) ? !inventoryState.getBoolean({tag}) : {default_value};\n        inventoryState.putBoolean({tag}, inventoryEnabled);\n        stack.set(DataComponents.CUSTOM_MODEL_DATA, new CustomModelData(inventoryEnabled ? 1 : 0));\n",
                tag=java_string(tag),
                default_value=if tick.boolean_default.unwrap_or(false) { "true" } else { "false" }
            ));
        }
        if let Some(tag) = tick.integer_tag.as_deref() {
            let wrap = tick.integer_wrap.map(|(bound, inclusive)| {
                let upper = if inclusive { bound.saturating_sub(1) } else { bound };
                format!(
                    "        if (inventoryValue {} {}) inventoryValue = 0;\n        if (inventoryValue < 0) inventoryValue = {};\n",
                    if inclusive { ">=" } else { ">" }, bound, upper
                )
            }).unwrap_or_default();
            actions.push_str(&format!(
                "        int inventoryValue = inventoryState.getInt({tag}) + ({step});\n{wrap}        inventoryState.putInt({tag}, inventoryValue);\n        stack.set(DataComponents.CUSTOM_MODEL_DATA, new CustomModelData(inventoryValue));\n",
                tag=java_string(tag), step=tick.integer_step, wrap=wrap
            ));
        }
        let player_guard = if tick.requires_player {
            "        if (!(entity instanceof Player)) return;\n"
        } else { "" };
        let interval_guard = if tick.interval_ticks > 1 {
            format!("        if (entity.tickCount % {} != 0) return;\n", tick.interval_ticks)
        } else { String::new() };
        format!(r#"
    @Override
    public void inventoryTick(ItemStack stack, Level level, Entity entity, int slot, boolean selected) {{
        super.inventoryTick(stack, level, entity, slot, selected);
        if (level.isClientSide()) return;
{player_guard}{interval_guard}        CompoundTag inventoryState = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
{actions}        stack.set(DataComponents.CUSTOM_DATA, CustomData.of(inventoryState));
    }}
"#, player_guard=player_guard, interval_guard=interval_guard, actions=actions)
    }).unwrap_or_default();

    let dynamic_lore = dynamic_lore_tag.and_then(|tag| {
        dynamic_lore_state_pair(lore).map(|(active, inactive)| (tag.clone(), active, inactive))
    });
    let lore_method = if lore.is_empty() && plan.use_integer_mode_tag.is_none()
        && !plan.inventory_tick.as_ref().is_some_and(|tick| tick.integer_tag.is_some())
        && !plan.held_state_tick.as_ref().is_some_and(|tick| tick.integer_tag.is_some()) {
        String::new()
    } else {
        let dynamic_indices = dynamic_lore.as_ref().map(|(_, active, inactive)| [*active, *inactive]);
        let lines = lore.iter().enumerate()
            .filter(|(index, _)| !dynamic_indices.as_ref().is_some_and(|indices| indices.contains(index)))
            .flat_map(|(_, line)| crate::conversion::items::lore::lore_component_expressions(line))
            .map(|value| format!("        tooltip.add({value});\n")).collect::<String>();
        let dynamic_lines = dynamic_lore.as_ref().map(|(tag, active, inactive)| {
            let active_components = crate::conversion::items::lore::lore_component_expressions(&lore[*active])
                .into_iter().map(|value| format!("            tooltip.add({value});\n"))
                .collect::<String>();
            let inactive_components = crate::conversion::items::lore::lore_component_expressions(&lore[*inactive])
                .into_iter().map(|value| format!("            tooltip.add({value});\n"))
                .collect::<String>();
            format!(
                "        CompoundTag loreState = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();\n        if (loreState.getBoolean({})) {{\n{}        }} else {{\n{}        }}\n",
                java_string(tag), active_components, inactive_components
            )
        }).unwrap_or_default();
        let tooltip_mode_tag = plan.use_integer_mode_tag.as_deref()
            .or_else(|| plan.inventory_tick.as_ref().and_then(|tick| tick.integer_tag.as_deref()))
            .or_else(|| plan.held_state_tick.as_ref().and_then(|tick| tick.integer_tag.as_deref()));
        let mode_line = tooltip_mode_tag.map(|tag| format!(
            "        CompoundTag modeTooltipData = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();\n        tooltip.add(Component.literal(\"Mode: \" + modeTooltipData.getInt({}))); \n",
            java_string(tag)
        )).unwrap_or_default();
        format!(r#"
    @Override
    public void appendHoverText(ItemStack stack, Item.TooltipContext context, List<Component> tooltip, TooltipFlag flag) {{
        super.appendHoverText(stack, context, tooltip, flag);
{lines}{dynamic_lines}{mode_line}    }}
"#, lines=lines, dynamic_lines=dynamic_lines, mode_line=mode_line)
    };

    format!(r#"package {package}.item;

{imports}
import net.minecraft.world.InteractionHand;
import net.minecraft.world.InteractionResultHolder;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.level.Level;

public class {class_name} extends Item implements LegacyHeldItem {{
    public {class_name}(Item.Properties properties) {{
        super(properties);
    }}
{stack_cooldown_methods}{use_animation_method}{use_duration_method}{use_tick_method}{can_continue_using_method}{held_method}{use_method}{use_on_block_method}{entity_interaction_method}{hit_entity_method}{left_click_entity_method}{release_using_method}{finish_using_item_method}{inventory_tick_method}{lore_method}}}
"#)
}

pub fn generate_held_item_events_java(
    package: &str,
    held_items: &[LegacyHeldItemPlan],
    effect_ticks: &[LegacyEffectTickPlan],
) -> String {
    let mut imports = String::new();
    imports.push_str("import net.neoforged.neoforge.event.tick.EntityTickEvent;\n");
    if !effect_ticks.is_empty() {
        imports.push_str(&format!("import {package}.registry.ModEffects;\nimport {package}.registry.ModEntities;\n"));
        imports.push_str("import net.minecraft.world.effect.MobEffectInstance;\nimport net.minecraft.world.entity.LivingEntity;\nimport net.minecraft.world.level.Level;\nimport net.minecraft.sounds.SoundSource;\n");
        for effect in effect_ticks {
            let class_name = format!("ConvertedProjectile{}", java_type_name(&effect.projectile_class_name));
            imports.push_str(&format!("import {package}.entity.{class_name};\n"));
        }
    }
    imports.push_str("import net.neoforged.neoforge.event.tick.PlayerTickEvent;\n");
    if !held_items.is_empty() {
        imports.push_str("import net.minecraft.world.InteractionHand;\nimport net.minecraft.world.entity.player.Player;\nimport net.minecraft.world.item.ItemStack;\n");
    }

    let player_tick = if held_items.is_empty() {
        "    public static void onPlayerTick(PlayerTickEvent.Pre event) {}\n".to_owned()
    } else {
        r#"
    public static void onPlayerTick(PlayerTickEvent.Pre event) {
        Player player = event.getEntity();
        if (player.level().isClientSide()) return;
        tickHand(player, InteractionHand.MAIN_HAND, player.getMainHandItem());
        tickHand(player, InteractionHand.OFF_HAND, player.getOffhandItem());
    }

    private static void tickHand(Player player, InteractionHand hand, ItemStack stack) {
        if (stack.getItem() instanceof LegacyHeldItem held) {
            held.heldTick(player, hand, stack);
        }
    }
"#.to_owned()
    };

    let entity_tick = if effect_ticks.is_empty() {
        "    public static void onEntityTick(EntityTickEvent.Post event) {}\n".to_owned()
    } else {
        let mut body = String::from(r#"
    public static void onEntityTick(EntityTickEvent.Post event) {
        if (!(event.getEntity() instanceof LivingEntity living) || living.level().isClientSide()) return;
"#);
        for effect in effect_ticks {
            let holder = java_field_name(&effect.effect_field, "EFFECT");
            let field = projectile_field_name(&effect.projectile_registry_name);
            let class_name = format!("ConvertedProjectile{}", java_type_name(&effect.projectile_class_name));
            body.push_str(&format!(r#"
        MobEffectInstance active_{holder} = living.getEffect(ModEffects.{holder});
        if (active_{holder} != null) {{
            int level = active_{holder}.getAmplifier();
            if (living.tickCount % {refresh} == 0) {{
                living.addEffect(new MobEffectInstance(ModEffects.{holder},
                    active_{holder}.getDuration(), Math.min(level + 1, {maximum})));
            }}
            int interval = Math.max(1, {base} - level * {scale});
            if (living.tickCount % interval == 0) {{
                Level world = living.level();
                {class_name} shot = new {class_name}(ModEntities.{field}.get(), living, world);
                // Legacy shootNoVel sets the look-direction velocity without inheriting shooter motion.
                shot.shootFromRotation(living, living.getXRot(), living.getYRot(), {roll}F, {speed}F, {inaccuracy}F);
                shot.hasImpulse = true;
                world.addFreshEntity(shot);
                world.playSound(null, living.blockPosition(), ModEntities.{sound}.get(),
                    SoundSource.{category}, {volume}F,
                    {pitch}F + living.getRandom().nextFloat() * {variance}F);
            }}
        }}
"#,
                holder=holder,
                refresh=effect.refresh_interval_ticks.max(1),
                maximum=effect.maximum_amplifier,
                base=effect.burst_interval_base,
                scale=effect.burst_interval_level_scale,
                class_name=class_name,
                field=field,
                roll=effect.burst_roll,
                speed=effect.burst_speed,
                inaccuracy=effect.burst_inaccuracy,
                sound=sound_field_name(&effect.burst_sound_id),
                category=effect.burst_sound_category,
                volume=effect.burst_sound_volume,
                pitch=effect.burst_pitch_base,
                variance=effect.burst_pitch_variance
            ));
        }
        body.push_str("    }\n");
        body
    };

    format!(r#"package {package}.item;

{imports}
public final class LegacyHeldItemEvents {{
    private LegacyHeldItemEvents() {{}}
{player_tick}{entity_tick}}}
"#)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;



    #[test]
    fn preserves_gravitator_cooldown_and_gravity_warper_launch() {
        let source = r#"
            public class ItemGravitator extends ItemCooldown {
                public ActionResult<ItemStack> func_77659_a(World worldIn, EntityPlayer playerIn, EnumHand handIn) {
                    if (!this.showDurabilityBar(playerIn.func_184586_b(handIn))) {
                        if (!worldIn.field_72995_K) {
                            EntityGravityWarper shot = new EntityGravityWarper(worldIn, playerIn);
                            shot.setThrower(playerIn);
                            shot.func_184538_a(playerIn, playerIn.field_70125_A, playerIn.field_70177_z,
                                0.0F, 0.3F, 1.0F);
                            worldIn.func_72838_d(shot);
                        }
                        playerIn.func_184185_a(SoundInit.ITEM_STARSTORM, 1.0F, 1.0F);
                        playerIn.func_184586_b(handIn).func_77978_p().func_74772_a(
                            "lastUse", System.currentTimeMillis());
                    }
                    return super.func_77659_a(worldIn, playerIn, handIn);
                }
                protected int getCooldown() { return 500; }
            }
        "#;
        let plan = source_held_plan(
            "gravitator", "ItemGravitator", source, &BTreeSet::new()
        ).expect("Gravitator should use the shared held cooldown wrapper");
        assert!(plan.use_requires_bar_hidden);
        assert_eq!(plan.stack_cooldown_millis, Some(500));
        assert_eq!(plan.cooldown_ticks, 0);

        let projectile = LegacyHeldProjectileUse {
            mode_tag: None,
            variants: Vec::new(),
            projectile_registry_name: "gravity_warper".to_owned(),
            generated_projectile_class: "ConvertedProjectileEntityGravityWarper".to_owned(),
            shot_count: 1,
            pitch_offset: 0.0,
            velocity: 0.3,
            inaccuracy: 1.0,
            return_behavior: None,
        };
        let generated = generate_held_item_java_with_projectile(
            "com.example", "HeldGravitator", &plan, &[], Some(&projectile)
        );
        assert!(generated.contains("public boolean isBarVisible(ItemStack stack)"));
        assert!(generated.contains("customData.putLong(\"lastUse\", System.currentTimeMillis())"));
        assert!(generated.contains("if (!(true && !this.isBarVisible(stack)))"));
        assert!(generated.contains("ModEntities.PROJECTILE_GRAVITY_WARPER.get(), player, level"));
        assert!(generated.contains("projectile.shootFromRotation(\n                    player, player.getXRot(), player.getYRot(), 0.0F, 0.3F, 1.0F"));
        assert!(generated.contains("level.addFreshEntity(projectile);"));
    }

    #[test]
    fn recovers_inherited_item_channeling_lifecycle_and_active_stack_guard() {
        let directory = tempdir().unwrap();
        fs::write(directory.path().join("ItemChanneling.java"), r#"
            public class ItemChanneling extends ItemCooldown implements IHeldTick {
                public int func_77626_a(ItemStack stack) { return 72000; }
                public EnumAction func_77661_b(ItemStack stack) { return EnumAction.BOW; }
                public ActionResult<ItemStack> func_77659_a(World world, EntityPlayer player, EnumHand hand) {
                    ItemStack stack = player.func_184586_b(hand);
                    if (!this.showDurabilityBar(stack)) {
                        player.func_184598_c(hand);
                        return this.chargeStart(world, player, hand, stack);
                    }
                    return new ActionResult(EnumActionResult.FAIL, stack);
                }
                public ActionResult<ItemStack> chargeStart(World world, EntityPlayer player, EnumHand hand, ItemStack stack) {
                    return new ActionResult(EnumActionResult.PASS, stack);
                }
                public void heldTick(EntityPlayer player, EnumHand hand, ItemStack stack) {
                    if (player.func_184607_cu() == stack) {
                        this.chargeTick(player.field_70170_p, player, hand, stack, player.func_184612_cw());
                    }
                }
                protected int getCooldown() { return 0; }
            }
        "#).unwrap();

        let item_source = r#"
            public class ItemEtherealGrasp extends ItemChanneling {
                public void chargeTick(World world, EntityPlayer player, EnumHand hand, ItemStack stack, int chargeTime) {
                    if (chargeTime % 30 == 0) {
                        world.func_184133_a((EntityPlayer)null, player.func_180425_c(),
                            SoundInit.GENERIC_WEAPON_12, SoundCategory.PLAYERS, 0.7F, 0.5F);
                    }
                }
            }
        "#;
        let equipment = vec![EquipmentSource {
            class_name: "ItemEtherealGrasp".to_owned(),
            superclass: "ItemChanneling".to_owned(),
            registry_name: "lostinfinity:ethereal_grasp".to_owned(),
            element_type: "item".to_owned(),
            tool_type: None,
            source_path: String::new(),
            source_text: item_source.to_owned(),
        }];
        let plans = scan_legacy_held_items(
            &[directory.path().to_path_buf()], &equipment, &BTreeSet::new()
        );
        assert_eq!(plans.len(), 1, "inherited source methods should make this a held-use item");
        let plan = &plans[0];
        assert_eq!(plan.use_animation.as_deref(), Some("BOW"));
        assert_eq!(plan.use_duration_ticks, Some(72_000));
        assert!(plan.use_starts_active_use);
        assert!(plan.held_requires_active_use);
        assert_eq!(plan.held_sound_id.as_deref(), Some("generic_weapon_12"));
        assert_eq!(plan.held_interval_ticks, 30);

        let generated = generate_held_item_java("com.example", "HeldEtherealGrasp", plan, &[]);
        assert!(generated.contains("return UseAnim.BOW;"));
        assert!(generated.contains("return 72000;"));
        assert!(generated.contains("player.startUsingItem(hand);"));
        assert!(generated.contains("if (!player.isUsingItem() || player.getUseItem() != stack) return;"));
        assert!(generated.contains("player.getTicksUsingItem() % 30 == 0"));
        assert!(generated.contains("ModEntities.SND_GENERIC_WEAPON_12.get()"));
    }

    #[test]
    fn recovers_mode_and_paired_item_tooltip_branches() {
        let source = r#"
            public class ItemDawnOfEternity implements IModeSelect {
                public void modeUpdate(ItemStack stack, EntityPlayer player) { this.toggleMode(stack); }
                private int getMode(ItemStack stack) { return stack.getTagCompound().getInteger("mode_data"); }
                private void toggleMode(ItemStack stack) {
                    NBTTagCompound compound = stack.getTagCompound();
                    compound.setInteger("mode_data", (compound.getInteger("mode_data") + 1) % 2);
                }
                private boolean isPaired(EntityLivingBase player, EnumHand other) {
                    return player.getHeldItem(other).getItem() instanceof ItemDuskOfEternity;
                }
                public void func_77624_a(ItemStack stack, World world, List<String> tooltip, ITooltipFlag flag) {
                    tooltip.add("Twin sword of the Dusk of Eternity.");
                    EntityPlayer player = Minecraft.getMinecraft().player;
                    if ((player.getHeldItem(EnumHand.MAIN_HAND) != stack
                            || !this.isPaired(player, EnumHand.OFF_HAND))
                        && (player.getHeldItem(EnumHand.OFF_HAND) != stack
                            || !this.isPaired(player, EnumHand.MAIN_HAND))) {
                        tooltip.add(TextFmt.Dark_Gray + "Without its twins, the sword feels strangely heavier...");
                    } else {
                        tooltip.add(TextFmt.Dark_Purple + "You can feel their power resonating!");
                    }
                    switch (this.getMode(stack)) {
                        case 0:
                            tooltip.add(TextFmt.Aqua + "Current mode: Ascentrum");
                            tooltip.add(TextFmt.Red + "Main hand: If your target is grounded, deal max-health damage.");
                            break;
                        case 1:
                            tooltip.add(TextFmt.Aqua + "Current mode: Restorum");
                            tooltip.add(TextFmt.Green + "Main hand: Restore life from the paired blade.");
                            break;
                    }
                }
            }
        "#;
        let modes = source_mode_tooltip_lines(source);
        assert_eq!(modes.len(), 2);
        assert!(modes[0].iter().any(|line| line.contains("Ascentrum")));
        assert!(modes[0].iter().any(|line| line.contains("grounded")));
        assert!(modes[1].iter().any(|line| line.contains("Restorum")));
        assert!(modes[1].iter().any(|line| line.contains("Restore life")));

        let (paired_item, unpaired, paired) = source_paired_tooltip_state(source);
        assert_eq!(paired_item.as_deref(), Some("dusk_of_eternity"));
        assert!(unpaired.iter().any(|line| line.contains("Without its twins")));
        assert!(paired.iter().any(|line| line.contains("power resonating")));

        let plan = source_item_mode_update_plan("lostinfinity:dawn_of_eternity", source)
            .expect("paired integer mode should be recovered");
        assert_eq!(plan.tag, "mode_data");
        assert!(plan.integer_mode);
        assert_eq!(plan.cycle_limit, Some(2));
        assert_eq!(plan.mode_tooltip_lines.len(), 2);
        assert_eq!(plan.paired_item_registry_name.as_deref(), Some("dusk_of_eternity"));
        assert!(!plan.unpaired_tooltip_lines.is_empty());
        assert!(!plan.paired_tooltip_lines.is_empty());
    }

    #[test]
    fn recovers_dusk_of_eternity_mode_state_and_dawn_pair() {
        let source = r#"
            class ItemDuskOfEternity extends ItemSword implements IModeSelect {
                private int getMode(ItemStack stack) {
                    if (!stack.hasTagCompound()) stack.setTagCompound(new NBTTagCompound());
                    return stack.getTagCompound().getInteger("mode_data");
                }
                private void toggleMode(ItemStack stack) {
                    NBTTagCompound data = stack.getTagCompound();
                    data.putInt("mode_data", (getMode(stack) + 1) % 2);
                }
                public void modeUpdate(ItemStack stack, EntityPlayer player) { toggleMode(stack); }
                private boolean isPaired(EntityLivingBase player, EnumHand hand) {
                    return player.getHeldItem(hand).getItem() instanceof ItemDawnOfEternity;
                }
                public void addInformation(ItemStack stack, World world, List<String> tooltip, ITooltipFlag flag) {
                    if (this.isPaired(Minecraft.getMinecraft().player, EnumHand.OFF_HAND)) {
                        tooltip.add("The twin blades resonate.");
                    } else {
                        tooltip.add("The blade is alone.");
                    }
                    switch (this.getMode(stack)) {
                        case 0: tooltip.add("Mode: Harmonic"); break;
                        case 1: tooltip.add("Mode: Null"); break;
                    }
                }
            }
        "#;
        let plan = source_item_mode_update_plan("lostinfinity:dusk_of_eternity", source)
            .expect("Dusk mode update should be recovered independently");
        assert_eq!(plan.registry_name, "dusk_of_eternity");
        assert_eq!(plan.tag, "mode_data");
        assert_eq!(plan.cycle_limit, Some(2));
        assert_eq!(plan.mode_tooltip_lines.len(), 2);
        assert_eq!(plan.paired_item_registry_name.as_deref(), Some("dawn_of_eternity"));
        assert!(plan.unpaired_tooltip_lines.iter().any(|line| line.contains("blade is alone")));
        assert!(plan.paired_tooltip_lines.iter().any(|line| line.contains("twin blades resonate")));
    }

    #[test]
    fn discovers_energetic_heart_held_sound_use_and_cooldown() {
        let source = r#"
            class ItemEnergeticHeart extends ItemCooldown implements IHeldTick {
                public ActionResult<ItemStack> func_77659_a(World worldIn, EntityPlayer playerIn, EnumHand handIn) {
                    if (!this.showDurabilityBar(playerIn.func_184586_b(handIn))) {
                        if (!worldIn.field_72995_K) {
                            worldIn.func_184133_a((EntityPlayer)null, playerIn.func_180425_c(), SoundInit.MAGIC_WEAPON_20, SoundCategory.MASTER, 1.5F, 1.0F);
                        }
                        playerIn.func_70690_d(new PotionEffect(PotionInit.UNLEASHING, 400, 3));
                    }
                    return super.func_77659_a(worldIn, playerIn, handIn);
                }
                protected int getCooldown() { return 30000; }
                public void heldTick(EntityPlayer player, EnumHand hand, ItemStack stack) {
                    if (!player.field_70170_p.field_72995_K && player.field_70173_aa % 60 == 0) {
                        player.field_70170_p.func_184133_a((EntityPlayer)null, player.func_180425_c(), SoundInit.HEART_BEAT, SoundCategory.PLAYERS, 1.5F, 1.0F);
                    }
                }
            }
        "#;
        let fields = BTreeSet::from(["UNLEASHING".to_owned()]);
        let plan = source_held_plan("energetic_heart", "ItemEnergeticHeart", source, &fields).unwrap();
        assert_eq!(plan.held_sound_id.as_deref(), Some("heart_beat"));
        assert_eq!(plan.held_interval_ticks, 60);
        assert!(!plan.held_requires_active_use);
        assert_eq!(plan.use_sound_id.as_deref(), Some("magic_weapon_20"));
        assert_eq!(plan.use_sound_category, "MASTER");
        assert_eq!(plan.cooldown_ticks, 600);
        assert_eq!(plan.effect_field.as_deref(), Some("UNLEASHING"));
        assert_eq!(plan.effect_duration_ticks, 400);
        assert_eq!(plan.effect_amplifier, 3);
        assert!(plan.use_requires_bar_hidden);
        let generated = generate_held_item_java("com.example", "HeldItemEnergeticHeart", &plan, &[]);
        assert!(generated.contains("if (player.getCooldowns().isOnCooldown(this) || !(true && !this.isBarVisible(stack)))"));
        assert!(generated.contains("return InteractionResultHolder.pass(stack);"));
        assert!(generated.contains("import com.example.registry.ModEntities;"));
        assert!(generated.contains("ModEntities.SND_MAGIC_WEAPON_20.get()"));
        assert!(generated.contains("ModEntities.SND_HEART_BEAT.get()"));
    }

    #[test]
    fn discovers_main_hand_only_complex_cooldown_selected_by_registered_offhand_items() {
        let source = r#"
            public class ItemArcBlaster extends ItemCooldown {
                protected boolean hasSimpleCooldown() { return false; }
                public ActionResult<ItemStack> onItemRightClick(World world, EntityPlayer playerIn, EnumHand handIn) {
                    if (handIn == EnumHand.MAIN_HAND) {
                        ItemStack stack = playerIn.getHeldItem(handIn);
                        if (!this.showDurabilityBar(stack)) {
                            boolean hasOffhand =
                                playerIn.getHeldItemOffhand().getItem() instanceof ItemArcBlaster
                                || playerIn.getHeldItemOffhand().getItem() instanceof ItemArcOfTheForbidden;
                            if (hasOffhand) {
                                stack.getTagCompound().setInteger("ComplexCooldown", 100);
                            } else {
                                stack.getTagCompound().setInteger("ComplexCooldown", 500);
                            }
                            stack.getTagCompound().setLong("lastUse", System.currentTimeMillis());
                        }
                    }
                    return super.onItemRightClick(world, playerIn, handIn);
                }
            }
        "#;
        let plan = source_held_plan("arc_blaster", "ItemArcBlaster", source, &BTreeSet::new())
            .expect("Arc Blaster held-item behavior");
        assert!(plan.use_requires_main_hand);
        let mode = plan.stack_cooldown_mode.as_ref().expect("offhand cooldown mode");
        assert_eq!(mode.tag, "ComplexCooldown");
        assert_eq!(mode.equals_millis, 100);
        assert_eq!(mode.otherwise_millis, 500);
        assert_eq!(mode.offhand_item_classes, vec![
            "ItemArcBlaster".to_owned(), "ItemArcOfTheForbidden".to_owned()
        ]);
        let mut plan = plan;
        plan.stack_cooldown_mode.as_mut().unwrap().offhand_item_registry_names =
            vec!["arc_blaster".to_owned(), "arc_of_the_forbidden".to_owned()];
        let generated = generate_held_item_java("com.example", "HeldArcBlaster", &plan, &[]);
        assert!(generated.contains("hand == InteractionHand.MAIN_HAND"));
        assert!(generated.contains("java.util.Set.of(\"arc_blaster\", \"arc_of_the_forbidden\")"));
        assert!(generated.contains("? 100 : 500"));
        assert!(generated.contains("customData.putLong(\"lastUse\", System.currentTimeMillis())"));
    }

    #[test]
    fn resolves_offhand_item_class_names_to_registry_paths() {
        let equipment = vec![
            EquipmentSource {
                class_name: "ItemArcBlaster".to_owned(),
                superclass: "ItemCooldown".to_owned(),
                registry_name: "lostinfinity:arc_blaster".to_owned(),
                element_type: "item".to_owned(),
                tool_type: None,
                source_path: String::new(),
                source_text: String::new(),
            },
            EquipmentSource {
                class_name: "xol.lostinfinity.item.weapon.ItemArcOfTheForbidden".to_owned(),
                superclass: "ItemCooldown".to_owned(),
                registry_name: "lostinfinity:arc_of_the_forbidden".to_owned(),
                element_type: "item".to_owned(),
                tool_type: None,
                source_path: String::new(),
                source_text: String::new(),
            },
        ];
        assert_eq!(
            resolve_offhand_item_registry_names(
                &["ItemArcBlaster".to_owned(), "ItemArcOfTheForbidden".to_owned()],
                &equipment
            ),
            Some(vec!["arc_blaster".to_owned(), "arc_of_the_forbidden".to_owned()])
        );
    }

    #[test]
    fn recovers_mode_dependent_comet_cannon_cooldown_per_stack() {
        let source = r#"
            public class ItemCometCannon extends ItemCooldown implements IModeSelect {
                private int cooldown = 5000;
                public ActionResult<ItemStack> func_77659_a(World world, EntityPlayer player, EnumHand hand) {
                    ItemStack stack = player.func_184586_b(hand);
                    if (!this.showDurabilityBar(stack)) {
                        int mode = this.getFireMode(stack);
                        if (mode == 1) {
                            this.setCooldown(5000);
                        } else {
                            this.setCooldown(500);
                        }
                        stack.func_77978_p().func_74772_a("lastUse", System.currentTimeMillis());
                    }
                    return super.func_77659_a(world, player, hand);
                }
                protected int getCooldown() { return this.cooldown; }
                private void setCooldown(int newC) { this.cooldown = newC; }
                private int getFireMode(ItemStack stack) {
                    return stack.func_77942_o()
                        ? stack.func_77978_p().func_74762_e("firemode_data") : 0;
                }
                public void modeUpdate(ItemStack stack, EntityPlayer player) {
                    if (!stack.func_77942_o()) {
                        stack.func_77982_d(new NBTTagCompound());
                    }
                    int attack_style = stack.func_77978_p().func_74762_e("firemode_data");
                    if (attack_style == 0) {
                        stack.func_77978_p().func_74768_a("firemode_data", 1);
                    } else {
                        stack.func_77978_p().func_74768_a("firemode_data", 0);
                    }
                }
            }
        "#;
        assert_eq!(source_dynamic_cooldown_field(source).as_deref(), Some("cooldown"));
        assert!(declared_method_body(source, "getFireMode")
            .is_some_and(|body| body.contains("\"firemode_data\"")));
        let use_body = declared_method_body(source, "func_77659_a")
            .expect("Comet Cannon right-click declaration");
        assert!(use_body.contains("if (mode == 1)"));
        assert_eq!(source_constant_method_arguments(&use_body, "setCooldown"),
            Some(vec![5_000, 500]));
        let plan = source_held_plan(
            "comet_cannon", "ItemCometCannon", source, &BTreeSet::new()
        ).expect("mode-dependent ItemCooldown behavior should be recovered");
        assert!(plan.use_requires_bar_hidden);
        assert_eq!(plan.stack_cooldown_millis, None);
        let mode_update = plan.mode_update.as_ref().expect("integer IModeSelect update");
        assert_eq!(mode_update.tag, "firemode_data");
        assert!(mode_update.integer_mode);
        let mode = plan.stack_cooldown_mode.as_ref().expect("mode duration plan");
        assert_eq!(mode.tag, "firemode_data");
        assert_eq!(mode.compare_value, 1);
        assert_eq!(mode.equals_millis, 5_000);
        assert_eq!(mode.otherwise_millis, 500);
        assert_eq!(plan.cooldown_ticks, 0);

        let generated = generate_held_item_java("com.example", "HeldCometCannon", &plan, &[]);
        assert!(generated.contains("customData.putInt(\"CooldownDuration\", customData.getInt(\"firemode_data\") == 1 ? 5000 : 500)"));
        assert!(generated.contains("customData.putLong(\"lastUse\", System.currentTimeMillis())"));
        assert!(generated.contains("int cooldown = cooldownData.getInt(\"CooldownDuration\")"));
        assert!(generated.contains("if (player.getCooldowns().isOnCooldown(this) || !(true && !this.isBarVisible(stack)))") == false);
        assert!(generated.contains("if (!(true && !this.isBarVisible(stack)))"));
        assert!(!generated.contains("player.getCooldowns().addCooldown(this"));
    }

    #[test]
    fn recovers_forbidden_blade_integer_mode_through_item_mode_key() {
        let source = r#"
            public class ItemBladeOfTheForbidden extends ItemSword implements IModeSelect {
                public void modeUpdate(ItemStack stack, EntityPlayer player) {
                    if (!stack.hasTagCompound()) stack.setTagCompound(new NBTTagCompound());
                    int attack_style = stack.getTagCompound().getInteger("swordtype_data");
                    if (attack_style == 0) {
                        stack.getTagCompound().setInteger("swordtype_data", 1);
                    } else {
                        stack.getTagCompound().setInteger("swordtype_data", 0);
                    }
                }
            }
        "#;
        let plan = source_held_plan(
            "blade_of_the_forbidden",
            "ItemBladeOfTheForbidden",
            source,
            &BTreeSet::new(),
        ).expect("IModeSelect-only Blade of the Forbidden should be recovered");
        let mode = plan.mode_update.as_ref().expect("integer mode-key plan");
        assert_eq!(mode.registry_name, "blade_of_the_forbidden");
        assert_eq!(mode.tag, "swordtype_data");
        assert!(mode.integer_mode);
        assert_eq!(mode.cycle_limit, None);
        assert_eq!(mode.cycle_limit_tag, None);
    }

    #[test]
    fn recovers_nested_boolean_item_mode_select_updates() {
        let source = r#"
            public class ItemCaneOfVenoms extends Item implements IModeSelect {
                public void modeUpdate(ItemStack stack, EntityPlayer player) {
                    this.toggleBaneMode(stack);
                }
                private void toggleBaneMode(ItemStack stack) {
                    this.setBaneMode(stack, !this.isBaneMode(stack));
                }
                private void setBaneMode(ItemStack stack, boolean flag) {
                    stack.getTagCompound().setBoolean("bane_mode", flag);
                }
                private boolean isBaneMode(ItemStack stack) {
                    return stack.getTagCompound().getBoolean("bane_mode");
                }
            }
        "#;
        let plan = source_held_plan(
            "cane_of_venoms", "ItemCaneOfVenoms", source, &BTreeSet::new()
        ).expect("IModeSelect-only items should still get a held-item wrapper plan");
        let mode = plan.mode_update.as_ref().expect("boolean mode update");
        assert_eq!(mode.tag, "bane_mode");
        assert!(!mode.integer_mode);
    }

    #[test]
    fn recovers_source_stack_local_simple_cooldown_and_generates_durability_bar() {
        let source = r#"
            public class ItemAstralBow extends ItemCooldown {
                public ActionResult<ItemStack> onItemRightClick(World world, EntityPlayer player, EnumHand hand) {
                    ItemStack stack = player.getHeldItem(hand);
                    if (!this.showDurabilityBar(stack)) {
                        if (!world.isRemote) {
                            fireProjectile(world, player);
                        }
                        stack.getTagCompound().setLong("lastUse", System.currentTimeMillis());
                    }
                    return super.onItemRightClick(world, player, hand);
                }
                protected int getCooldown() { return 750; }
            }
        "#;
        let plan = source_held_plan(
            "astral_bow", "ItemAstralBow", source, &BTreeSet::new()
        ).expect("stack cooldown use should be recovered");
        assert!(plan.use_requires_bar_hidden);
        assert_eq!(plan.stack_cooldown_millis, Some(750));
        assert_eq!(plan.cooldown_ticks, 0);

        let generated = generate_held_item_java("com.example", "HeldAstralBow", &plan, &[]);
        assert!(generated.contains("public boolean isBarVisible(ItemStack stack)"));
        assert!(generated.contains("public int getBarWidth(ItemStack stack)"));
        assert!(generated.contains("getLong(\"lastUse\")"));
        assert!(generated.contains("putLong(\"lastUse\", System.currentTimeMillis())"));
        assert!(generated.contains("if (!(true && !this.isBarVisible(stack)))"));
        assert!(!generated.contains("player.getCooldowns().addCooldown(this"));
    }

    #[test]
    fn preserves_unique_astral_bow_projectile_inside_held_cooldown_wrapper() {
        let source = r#"
            public class ItemAstralBow extends ItemCooldown {
                public ActionResult<ItemStack> onItemRightClick(World world, EntityPlayer player, EnumHand hand) {
                    ItemStack stack = player.getHeldItem(hand);
                    if (!this.showDurabilityBar(stack)) {
                        if (!world.isRemote) {
                            EntityAstralShot shot = new EntityAstralShot(world, player);
                            shot.setThrower(player);
                            shot.func_184538_a(player, player.field_70125_A, player.field_70177_z,
                                    0.0F, 1.0F, 0.0F);
                            world.spawnEntity(shot);
                        }
                        stack.getTagCompound().setLong("lastUse", System.currentTimeMillis());
                    }
                    return super.onItemRightClick(world, player, hand);
                }
                protected int getCooldown() { return 750; }
            }
        "#;
        let plan = source_held_plan(
            "astral_bow", "ItemAstralBow", source, &BTreeSet::new()
        ).expect("Astral Bow held cooldown should be recovered");
        assert!(plan.use_requires_bar_hidden);
        assert_eq!(plan.stack_cooldown_millis, Some(750));

        let projectile = LegacyHeldProjectileUse {
            mode_tag: None,
            variants: Vec::new(),
            projectile_registry_name: "astral_shot".to_owned(),
            generated_projectile_class: "ConvertedProjectileEntityAstralShot".to_owned(),
            shot_count: 1,
            pitch_offset: 0.0,
            velocity: 1.0,
            inaccuracy: 0.0,
            return_behavior: None,
        };
        let generated = generate_held_item_java_with_projectile(
            "com.example", "HeldItemAstralBow", &plan, &[], Some(&projectile)
        );
        assert!(generated.contains("import com.example.entity.ConvertedProjectileEntityAstralShot;"));
        assert!(generated.contains("import com.example.registry.ModEntities;"));
        assert!(generated.contains("if (!(true && !this.isBarVisible(stack)))"));
        assert!(generated.contains("ModEntities.PROJECTILE_ASTRAL_SHOT.get(), player, level"));
        assert!(generated.contains(
            "projectile.shootFromRotation(\n                    player, player.getXRot(), player.getYRot(), 0.0F, 1.0F, 0.0F"
        ));
        assert!(generated.contains("level.addFreshEntity(projectile);"));
        assert!(generated.contains("customData.putLong(\"lastUse\", System.currentTimeMillis())"));
    }

    #[test]
    fn returning_held_projectiles_lock_and_restore_the_original_trident_stack() {
        let source = r#"
            public class ItemInfinityTridentMK1 extends ItemCooldown {
                public ActionResult<ItemStack> onItemRightClick(World world, EntityPlayer player, EnumHand hand) {
                    ItemStack stack = player.getHeldItem(hand);
                    if (!this.showDurabilityBar(stack)) {
                        EntityInfinityTrident trident = new EntityInfinityTrident(world, player);
                        trident.func_184538_a(player, player.rotationPitch, player.rotationYaw, 0.0F, 2.5F, 0.0F);
                        world.spawnEntity(trident);
                        stack.getTagCompound().setLong("lastUse", System.currentTimeMillis());
                    }
                    return super.onItemRightClick(world, player, hand);
                }
                protected int getCooldown() { return 500; }
            }
        "#;
        let plan = source_held_plan(
            "infinity_trident_mk1", "ItemInfinityTridentMK1", source, &BTreeSet::new()
        ).expect("trident use should produce a held-item plan");
        let projectile = LegacyHeldProjectileUse {
            mode_tag: None,
            variants: Vec::new(),
            projectile_registry_name: "infinity_trident".to_owned(),
            generated_projectile_class: "ConvertedProjectileEntityInfinityTrident".to_owned(),
            shot_count: 1,
            pitch_offset: 0.0,
            velocity: 2.5,
            inaccuracy: 0.0,
            return_behavior: Some(LegacyHeldProjectileReturn {
                item_lock_tag: "empty_data".to_owned(),
                return_item_id: "lostinfinity:infinity_trident_mk1".to_owned(),
                return_distance: 1.5,
                initial_speed: 0.8,
                maximum_speed: 1.8,
                speed_increment: 0.05,
                flight_timeout_ticks: Some(1200),
                essence_tag: Some("essence".to_owned()),
            }),
        };
        let generated = generate_held_item_java_with_projectile(
            "com.example", "HeldItemInfinityTridentMk1", &plan, &[], Some(&projectile)
        );
        assert!(!generated.contains("import com.example.registry.ModItems;"));
        assert!(generated.contains("if (returnData.getInt(\"empty_data\") != 0) return InteractionResultHolder.fail(stack);"));
        assert!(generated.contains("returnData.putString(\"modport_return_id\", java.util.UUID.randomUUID().toString());"));
        assert!(generated.contains("stack.set(DataComponents.CUSTOM_MODEL_DATA, new CustomModelData(1));"));
        assert!(generated.contains("projectile.setReturnItem(\"lostinfinity:infinity_trident_mk1\");"));
        assert!(generated.contains("projectile.setReturnStackId(stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag().getString(\"modport_return_id\"));"));
        assert!(generated.contains("projectile.setEssence(stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag().getInt(\"essence\"));"));
    }

    #[test]
    fn generates_mode_selected_projectile_launches_with_variant_volley_counts() {
        let source = r#"
            public class ItemModeBow extends ItemCooldown {
                public ActionResult<ItemStack> onItemRightClick(World world, EntityPlayer player, EnumHand hand) {
                    ItemStack stack = player.getHeldItem(hand);
                    if (!this.showDurabilityBar(stack)) {
                        stack.getTagCompound().setLong("lastUse", System.currentTimeMillis());
                    }
                    return super.onItemRightClick(world, player, hand);
                }
                protected int getCooldown() { return 500; }
            }
        "#;
        let plan = source_held_plan(
            "mode_bow", "ItemModeBow", source, &BTreeSet::new()
        ).expect("cooldown held-item wrapper");
        let projectile = LegacyHeldProjectileUse {
            mode_tag: Some("elements_data".to_owned()),
            variants: vec![
                LegacyHeldProjectileVariant {
                    mode_value: 0,
                    mode_operator: "==".to_owned(),
                    upgraded: false,
                    stack_integer_updates: Vec::new(),
                    projectile_registry_name: "elementium_air".to_owned(),
                    generated_projectile_class: "ConvertedProjectileEntityElementiumAir".to_owned(),
                    shot_count: 1,
                    pitch_offset: 0.0,
                    velocity: 4.0,
                    inaccuracy: 0.0,
                    return_behavior: None,
                },
                LegacyHeldProjectileVariant {
                    mode_value: 1,
                    mode_operator: "==".to_owned(),
                    upgraded: false,
                    stack_integer_updates: Vec::new(),
                    projectile_registry_name: "elementium_water".to_owned(),
                    generated_projectile_class: "ConvertedProjectileEntityElementiumWater".to_owned(),
                    shot_count: 8,
                    pitch_offset: 0.0,
                    velocity: 2.0,
                    inaccuracy: 8.0,
                    return_behavior: None,
                },
            ],
            projectile_registry_name: "elementium_air".to_owned(),
            generated_projectile_class: "ConvertedProjectileEntityElementiumAir".to_owned(),
            shot_count: 1,
            pitch_offset: 0.0,
            velocity: 4.0,
            inaccuracy: 0.0,
            return_behavior: None,
        };
        let generated = generate_held_item_java_with_projectile(
            "com.example", "HeldItemModeBow", &plan, &[], Some(&projectile)
        );
        assert!(generated.contains("import com.example.entity.ConvertedProjectileEntityElementiumAir;"));
        assert!(generated.contains("import com.example.entity.ConvertedProjectileEntityElementiumWater;"));
        assert!(generated.contains("switch (projectileModeData.getInt(\"elements_data\"))"));
        assert!(generated.contains("case 0 -> {"));
        assert!(generated.contains("case 1 -> {"));
        assert!(generated.contains("for (int shotIndex = 0; shotIndex < 8; shotIndex++)"));
        assert!(generated.contains("ModEntities.PROJECTILE_ELEMENTIUM_WATER.get()"));
        assert!(generated.contains("player, player.getXRot(), player.getYRot(), 0.0F, 2.0F, 8.0F"));
    }

    #[test]
    fn generates_threshold_selected_trident_projectiles_and_preserves_upgrade_state() {
        let source = r#"
            public class ItemThresholdTrident extends ItemCooldown {
                public ActionResult<ItemStack> onItemRightClick(World world, EntityPlayer player, EnumHand hand) {
                    if (!this.showDurabilityBar(player.getHeldItem(hand))) {
                        player.getHeldItem(hand).getTagCompound().setLong("lastUse", System.currentTimeMillis());
                    }
                    return super.onItemRightClick(world, player, hand);
                }
                protected int getCooldown() { return 500; }
            }
        "#;
        let plan = source_held_plan(
            "infinity_trident_mk2", "ItemThresholdTrident", source, &BTreeSet::new()
        ).expect("trident cooldown use plan");
        let returning = LegacyHeldProjectileReturn {
            item_lock_tag: "empty_data".to_owned(),
            return_item_id: "lostinfinity:infinity_trident_mk2".to_owned(),
            return_distance: 1.5,
            initial_speed: 0.8,
            maximum_speed: 1.8,
            speed_increment: 0.05,
            flight_timeout_ticks: Some(1200),
            essence_tag: None,
        };
        let projectile = LegacyHeldProjectileUse {
            mode_tag: Some("essence".to_owned()),
            variants: vec![
                LegacyHeldProjectileVariant {
                    mode_value: 10,
                    mode_operator: ">=".to_owned(),
                    upgraded: false,
                    stack_integer_updates: vec![("essence".to_owned(), 0)],
                    projectile_registry_name: "infinity_trident_mk2".to_owned(),
                    generated_projectile_class: "ConvertedProjectileEntityInfinityTridentMK2".to_owned(),
                    shot_count: 1,
                    pitch_offset: 0.0,
                    velocity: 2.0,
                    inaccuracy: 0.0,
                    return_behavior: Some(returning.clone()),
                },
                LegacyHeldProjectileVariant {
                    mode_value: 10,
                    mode_operator: "<".to_owned(),
                    upgraded: true,
                    stack_integer_updates: Vec::new(),
                    projectile_registry_name: "infinity_trident".to_owned(),
                    generated_projectile_class: "ConvertedProjectileEntityInfinityTrident".to_owned(),
                    shot_count: 1,
                    pitch_offset: 0.0,
                    velocity: 2.0,
                    inaccuracy: 0.0,
                    return_behavior: Some(returning),
                },
            ],
            projectile_registry_name: "infinity_trident_mk2".to_owned(),
            generated_projectile_class: "ConvertedProjectileEntityInfinityTridentMK2".to_owned(),
            shot_count: 1,
            pitch_offset: 0.0,
            velocity: 2.0,
            inaccuracy: 0.0,
            return_behavior: None,
        };
        let generated = generate_held_item_java_with_projectile(
            "com.example", "HeldItemThresholdTrident", &plan, &[], Some(&projectile)
        );
        assert!(generated.contains(r#"projectileModeData.getInt("essence") >= 10"#));
        assert!(generated.contains(r#"projectileModeData.getInt("essence") < 10"#));
        assert!(generated.contains("projectile.setUpgraded();"));
        assert!(generated.contains(r#"launchData.putInt("essence", 0);"#));
        assert!(generated.contains("CustomData.of(launchData)"));
        assert!(generated.contains(r#"projectile.setReturnItem("lostinfinity:infinity_trident_mk2");"#));
        assert!(generated.contains(r#"returnData.getInt("empty_data") != 0"#));
    }

    #[test]
    fn uses_inherited_item_cooldown_default_and_rejects_dynamic_or_complex_durations() {
        let inherited = r#"
            public class ItemInheritedCooldown extends ItemCooldown {
                public boolean onItemRightClick(World world, EntityPlayer player, EnumHand hand) {
                    ItemStack stack = player.getHeldItem(hand);
                    if (!this.showDurabilityBar(stack)) {
                        stack.getTagCompound().setLong("lastUse", System.currentTimeMillis());
                    }
                    return true;
                }
            }
        "#;
        let plan = source_held_plan(
            "inherited_cooldown", "ItemInheritedCooldown", inherited, &BTreeSet::new()
        ).expect("inherited default cooldown should be recovered");
        assert_eq!(plan.stack_cooldown_millis, Some(5_000));

        let dynamic = inherited.replace(
            "public class ItemInheritedCooldown extends ItemCooldown {",
            "public class ItemInheritedCooldown extends ItemCooldown { private int cooldown = 5000; protected int getCooldown() { return this.cooldown; }"
        );
        let plan = source_held_plan(
            "dynamic_cooldown", "ItemInheritedCooldown", &dynamic, &BTreeSet::new()
        ).expect("dynamic cooldown item should keep its normal use plan");
        assert_eq!(plan.stack_cooldown_millis, None);

        let complex = inherited.replace(
            "public class ItemInheritedCooldown extends ItemCooldown {",
            "public class ItemInheritedCooldown extends ItemCooldown { protected boolean hasSimpleCooldown() { return false; }"
        );
        let plan = source_held_plan(
            "complex_cooldown", "ItemInheritedCooldown", &complex, &BTreeSet::new()
        ).expect("complex cooldown item should keep its normal use plan");
        assert_eq!(plan.stack_cooldown_millis, None);
    }


    #[test]
    fn recovers_only_unambiguous_source_can_continue_using_predicates() {
        let source = r#"
            public class SameItemContinuation extends Item {
                public boolean canContinueUsing(ItemStack oldStack, ItemStack newStack) {
                    return oldStack.getItem() == newStack.getItem();
                }
            }
        "#;
        let plan = source_held_plan(
            "same_item_continuation", "SameItemContinuation", source, &BTreeSet::new()
        ).expect("same-item continuation method should create an item plan");
        assert_eq!(plan.can_continue_using.as_deref(), Some("same_item"));
        let java = generate_held_item_java(
            "com.example", "SameItemContinuationItem", &plan, &[]
        );
        assert!(java.contains("public boolean canContinueUsing(ItemStack oldStack, ItemStack newStack)"));
        assert!(java.contains("return oldStack.getItem() == newStack.getItem();"));

        let constant_source = r#"
            public class NeverContinue extends Item {
                protected boolean canContinueUsing(ItemStack previous, ItemStack replacement) {
                    return false;
                }
            }
        "#;
        let constant = source_held_plan(
            "never_continue", "NeverContinue", constant_source, &BTreeSet::new()
        ).expect("constant continuation predicate should be recovered");
        assert_eq!(constant.can_continue_using.as_deref(), Some("always_false"));
        assert!(generate_held_item_java(
            "com.example", "NeverContinueItem", &constant, &[]
        ).contains("return false;"));

        let dynamic_source = r#"
            public class DynamicContinuation extends Item {
                public boolean canContinueUsing(ItemStack oldStack, ItemStack newStack) {
                    return oldStack.getItem() == newStack.getItem()
                        && oldStack.getMetadata() == newStack.getMetadata();
                }
            }
        "#;
        assert!(source_held_plan(
            "dynamic_continue", "DynamicContinuation", dynamic_source, &BTreeSet::new()
        ).is_none(), "state-sensitive continuation must not be reduced to item identity");
    }

    #[test]
    fn starts_active_use_only_when_legacy_use_handler_sets_active_hand() {
        let charging_source = r#"
            public class ItemChargedWeapon extends Item {
                public ActionResult<ItemStack> func_77659_a(World world, EntityPlayer player, EnumHand hand) {
                    player.func_184598_c(hand);
                    return new ActionResult<ItemStack>(EnumActionResult.SUCCESS, player.getHeldItem(hand));
                }
                public int func_77626_a(ItemStack stack) { return 72000; }
                public EnumAction func_77661_b(ItemStack stack) { return EnumAction.BOW; }
            }
        "#;
        let plan = source_held_plan(
            "charged_weapon", "ItemChargedWeapon", charging_source, &BTreeSet::new()
        ).expect("explicit active-use source should be recovered");
        assert!(plan.use_starts_active_use);
        assert_eq!(plan.use_duration_ticks, Some(72_000));
        assert_eq!(plan.use_animation.as_deref(), Some("BOW"));
        let generated = generate_held_item_java(
            "com.example", "HeldChargedWeapon", &plan, &[]
        );
        assert!(generated.contains("player.startUsingItem(hand);"));
        assert!(generated.contains("player.startUsingItem(hand);\n        if (!level.isClientSide())"));
        assert!(generated.contains("public int getUseDuration(ItemStack stack, LivingEntity entity)"));
        assert!(generated.contains("return 72000;"));

        let ordinary_source = r#"
            public class ItemImmediateWeapon extends Item {
                public ActionResult<ItemStack> func_77659_a(World world, EntityPlayer player, EnumHand hand) {
                    player.playSound(SoundInit.WEAPON, 1.0F, 1.0F);
                    return new ActionResult<ItemStack>(EnumActionResult.SUCCESS, player.getHeldItem(hand));
                }
            }
        "#;
        let ordinary = source_held_plan(
            "immediate_weapon", "ItemImmediateWeapon", ordinary_source, &BTreeSet::new()
        ).expect("ordinary right-click behavior should still be recovered");
        assert!(!ordinary.use_starts_active_use);
        let ordinary_java = generate_held_item_java(
            "com.example", "HeldImmediateWeapon", &ordinary, &[]
        );
        assert!(!ordinary_java.contains("player.startUsingItem(hand);"));

        let dynamic_duration_source = r#"
            public class ItemDynamicCharge extends Item {
                public ActionResult<ItemStack> func_77659_a(World world, EntityPlayer player, EnumHand hand) {
                    player.func_184598_c(hand);
                    return new ActionResult<ItemStack>(EnumActionResult.SUCCESS, player.getHeldItem(hand));
                }
                public int func_77626_a(ItemStack stack) { return stack.getCount(); }
            }
        "#;
        assert!(source_held_plan(
            "dynamic_charge", "ItemDynamicCharge", dynamic_duration_source, &BTreeSet::new()
        ).is_none(), "do not emit a zero-duration active-use session when the legacy duration is dynamic");
    }

    #[test]
    fn discovers_generic_use_only_weapon_state_and_stack_interactions() {
        let source = r#"
            public class ItemChargedWeapon extends Item {
                public ActionResult<ItemStack> func_77659_a(World world, EntityPlayer player, EnumHand hand) {
                    ItemStack stack = player.getHeldItem(hand);
                    NBTTagCompound data = stack.getTagCompound();
                    if (player.isSneaking()) {
                        data.setBoolean("charged", !data.getBoolean("charged"));
                        data.setInteger("mode", data.getInteger("mode") + 1);
                        if (data.getInteger("mode") >= 4) data.setInteger("mode", 0);
                        stack.setTagCompound(data);
                    }
                    stack.damageItem(2, player);
                    stack.stackSize--;
                    return ActionResult.SUCCESS;
                }
            }
        "#;
        let plan = source_held_plan("charged_weapon", "ItemChargedWeapon", source, &BTreeSet::new())
            .expect("ordinary item use handler should be recovered without IHeldTick");
        assert_eq!(plan.use_toggle_boolean_tag.as_deref(), Some("charged"));
        assert_eq!(plan.use_integer_mode_tag.as_deref(), Some("mode"));
        assert_eq!(plan.use_integer_mode_step, 1);
        assert_eq!(plan.use_integer_mode_wrap, Some((4, true)));
        assert!(plan.use_consumes_item);
        assert!(plan.use_requires_sneaking);
        assert_eq!(plan.use_damage_amount, 2);
        let generated = generate_held_item_java("com.example", "HeldChargedWeapon", &plan, &[]);
        assert!(generated.contains("&& player.isShiftKeyDown()"));
        assert!(generated.contains("return InteractionResultHolder.pass(stack);"));
        assert!(generated.contains("player.getCooldowns().isOnCooldown(this) || !(true && player.isShiftKeyDown())"));
        assert!(generated.contains("? !customData.getBoolean(\"charged\") : true;"));
        assert!(generated.contains("customData.putBoolean(\"charged\", enabled)"));
        assert!(generated.contains("customData.putInt(\"mode\", modeValue)"));
        assert!(generated.contains("stack.shrink(1)"));
        assert!(generated.contains("stack.hurtAndBreak(2, player, LivingEntity.getSlotForHand(hand))"));
        assert!(generated.contains("Mode: "));
    }

    #[test]
    fn recovers_source_item_use_requiring_player_not_to_sneak() {
        let source = r#"
            public class ItemNotSneakingUse extends Item {
                public ActionResult<ItemStack> onItemRightClick(World world, EntityPlayer player, EnumHand hand) {
                    ItemStack stack = player.getHeldItem(hand);
                    if (player.isSneaking()) return ActionResult.PASS;
                    stack.shrink(1);
                    return ActionResult.SUCCESS;
                }
            }
        "#;
        let plan = source_held_plan(
            "not_sneaking_use", "ItemNotSneakingUse", source, &BTreeSet::new()
        ).expect("right-click use should be recovered");
        assert!(!plan.use_requires_sneaking);
        assert!(plan.use_requires_not_sneaking);
        let generated = generate_held_item_java(
            "com.example", "HeldNotSneakingUse", &plan, &[]
        );
        assert!(generated.contains("&& !player.isShiftKeyDown()"));
        assert!(generated.contains("return InteractionResultHolder.pass(stack);"));
    }

    #[test]
    fn generates_held_item_nbt_counter_updates_from_ihheldtick() {
        let source = r#"
            public class ItemHeldCharge extends Item implements IHeldTick {
                public void heldTick(EntityPlayer player, EnumHand hand, ItemStack stack) {
                    if (stack.getTagCompound().getBoolean("cycling_style")
                            && player.ticksExisted % 5 == 0) {
                        NBTTagCompound data = stack.getTagCompound();
                        data.setInteger("charges", data.getInteger("charges") + 1);
                        stack.setTagCompound(data);
                    }
                }
            }
        "#;
        let plan = source_held_plan(
            "held_charge", "ItemHeldCharge", source, &BTreeSet::new()
        ).expect("IHeldTick state updates should produce a held-item plan");
        let tick = plan.held_state_tick.as_ref().expect("held state tick should be recovered");
        assert_eq!(tick.integer_tag.as_deref(), Some("charges"));
        assert_eq!(tick.integer_step, 1);
        assert_eq!(tick.interval_ticks, 5);
        assert_eq!(tick.required_boolean_tag.as_deref(), Some("cycling_style"));
        assert_eq!(tick.required_boolean_value, Some(true));
        let generated = generate_held_item_java(
            "com.example", "HeldItemHeldCharge", &plan, &[]
        );
        assert!(generated.contains("public void heldTick(Player player, InteractionHand hand, ItemStack stack)"));
        assert!(generated.contains("player.tickCount % 5 == 0"));
        assert!(generated.contains("heldState.getBoolean(\"cycling_style\")"));
        assert!(generated.contains("heldState.putInt(\"charges\", heldValue)"));
        assert!(generated.contains("new CustomModelData(heldValue)"));
    }

    #[test]
    fn recovers_negative_held_tick_boolean_guard_through_nbt_accessor_chain() {
        let body = r#"
            if (!stack.getTagCompound().getBoolean("cycling_style")) {
                NBTTagCompound data = stack.getTagCompound();
                data.setInteger("charges", data.getInteger("charges") + 1);
            }
        "#;
        assert_eq!(
            source_tick_boolean_guard(body, None, Some("charges")).unwrap(),
            Some(("cycling_style".to_owned(), false))
        );
    }

    #[test]
    fn ignores_unrelated_boolean_condition_when_recovering_held_tick_counter() {
        let body = r#"
            if (stack.getTagCompound().getBoolean("sound_enabled")) {
                player.playSound(SoundInit.HEART_BEAT, 1.0F, 1.0F);
            }
            if (player.ticksExisted % 5 == 0) {
                NBTTagCompound data = stack.getTagCompound();
                data.setInteger("charges", data.getInteger("charges") + 1);
            }
        "#;
        let plan = source_tick_state_plan_from_body(body)
            .expect("independent counter update should still be recovered");
        assert_eq!(plan.integer_tag.as_deref(), Some("charges"));
        assert_eq!(plan.required_boolean_tag, None);
        assert_eq!(plan.required_boolean_value, None);
    }

    #[test]
    fn ties_held_tick_boolean_guard_to_the_branch_that_mutates_state() {
        let body = r#"
            if (stack.getTagCompound().getBoolean("cycling_style")
                    && player.ticksExisted % 5 == 0) {
                NBTTagCompound data = stack.getTagCompound();
                data.setInteger("charges", data.getInteger("charges") + 1);
            }
        "#;
        let plan = source_tick_state_plan_from_body(body)
            .expect("guarded counter should be recovered");
        assert_eq!(plan.required_boolean_tag.as_deref(), Some("cycling_style"));
        assert_eq!(plan.required_boolean_value, Some(true));
    }

    #[test]
    fn rejects_held_tick_state_when_boolean_guard_is_ambiguous() {
        let body = r#"
            NBTTagCompound data = stack.getTagCompound();
            if (data.getBoolean("cycling_style") || player.ticksExisted % 5 == 0) {
                data.setInteger("charges", data.getInteger("charges") + 1);
            }
        "#;
        assert!(source_tick_state_plan_from_body(body).is_none());
    }

    #[test]
    fn rejects_held_tick_state_when_boolean_read_is_not_a_guard() {
        let body = r#"
            NBTTagCompound data = stack.getTagCompound();
            boolean cycling = data.getBoolean("cycling_style");
            if (player.ticksExisted % 5 == 0) {
                data.setInteger("charges", data.getInteger("charges") + 1);
            }
        "#;
        assert!(source_tick_state_plan_from_body(body).is_none());
    }

    #[test]
    fn ignores_compiled_boolean_branch_that_does_not_write_held_state() {
        use crate::bytecode::{ClassFile, ConstantPoolEntry, decode_instructions};

        let mut pool = vec![None; 15];
        pool[1] = Some(ConstantPoolEntry::Utf8("net/minecraft/nbt/NBTTagCompound".into()));
        pool[2] = Some(ConstantPoolEntry::Class { name_index: 1 });
        pool[3] = Some(ConstantPoolEntry::Utf8("getBoolean".into()));
        pool[4] = Some(ConstantPoolEntry::Utf8("(Ljava/lang/String;)Z".into()));
        pool[5] = Some(ConstantPoolEntry::NameAndType { name_index: 3, descriptor_index: 4 });
        pool[6] = Some(ConstantPoolEntry::Methodref { class_index: 2, name_and_type_index: 5 });
        pool[7] = Some(ConstantPoolEntry::Utf8("sound_enabled".into()));
        pool[8] = Some(ConstantPoolEntry::String { string_index: 7 });
        pool[9] = Some(ConstantPoolEntry::Utf8("putInteger".into()));
        pool[10] = Some(ConstantPoolEntry::Utf8("(Ljava/lang/String;I)V".into()));
        pool[11] = Some(ConstantPoolEntry::NameAndType { name_index: 9, descriptor_index: 10 });
        pool[12] = Some(ConstantPoolEntry::Methodref { class_index: 2, name_and_type_index: 11 });
        pool[13] = Some(ConstantPoolEntry::Utf8("charges".into()));
        pool[14] = Some(ConstantPoolEntry::String { string_index: 13 });
        let class = ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 0,
            this_class: 2,
            super_class: 0,
            interfaces: vec![],
            constant_pool: pool,
            fields: vec![],
            methods: vec![],
            attributes: vec![],
            bootstrap_methods: vec![],
        };

        // The boolean controls a separate sound branch. The counter write is
        // after the branch target and therefore is not gated by this flag.
        let instructions = decode_instructions(&[
            0x2b, 0x12, 0x08, 0xb6, 0x00, 0x06,
            0x99, 0x00, 0x04,
            0x00,
            0x2b, 0x12, 0x0e, 0x04, 0xb6, 0x00, 0x0c, 0xb1
        ]).expect("decode unrelated boolean branch");
        assert_eq!(
            compiled_tick_boolean_guard(&class, &instructions, None, Some("charges")).unwrap(),
            None
        );
    }

    #[test]
    fn recognizes_compiled_boolean_branch_that_contains_held_state_write() {
        use crate::bytecode::{ClassFile, ConstantPoolEntry, decode_instructions};

        let mut pool = vec![None; 15];
        pool[1] = Some(ConstantPoolEntry::Utf8("net/minecraft/nbt/NBTTagCompound".into()));
        pool[2] = Some(ConstantPoolEntry::Class { name_index: 1 });
        pool[3] = Some(ConstantPoolEntry::Utf8("getBoolean".into()));
        pool[4] = Some(ConstantPoolEntry::Utf8("(Ljava/lang/String;)Z".into()));
        pool[5] = Some(ConstantPoolEntry::NameAndType { name_index: 3, descriptor_index: 4 });
        pool[6] = Some(ConstantPoolEntry::Methodref { class_index: 2, name_and_type_index: 5 });
        pool[7] = Some(ConstantPoolEntry::Utf8("cycling_style".into()));
        pool[8] = Some(ConstantPoolEntry::String { string_index: 7 });
        pool[9] = Some(ConstantPoolEntry::Utf8("putInteger".into()));
        pool[10] = Some(ConstantPoolEntry::Utf8("(Ljava/lang/String;I)V".into()));
        pool[11] = Some(ConstantPoolEntry::NameAndType { name_index: 9, descriptor_index: 10 });
        pool[12] = Some(ConstantPoolEntry::Methodref { class_index: 2, name_and_type_index: 11 });
        pool[13] = Some(ConstantPoolEntry::Utf8("characters_data".into()));
        pool[14] = Some(ConstantPoolEntry::String { string_index: 13 });
        let class = ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 0,
            this_class: 2,
            super_class: 0,
            interfaces: vec![],
            constant_pool: pool,
            fields: vec![],
            methods: vec![],
            attributes: vec![],
            bootstrap_methods: vec![],
        };

        let instructions = decode_instructions(&[
            0x2b, 0x12, 0x08, 0xb6, 0x00, 0x06,
            0x99, 0x00, 0x0a,
            0x2b, 0x12, 0x0e, 0x04, 0xb6, 0x00, 0x0c,
            0xb1
        ]).expect("decode guarded state write");
        assert_eq!(
            compiled_tick_boolean_guard(&class, &instructions, None, Some("characters_data")).unwrap(),
            Some(("cycling_style".to_owned(), true))
        );
    }

    #[test]
    fn compiled_inventory_fallback_rejects_conditional_bytecode() {
        use crate::bytecode::decode_instructions;

        let straight_line = decode_instructions(&[0x00, 0x04, 0x60, 0xb1])
            .expect("decode straight-line update");
        assert!(compiled_state_tick_fallback_is_unconditional(&[straight_line]));

        let if_branch = decode_instructions(&[0x1a, 0x99, 0x00, 0x04, 0x00, 0xb1])
            .expect("decode conditional update");
        assert!(!compiled_state_tick_fallback_is_unconditional(&[if_branch]));

        let null_branch = decode_instructions(&[0x2a, 0xc6, 0x00, 0x04, 0x00, 0xb1])
            .expect("decode null-guarded update");
        assert!(!compiled_state_tick_fallback_is_unconditional(&[null_branch]));

        let switch_branch = vec![Instruction {
            offset: 0,
            opcode: 0xaa,
            mnemonic: "tableswitch",
            operands: Vec::new(),
        }];
        assert!(!compiled_state_tick_fallback_is_unconditional(&[switch_branch]));
        assert!(!compiled_state_tick_fallback_is_unconditional(&[]));
    }

    #[test]
    fn compiled_delegated_stack_size_decrements_drive_use_and_finish_consumption() {
        use crate::bytecode::{CodeAttribute, ConstantPoolEntry, MemberInfo};

        let mut pool = vec![None; 15];
        pool[1] = Some(ConstantPoolEntry::Utf8("test/ItemCompiledDecrementHelper".into()));
        pool[2] = Some(ConstantPoolEntry::Class { name_index: 1 });
        pool[3] = Some(ConstantPoolEntry::Utf8("consumeUse".into()));
        pool[4] = Some(ConstantPoolEntry::Utf8("()V".into()));
        pool[5] = Some(ConstantPoolEntry::NameAndType { name_index: 3, descriptor_index: 4 });
        pool[6] = Some(ConstantPoolEntry::Methodref { class_index: 2, name_and_type_index: 5 });
        pool[7] = Some(ConstantPoolEntry::Utf8("consumeFinish".into()));
        pool[8] = Some(ConstantPoolEntry::NameAndType { name_index: 7, descriptor_index: 4 });
        pool[9] = Some(ConstantPoolEntry::Methodref { class_index: 2, name_and_type_index: 8 });
        pool[10] = Some(ConstantPoolEntry::Utf8("stackSize".into()));
        pool[11] = Some(ConstantPoolEntry::Utf8("I".into()));
        pool[12] = Some(ConstantPoolEntry::NameAndType { name_index: 10, descriptor_index: 11 });
        pool[13] = Some(ConstantPoolEntry::Utf8("net/minecraft/item/ItemStack".into()));
        pool[14] = Some(ConstantPoolEntry::Class { name_index: 13 });
        pool.push(Some(ConstantPoolEntry::Fieldref { class_index: 14, name_and_type_index: 12 }));

        let method = |name: &str, code: Vec<u8>| MemberInfo {
            name: name.to_owned(),
            descriptor: "()V".to_owned(),
            code: Some(CodeAttribute { code, ..CodeAttribute::default() }),
            ..MemberInfo::default()
        };
        let decrement_stack = vec![
            0x2a,                   // aload_0
            0x59,                   // dup
            0xb4, 0x00, 0x0f,        // getfield ItemStack.stackSize
            0x04,                   // iconst_1
            0x64,                   // isub
            0xb5, 0x00, 0x0f,        // putfield ItemStack.stackSize
            0xb1,                   // return
        ];
        let class = ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 1,
            this_class: 2,
            super_class: 0,
            interfaces: Vec::new(),
            constant_pool: pool,
            fields: Vec::new(),
            methods: vec![
                method("onItemRightClick", vec![0x2a, 0xb6, 0x00, 0x06, 0xb1]),
                method("consumeUse", decrement_stack.clone()),
                method("onItemUseFinish", vec![0x2a, 0xb6, 0x00, 0x09, 0xb1]),
                method("consumeFinish", decrement_stack),
            ],
            attributes: Vec::new(),
            bootstrap_methods: Vec::new(),
        };

        let plan = compiled_held_plan(
            &class, "compiled_decrement_helper", "ItemCompiledDecrementHelper", &BTreeSet::new()
        ).expect("delegated stack-size mutations should recover the held item plan");
        assert!(plan.use_consumes_item);
        assert_eq!(plan.use_consume_count, 1);
        assert!(plan.finish_consumes_item);
        assert_eq!(plan.finish_consume_count, 1);

        let java = generate_held_item_java(
            "com.example", "HeldCompiledDecrementHelper", &plan, &[]
        );
        assert!(java.contains("public InteractionResultHolder<ItemStack> use(Level level, Player player, InteractionHand hand)"));
        assert!(java.contains("stack.shrink(1)"));
        assert!(java.contains("public ItemStack finishUsingItem(ItemStack stack, Level level, LivingEntity entity)"));
        assert_eq!(java.matches("stack.shrink(1)").count(), 2);
    }


    #[test]
    fn recovers_straight_line_compiled_tick_and_early_release_effects() {
        use crate::bytecode::{ClassFile, CodeAttribute, ConstantPoolEntry, MemberInfo};

        let mut pool = vec![None; 30];
        pool[1] = Some(ConstantPoolEntry::Utf8("test/ItemCompiledLifecycle".into()));
        pool[2] = Some(ConstantPoolEntry::Class { name_index: 1 });
        pool[3] = Some(ConstantPoolEntry::Utf8("net/minecraft/potion/PotionInit".into()));
        pool[4] = Some(ConstantPoolEntry::Class { name_index: 3 });
        pool[5] = Some(ConstantPoolEntry::Utf8("UNLEASHING".into()));
        pool[6] = Some(ConstantPoolEntry::Utf8("Lnet/minecraft/potion/Potion;".into()));
        pool[7] = Some(ConstantPoolEntry::NameAndType { name_index: 5, descriptor_index: 6 });
        pool[8] = Some(ConstantPoolEntry::Fieldref { class_index: 4, name_and_type_index: 7 });
        pool[9] = Some(ConstantPoolEntry::Utf8("net/minecraft/potion/PotionEffect".into()));
        pool[10] = Some(ConstantPoolEntry::Class { name_index: 9 });
        pool[11] = Some(ConstantPoolEntry::Utf8("<init>".into()));
        pool[12] = Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/potion/Potion;II)V".into()));
        pool[13] = Some(ConstantPoolEntry::NameAndType { name_index: 11, descriptor_index: 12 });
        pool[14] = Some(ConstantPoolEntry::Methodref { class_index: 10, name_and_type_index: 13 });
        pool[15] = Some(ConstantPoolEntry::Utf8("net/minecraft/entity/EntityLivingBase".into()));
        pool[16] = Some(ConstantPoolEntry::Class { name_index: 15 });
        pool[17] = Some(ConstantPoolEntry::Utf8("addPotionEffect".into()));
        pool[18] = Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/potion/PotionEffect;)V".into()));
        pool[19] = Some(ConstantPoolEntry::NameAndType { name_index: 17, descriptor_index: 18 });
        pool[20] = Some(ConstantPoolEntry::Methodref { class_index: 16, name_and_type_index: 19 });
        pool[21] = Some(ConstantPoolEntry::Utf8("net/minecraft/item/ItemStack".into()));
        pool[22] = Some(ConstantPoolEntry::Class { name_index: 21 });
        pool[23] = Some(ConstantPoolEntry::Utf8("shrink".into()));
        pool[24] = Some(ConstantPoolEntry::Utf8("(I)V".into()));
        pool[25] = Some(ConstantPoolEntry::NameAndType { name_index: 23, descriptor_index: 24 });
        pool[26] = Some(ConstantPoolEntry::Methodref { class_index: 22, name_and_type_index: 25 });
        pool[27] = Some(ConstantPoolEntry::Utf8("PHASED".into()));
        pool[28] = Some(ConstantPoolEntry::NameAndType { name_index: 27, descriptor_index: 6 });
        pool[29] = Some(ConstantPoolEntry::Fieldref { class_index: 4, name_and_type_index: 28 });

        let add_effect = vec![
            0x2c,                         // aload_2: EntityLivingBase receiver
            0xbb, 0x00, 0x0a,             // new PotionEffect
            0x59,                         // dup
            0xb2, 0x00, 0x08,             // getstatic PotionInit.UNLEASHING
            0x11, 0x00, 0xc8,             // sipush 200
            0x05,                         // iconst_2
            0xb7, 0x00, 0x0e,             // invokespecial PotionEffect.<init>
            0xb6, 0x00, 0x14,             // invokevirtual addPotionEffect
            0x2c,                         // aload_2: EntityLivingBase receiver
            0xbb, 0x00, 0x0a,             // new PotionEffect
            0x59,                         // dup
            0xb2, 0x00, 0x1d,             // getstatic PotionInit.PHASED
            0x10, 0x50,                   // bipush 80
            0x03,                         // iconst_0
            0xb7, 0x00, 0x0e,             // invokespecial PotionEffect.<init>
            0xb6, 0x00, 0x14,             // invokevirtual addPotionEffect
            0xb1,                         // return
        ];
        let tick = MemberInfo {
            name: "onUsingTick".to_owned(),
            descriptor: "(Lnet/minecraft/item/ItemStack;Lnet/minecraft/entity/EntityLivingBase;I)V".to_owned(),
            code: Some(CodeAttribute { code: add_effect.clone(), ..CodeAttribute::default() }),
            ..MemberInfo::default()
        };
        let mut release_code = add_effect[..add_effect.len() - 1].to_vec();
        release_code.extend_from_slice(&[
            0x2b,                         // aload_1: ItemStack
            0x06,                         // iconst_3
            0xb6, 0x00, 0x1a,             // invokevirtual ItemStack.shrink
            0xb1,
        ]);
        let release = MemberInfo {
            name: "onPlayerStoppedUsing".to_owned(),
            descriptor: "(Lnet/minecraft/item/ItemStack;Lnet/minecraft/world/World;Lnet/minecraft/entity/EntityLivingBase;I)V".to_owned(),
            code: Some(CodeAttribute { code: release_code, ..CodeAttribute::default() }),
            ..MemberInfo::default()
        };
        let mut finish_code = add_effect.clone();
        finish_code[0] = 0x2d; // aload_3: EntityLivingBase receiver
        finish_code.pop();
        finish_code.extend_from_slice(&[
            0x2b, // aload_1: original ItemStack return value
            0xb0, // areturn
        ]);
        let finish = MemberInfo {
            name: "onItemUseFinish".to_owned(),
            descriptor: "(Lnet/minecraft/item/ItemStack;Lnet/minecraft/world/World;Lnet/minecraft/entity/EntityLivingBase;)Lnet/minecraft/item/ItemStack;".to_owned(),
            code: Some(CodeAttribute { code: finish_code, ..CodeAttribute::default() }),
            ..MemberInfo::default()
        };
        let class = ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 1,
            this_class: 2,
            super_class: 0,
            interfaces: Vec::new(),
            constant_pool: pool,
            fields: Vec::new(),
            methods: vec![tick, release, finish],
            attributes: Vec::new(),
            bootstrap_methods: Vec::new(),
        };
        let effects = BTreeSet::from(["UNLEASHING".to_owned(), "PHASED".to_owned()]);

        let tick_plan = compiled_use_tick_plan(&class, &class.methods[0], &effects)
            .expect("compiled straight-line onUsingTick should be recovered");
        assert_eq!(tick_plan.effects.len(), 2);
        assert_eq!(tick_plan.effects[0].effect_field, "UNLEASHING");
        assert_eq!(tick_plan.effects[0].duration_ticks, 200);
        assert_eq!(tick_plan.effects[0].amplifier, 2);
        assert_eq!(tick_plan.effects[1].effect_field, "PHASED");
        assert_eq!(tick_plan.effects[1].duration_ticks, 80);
        assert_eq!(tick_plan.effects[1].amplifier, 0);
        assert_eq!(tick_plan.interval_ticks, None);

        let release_plan = compiled_release_using_plan(&class, &class.methods[1], &effects)
            .expect("compiled early-release callback should be recovered");
        assert_eq!(release_plan.effects.len(), 2);
        assert!(release_plan.consumes_item);
        assert_eq!(release_plan.consume_count, 3);
        assert_eq!(release_plan.time_left_threshold, None);

        let finish_plan = compiled_held_plan(
            &class, "compiled_finish", "ItemCompiledFinish", &effects
        ).expect("compiled finish-use effects should be linked to the generated item");
        assert_eq!(finish_plan.finish_effects.len(), 2);
        assert_eq!(finish_plan.finish_effects[0].effect_field, "UNLEASHING");
        assert_eq!(finish_plan.finish_effects[1].effect_field, "PHASED");
        let generated = generate_held_item_java(
            "com.example", "HeldCompiledFinish", &finish_plan, &[]
        );
        let finish_method = generated.split("public ItemStack finishUsingItem")
            .nth(1).expect("generated finish-use method");
        assert_eq!(finish_method.matches("entity.addEffect(new MobEffectInstance").count(), 2);
    }

    #[test]
    fn recovers_compiled_early_release_literal_time_left_guard() {
        use crate::bytecode::{ClassFile, CodeAttribute, ConstantPoolEntry, MemberInfo};

        let mut pool = vec![None; 27];
        pool[1] = Some(ConstantPoolEntry::Utf8("test/ItemCompiledThresholdRelease".into()));
        pool[2] = Some(ConstantPoolEntry::Class { name_index: 1 });
        pool[3] = Some(ConstantPoolEntry::Utf8("net/minecraft/potion/PotionInit".into()));
        pool[4] = Some(ConstantPoolEntry::Class { name_index: 3 });
        pool[5] = Some(ConstantPoolEntry::Utf8("UNLEASHING".into()));
        pool[6] = Some(ConstantPoolEntry::Utf8("Lnet/minecraft/potion/Potion;".into()));
        pool[7] = Some(ConstantPoolEntry::NameAndType { name_index: 5, descriptor_index: 6 });
        pool[8] = Some(ConstantPoolEntry::Fieldref { class_index: 4, name_and_type_index: 7 });
        pool[9] = Some(ConstantPoolEntry::Utf8("net/minecraft/potion/PotionEffect".into()));
        pool[10] = Some(ConstantPoolEntry::Class { name_index: 9 });
        pool[11] = Some(ConstantPoolEntry::Utf8("<init>".into()));
        pool[12] = Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/potion/Potion;II)V".into()));
        pool[13] = Some(ConstantPoolEntry::NameAndType { name_index: 11, descriptor_index: 12 });
        pool[14] = Some(ConstantPoolEntry::Methodref { class_index: 10, name_and_type_index: 13 });
        pool[15] = Some(ConstantPoolEntry::Utf8("net/minecraft/entity/EntityLivingBase".into()));
        pool[16] = Some(ConstantPoolEntry::Class { name_index: 15 });
        pool[17] = Some(ConstantPoolEntry::Utf8("addPotionEffect".into()));
        pool[18] = Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/potion/PotionEffect;)V".into()));
        pool[19] = Some(ConstantPoolEntry::NameAndType { name_index: 17, descriptor_index: 18 });
        pool[20] = Some(ConstantPoolEntry::Methodref { class_index: 16, name_and_type_index: 19 });
        pool[21] = Some(ConstantPoolEntry::Utf8("net/minecraft/item/ItemStack".into()));
        pool[22] = Some(ConstantPoolEntry::Class { name_index: 21 });
        pool[23] = Some(ConstantPoolEntry::Utf8("shrink".into()));
        pool[24] = Some(ConstantPoolEntry::Utf8("(I)V".into()));
        pool[25] = Some(ConstantPoolEntry::NameAndType { name_index: 23, descriptor_index: 24 });
        pool[26] = Some(ConstantPoolEntry::Methodref { class_index: 22, name_and_type_index: 25 });

        let effect = vec![
            0x2c, 0xbb, 0x00, 0x0a, 0x59, 0xb2, 0x00, 0x08,
            0x11, 0x00, 0xc8, 0x05, 0xb7, 0x00, 0x0e, 0xb6, 0x00, 0x14,
        ];
        let mut release_code = vec![
            0x15, 0x04,       // iload 4: legacy timeLeft argument
            0x10, 0x08,       // bipush 8
            0xa3, 0x00, 0x1a, // if_icmpgt -> skip the guarded action
        ];
        release_code.extend_from_slice(&effect);
        release_code.extend_from_slice(&[
            0x2b,             // aload_1: callback ItemStack
            0x05,             // iconst_2
            0xb6, 0x00, 0x1a, // ItemStack.shrink(2)
            0xb1,             // return (branch target)
        ]);
        let release = MemberInfo {
            name: "onPlayerStoppedUsing".to_owned(),
            descriptor: "(Lnet/minecraft/item/ItemStack;Lnet/minecraft/world/World;Lnet/minecraft/entity/EntityLivingBase;I)V".to_owned(),
            code: Some(CodeAttribute { code: release_code, ..CodeAttribute::default() }),
            ..MemberInfo::default()
        };
        let class = ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 1,
            this_class: 2,
            super_class: 0,
            interfaces: Vec::new(),
            constant_pool: pool,
            fields: Vec::new(),
            methods: vec![release.clone()],
            attributes: Vec::new(),
            bootstrap_methods: Vec::new(),
        };
        let effects = BTreeSet::from(["UNLEASHING".to_owned()]);
        let item_plan = compiled_held_plan(
            &class, "compiled_threshold_release", "ItemCompiledThresholdRelease", &effects
        ).expect("compiled threshold release should produce an item plan");
        let release_plan = item_plan.release_using.as_ref().expect("release plan");
        assert_eq!(release_plan.effects.len(), 1);
        assert_eq!(release_plan.effects[0].effect_field, "UNLEASHING");
        assert!(release_plan.consumes_item);
        assert_eq!(release_plan.consume_count, 2);
        assert_eq!(release_plan.time_left_operator.as_deref(), Some("<="));
        assert_eq!(release_plan.time_left_threshold, Some(8));

        let generated = generate_held_item_java(
            "com.example", "HeldCompiledThresholdRelease", &item_plan, &[]
        );
        assert!(generated.contains("if (timeLeft <= 8) {"));
        assert!(generated.contains("ModEffects.EFFECT_UNLEASHING"));
        assert!(generated.contains("stack.shrink(2)"));

        let mut wrong_argument = release;
        wrong_argument.code.as_mut().unwrap().code[1] = 0x03;
        assert!(compiled_release_using_plan(&class, &wrong_argument, &effects).is_none());
    }

    #[test]
    fn recovers_compiled_modulo_held_use_tick_cadence() {
        use crate::bytecode::{ClassFile, CodeAttribute, ConstantPoolEntry, MemberInfo};

        let mut pool = vec![None; 21];
        pool[1] = Some(ConstantPoolEntry::Utf8("test/ItemCompiledCadence".into()));
        pool[2] = Some(ConstantPoolEntry::Class { name_index: 1 });
        pool[3] = Some(ConstantPoolEntry::Utf8("net/minecraft/potion/PotionInit".into()));
        pool[4] = Some(ConstantPoolEntry::Class { name_index: 3 });
        pool[5] = Some(ConstantPoolEntry::Utf8("UNLEASHING".into()));
        pool[6] = Some(ConstantPoolEntry::Utf8("Lnet/minecraft/potion/Potion;".into()));
        pool[7] = Some(ConstantPoolEntry::NameAndType { name_index: 5, descriptor_index: 6 });
        pool[8] = Some(ConstantPoolEntry::Fieldref { class_index: 4, name_and_type_index: 7 });
        pool[9] = Some(ConstantPoolEntry::Utf8("net/minecraft/potion/PotionEffect".into()));
        pool[10] = Some(ConstantPoolEntry::Class { name_index: 9 });
        pool[11] = Some(ConstantPoolEntry::Utf8("<init>".into()));
        pool[12] = Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/potion/Potion;II)V".into()));
        pool[13] = Some(ConstantPoolEntry::NameAndType { name_index: 11, descriptor_index: 12 });
        pool[14] = Some(ConstantPoolEntry::Methodref { class_index: 10, name_and_type_index: 13 });
        pool[15] = Some(ConstantPoolEntry::Utf8("net/minecraft/entity/EntityLivingBase".into()));
        pool[16] = Some(ConstantPoolEntry::Class { name_index: 15 });
        pool[17] = Some(ConstantPoolEntry::Utf8("addPotionEffect".into()));
        pool[18] = Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/potion/PotionEffect;)V".into()));
        pool[19] = Some(ConstantPoolEntry::NameAndType { name_index: 17, descriptor_index: 18 });
        pool[20] = Some(ConstantPoolEntry::Methodref { class_index: 16, name_and_type_index: 19 });

        let mut code = vec![
            0x1d,             // iload_3: legacy elapsed count
            0x10, 0x05,       // bipush 5
            0x70,             // irem
            0x9a, 0x00, 0x15, // ifne -> skip effects when cadence does not match
            0x2c,             // aload_2: EntityLivingBase receiver
            0xbb, 0x00, 0x0a, // new PotionEffect
            0x59,             // dup
            0xb2, 0x00, 0x08, // getstatic PotionInit.UNLEASHING
            0x11, 0x00, 0xc8, // sipush 200
            0x05,             // iconst_2
            0xb7, 0x00, 0x0e, // invokespecial PotionEffect.<init>
            0xb6, 0x00, 0x14, // addPotionEffect
            0xb1,             // return (branch target)
        ];
        let method = MemberInfo {
            name: "onUsingTick".to_owned(),
            descriptor: "(Lnet/minecraft/item/ItemStack;Lnet/minecraft/entity/EntityLivingBase;I)V".to_owned(),
            code: Some(CodeAttribute { code: code.clone(), ..CodeAttribute::default() }),
            ..MemberInfo::default()
        };
        let class = ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 1,
            this_class: 2,
            super_class: 0,
            interfaces: Vec::new(),
            constant_pool: pool,
            fields: Vec::new(),
            methods: vec![method.clone()],
            attributes: Vec::new(),
            bootstrap_methods: Vec::new(),
        };
        let effects = BTreeSet::from(["UNLEASHING".to_owned()]);
        let plan = compiled_use_tick_plan(&class, &method, &effects)
            .expect("compiled modulo use tick should be recovered");
        assert_eq!(plan.effects.len(), 1);
        assert_eq!(plan.interval_ticks, Some(5));

        let item_plan = compiled_held_plan(
            &class, "compiled_cadence", "ItemCompiledCadence", &effects
        ).expect("compiled use cadence should produce an item plan");
        let generated = generate_held_item_java(
            "com.example", "HeldCompiledCadence", &item_plan, &[]
        );
        assert!(generated.contains("int elapsedUseTicks = this.getUseDuration(stack, entity) - remainingUseDuration;"));
        assert!(generated.contains("if (elapsedUseTicks % 5 != 0) return;"));

        code[4] = 0x99; // IFEQ would guard the opposite cadence and is unsupported.
        let opposite = MemberInfo {
            code: Some(CodeAttribute { code, ..CodeAttribute::default() }),
            ..method.clone()
        };
        assert!(compiled_use_tick_plan(&class, &opposite, &effects).is_none());

        let mut wrong_local = method;
        wrong_local.code.as_mut().unwrap().code[0] = 0x1c; // iload_2 is not elapsed count.
        assert!(compiled_use_tick_plan(&class, &wrong_local, &effects).is_none());
    }

    #[test]
    fn rejects_compiled_lifecycle_callbacks_with_control_flow() {
        use crate::bytecode::{ClassFile, CodeAttribute, ConstantPoolEntry, MemberInfo};

        let mut pool = vec![None; 2];
        pool[1] = Some(ConstantPoolEntry::Utf8("test/ItemConditionalCompiledTick".into()));
        let method = MemberInfo {
            name: "onUsingTick".to_owned(),
            descriptor: "(Lnet/minecraft/item/ItemStack;Lnet/minecraft/entity/EntityLivingBase;I)V".to_owned(),
            code: Some(CodeAttribute {
                // ifeq branches are deliberately not flattened into an
                // unconditional compiled callback plan.
                code: vec![0x03, 0x99, 0x00, 0x04, 0xb1],
                ..CodeAttribute::default()
            }),
            ..MemberInfo::default()
        };
        let class = ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 1,
            this_class: 0,
            super_class: 0,
            interfaces: Vec::new(),
            constant_pool: pool,
            fields: Vec::new(),
            methods: vec![method],
            attributes: Vec::new(),
            bootstrap_methods: Vec::new(),
        };
        assert!(compiled_use_tick_plan(
            &class, &class.methods[0], &BTreeSet::from(["UNLEASHING".to_owned()])
        ).is_none());
    }

    #[test]
    fn recovers_straight_line_entity_item_interaction_effects_consumption_and_result() {
        let source = r#"
            public class ItemEntityInteractor extends Item {
                public boolean itemInteractionForEntity(ItemStack stack, EntityPlayer player,
                        EntityLivingBase target, EnumHand hand) {
                    target.addPotionEffect(new PotionEffect(PotionInit.UNLEASHING, 200, 2));
                    player.addPotionEffect(new PotionEffect(PotionInit.PHASED, 80, 0));
                    stack.damageItem(1, player);
                    stack.shrink(2);
                    return true;
                }
            }
        "#;
        let effects = BTreeSet::from(["UNLEASHING".to_owned(), "PHASED".to_owned()]);
        let plan = source_held_plan(
            "entity_interactor", "ItemEntityInteractor", source, &effects
        ).expect("entity interaction should create a held item plan");
        let interaction = plan.entity_interaction.as_ref().expect("entity interaction plan");
        assert!(interaction.succeeds);
        assert_eq!(interaction.target_effects.len(), 1);
        assert_eq!(interaction.target_effects[0].effect_field, "UNLEASHING");
        assert_eq!(interaction.player_effects.len(), 1);
        assert_eq!(interaction.player_effects[0].effect_field, "PHASED");
        assert!(interaction.consumes_item);
        assert_eq!(interaction.consume_count, 2);
        assert_eq!(interaction.damage_amount, 1);

        let generated = generate_held_item_java(
            "com.example", "HeldEntityInteractor", &plan, &[]
        );
        assert!(generated.contains(
            "public InteractionResult interactLivingEntity(ItemStack stack, Player player, LivingEntity target, InteractionHand hand)"
        ));
        assert!(generated.contains("target.addEffect(new MobEffectInstance(ModEffects.EFFECT_UNLEASHING, 200, 2))"));
        assert!(generated.contains("player.addEffect(new MobEffectInstance(ModEffects.EFFECT_PHASED, 80, 0))"));
        assert!(generated.contains("stack.hurtAndBreak(1, player, LivingEntity.getSlotForHand(hand))"));
        assert!(generated.contains("stack.shrink(2)"));
        assert!(generated.contains("return InteractionResult.SUCCESS;"));
    }

    #[test]
    fn recovers_entity_interaction_effects_and_consumption_from_local_helper() {
        let source = r#"
            public class ItemEntityHelper extends Item {
                public boolean itemInteractionForEntity(ItemStack stack, EntityPlayer player,
                        EntityLivingBase target, EnumHand hand) {
                    applyEntityEffects(target, player, stack);
                    return true;
                }
                private void applyEntityEffects(EntityLivingBase victim, EntityPlayer wielder, ItemStack held) {
                    victim.addPotionEffect(new PotionEffect(PotionInit.UNLEASHING, 200, 2));
                    wielder.addPotionEffect(new PotionEffect(PotionInit.PHASED, 80, 0));
                    held.shrink(2);
                }
            }
        "#;
        let effects = BTreeSet::from(["UNLEASHING".to_owned(), "PHASED".to_owned()]);
        let plan = source_held_plan(
            "entity_helper", "ItemEntityHelper", source, &effects
        ).expect("delegated entity-use actions should be recovered");
        let interaction = plan.entity_interaction.as_ref().unwrap();
        assert!(interaction.succeeds);
        assert_eq!(interaction.target_effects[0].effect_field, "UNLEASHING");
        assert_eq!(interaction.player_effects[0].effect_field, "PHASED");
        assert_eq!(interaction.consume_count, 2);
        let java = generate_held_item_java(
            "com.example", "HeldEntityHelper", &plan, &[]
        );
        assert!(java.contains("target.addEffect(new MobEffectInstance(ModEffects.EFFECT_UNLEASHING, 200, 2))"));
        assert!(java.contains("player.addEffect(new MobEffectInstance(ModEffects.EFFECT_PHASED, 80, 0))"));
        assert!(java.contains("stack.shrink(2)"));
    }

    #[test]
    fn preserves_legacy_stack_size_decrement_in_entity_interaction() {
        let source = r#"
            public class ItemEntityStackSize extends Item {
                public boolean itemInteractionForEntity(ItemStack stack, EntityPlayer player,
                        EntityLivingBase target, EnumHand hand) {
                    stack.stackSize -= 3;
                    return true;
                }
            }
        "#;
        let plan = source_held_plan(
            "entity_stack_size", "ItemEntityStackSize", source, &BTreeSet::new()
        ).expect("legacy stackSize decrement should be adapted");
        let interaction = plan.entity_interaction.as_ref().unwrap();
        assert!(interaction.consumes_item);
        assert_eq!(interaction.consume_count, 3);
        let java = generate_held_item_java(
            "com.example", "HeldEntityStackSize", &plan, &[]
        );
        assert!(java.contains("stack.shrink(3)"));
    }

    #[test]
    fn preserves_entity_item_interaction_pass_and_rejects_conditional_callbacks() {
        let false_source = r#"
            public class ItemEntityPass extends Item {
                public boolean itemInteractionForEntity(ItemStack stack, EntityPlayer player,
                        EntityLivingBase target, EnumHand hand) {
                    return false;
                }
            }
        "#;
        let false_plan = source_held_plan(
            "entity_pass", "ItemEntityPass", false_source, &BTreeSet::new()
        ).expect("explicit PASS callback should be retained");
        assert!(!false_plan.entity_interaction.as_ref().unwrap().succeeds);
        let false_java = generate_held_item_java(
            "com.example", "HeldEntityPass", &false_plan, &[]
        );
        assert!(false_java.contains("return InteractionResult.PASS;"));

        let conditional = r#"
            public class ItemConditionalEntityUse extends Item {
                public boolean itemInteractionForEntity(ItemStack stack, EntityPlayer player,
                        EntityLivingBase target, EnumHand hand) {
                    if (target.isAlive()) {
                        return true;
                    }
                    return false;
                }
            }
        "#;
        assert!(source_item_entity_interaction(
            conditional, &BTreeSet::new()
        ).is_none(), "conditional success/PASS must not become unconditional");
    }

    #[test]
    fn recovers_compiled_entity_interaction_literal_result_and_stack_consumption() {
        use crate::bytecode::{ClassFile, CodeAttribute, ConstantPoolEntry, MemberInfo};

        let mut pool = vec![None; 9];
        pool[1] = Some(ConstantPoolEntry::Utf8("test/ItemCompiledEntityPass".into()));
        pool[2] = Some(ConstantPoolEntry::Class { name_index: 1 });
        pool[3] = Some(ConstantPoolEntry::Utf8("net/minecraft/item/ItemStack".into()));
        pool[4] = Some(ConstantPoolEntry::Class { name_index: 3 });
        pool[5] = Some(ConstantPoolEntry::Utf8("shrink".into()));
        pool[6] = Some(ConstantPoolEntry::Utf8("(I)V".into()));
        pool[7] = Some(ConstantPoolEntry::NameAndType { name_index: 5, descriptor_index: 6 });
        pool[8] = Some(ConstantPoolEntry::Methodref { class_index: 4, name_and_type_index: 7 });

        let method = MemberInfo {
            name: "itemInteractionForEntity".to_owned(),
            descriptor: "(Lnet/minecraft/item/ItemStack;Lnet/minecraft/entity/player/EntityPlayer;Lnet/minecraft/entity/EntityLivingBase;Lnet/minecraft/util/EnumHand;)Z".to_owned(),
            code: Some(CodeAttribute {
                code: vec![
                    0x2b,                 // aload_1: ItemStack
                    0x05,                 // iconst_2
                    0xb6, 0x00, 0x08,     // invokevirtual ItemStack.shrink
                    0x03,                 // iconst_0
                    0xac,                 // ireturn false
                ],
                ..CodeAttribute::default()
            }),
            ..MemberInfo::default()
        };
        let class = ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 1,
            this_class: 2,
            super_class: 0,
            interfaces: Vec::new(),
            constant_pool: pool,
            fields: Vec::new(),
            methods: vec![method],
            attributes: Vec::new(),
            bootstrap_methods: Vec::new(),
        };
        let plan = compiled_held_plan(
            &class, "compiled_entity_pass", "ItemCompiledEntityPass", &BTreeSet::new()
        ).expect("compiled literal-result callback should create a held-item plan");
        let interaction = plan.entity_interaction.as_ref().expect("compiled entity interaction plan");
        assert!(!interaction.succeeds);
        assert!(interaction.consumes_item);
        assert_eq!(interaction.consume_count, 2);
        let generated = generate_held_item_java(
            "com.example", "HeldCompiledEntityPass", &plan, &[]
        );
        assert!(generated.contains("stack.shrink(2)"));
        assert!(generated.contains("return InteractionResult.PASS;"));

        // Also cover the old compiled field mutation form, with no method
        // invocation at all: stack.stackSize -= 2; return false.
        let mut field_pool = vec![None; 13];
        field_pool[1] = Some(ConstantPoolEntry::Utf8("test/ItemCompiledEntityFieldPass".into()));
        field_pool[2] = Some(ConstantPoolEntry::Class { name_index: 1 });
        field_pool[3] = Some(ConstantPoolEntry::Utf8("net/minecraft/item/ItemStack".into()));
        field_pool[4] = Some(ConstantPoolEntry::Class { name_index: 3 });
        field_pool[5] = Some(ConstantPoolEntry::Utf8("stackSize".into()));
        field_pool[6] = Some(ConstantPoolEntry::Utf8("I".into()));
        field_pool[7] = Some(ConstantPoolEntry::NameAndType { name_index: 5, descriptor_index: 6 });
        field_pool[8] = Some(ConstantPoolEntry::Fieldref { class_index: 4, name_and_type_index: 7 });
        let field_method = MemberInfo {
            name: "itemInteractionForEntity".to_owned(),
            descriptor: "(Lnet/minecraft/item/ItemStack;Lnet/minecraft/entity/player/EntityPlayer;Lnet/minecraft/entity/EntityLivingBase;Lnet/minecraft/util/EnumHand;)Z".to_owned(),
            code: Some(CodeAttribute {
                code: vec![
                    0x2b,                 // aload_1: ItemStack
                    0x59,                 // dup
                    0xb4, 0x00, 0x08,     // getfield stackSize
                    0x05,                 // iconst_2
                    0x64,                 // isub
                    0xb5, 0x00, 0x08,     // putfield stackSize
                    0x03,                 // iconst_0
                    0xac,                 // ireturn false
                ],
                ..CodeAttribute::default()
            }),
            ..MemberInfo::default()
        };
        let field_class = ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 1,
            this_class: 2,
            super_class: 0,
            interfaces: Vec::new(),
            constant_pool: field_pool,
            fields: Vec::new(),
            methods: vec![field_method],
            attributes: Vec::new(),
            bootstrap_methods: Vec::new(),
        };
        let field_plan = compiled_item_entity_interaction(
            &field_class, &field_class.methods[0], &BTreeSet::new()
        ).expect("compiled stackSize decrement should be recovered without a method call");
        assert!(!field_plan.succeeds);
        assert!(field_plan.consumes_item);
        assert_eq!(field_plan.consume_count, 2);
    }

    #[test]
    fn routes_compiled_entity_item_potion_effects_to_their_actual_receivers() {
        use crate::bytecode::{ClassFile, CodeAttribute, ConstantPoolEntry, MemberInfo};

        let mut pool = vec![None; 24];
        pool[1] = Some(ConstantPoolEntry::Utf8("test/ItemCompiledEntityEffects".into()));
        pool[2] = Some(ConstantPoolEntry::Class { name_index: 1 });
        pool[3] = Some(ConstantPoolEntry::Utf8("net/minecraft/potion/PotionInit".into()));
        pool[4] = Some(ConstantPoolEntry::Class { name_index: 3 });
        pool[5] = Some(ConstantPoolEntry::Utf8("UNLEASHING".into()));
        pool[6] = Some(ConstantPoolEntry::Utf8("Lnet/minecraft/potion/Potion;".into()));
        pool[7] = Some(ConstantPoolEntry::NameAndType { name_index: 5, descriptor_index: 6 });
        pool[8] = Some(ConstantPoolEntry::Fieldref { class_index: 4, name_and_type_index: 7 });
        pool[9] = Some(ConstantPoolEntry::Utf8("net/minecraft/potion/PotionEffect".into()));
        pool[10] = Some(ConstantPoolEntry::Class { name_index: 9 });
        pool[11] = Some(ConstantPoolEntry::Utf8("<init>".into()));
        pool[12] = Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/potion/Potion;II)V".into()));
        pool[13] = Some(ConstantPoolEntry::NameAndType { name_index: 11, descriptor_index: 12 });
        pool[14] = Some(ConstantPoolEntry::Methodref { class_index: 10, name_and_type_index: 13 });
        pool[15] = Some(ConstantPoolEntry::Utf8("net/minecraft/entity/EntityLivingBase".into()));
        pool[16] = Some(ConstantPoolEntry::Class { name_index: 15 });
        pool[17] = Some(ConstantPoolEntry::Utf8("addPotionEffect".into()));
        pool[18] = Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/potion/PotionEffect;)V".into()));
        pool[19] = Some(ConstantPoolEntry::NameAndType { name_index: 17, descriptor_index: 18 });
        pool[20] = Some(ConstantPoolEntry::Methodref { class_index: 16, name_and_type_index: 19 });
        pool[21] = Some(ConstantPoolEntry::Utf8("PHASED".into()));
        pool[22] = Some(ConstantPoolEntry::NameAndType { name_index: 21, descriptor_index: 6 });
        pool[23] = Some(ConstantPoolEntry::Fieldref { class_index: 4, name_and_type_index: 22 });

        let method = MemberInfo {
            name: "itemInteractionForEntity".to_owned(),
            descriptor: "(Lnet/minecraft/item/ItemStack;Lnet/minecraft/entity/player/EntityPlayer;Lnet/minecraft/entity/EntityLivingBase;Lnet/minecraft/util/EnumHand;)Z".to_owned(),
            code: Some(CodeAttribute {
                code: vec![
                    0x2d,                         // aload_3: target receiver
                    0xbb, 0x00, 0x0a,             // new PotionEffect
                    0x59,                         // dup
                    0xb2, 0x00, 0x08,             // getstatic PotionInit.UNLEASHING
                    0x11, 0x00, 0xc8,             // sipush 200
                    0x05,                         // iconst_2
                    0xb7, 0x00, 0x0e,             // invokespecial PotionEffect.<init>
                    0xb6, 0x00, 0x14,             // invokevirtual addPotionEffect
                    0x2c,                         // aload_2: player receiver
                    0xbb, 0x00, 0x0a,             // new PotionEffect
                    0x59,                         // dup
                    0xb2, 0x00, 0x17,             // getstatic PotionInit.PHASED
                    0x10, 0x50,                   // bipush 80
                    0x03,                         // iconst_0
                    0xb7, 0x00, 0x0e,             // invokespecial PotionEffect.<init>
                    0xb6, 0x00, 0x14,             // invokevirtual addPotionEffect
                    0x04,                         // iconst_1
                    0xac,                         // ireturn true
                ],
                ..CodeAttribute::default()
            }),
            ..MemberInfo::default()
        };
        let class = ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 1,
            this_class: 2,
            super_class: 0,
            interfaces: Vec::new(),
            constant_pool: pool,
            fields: Vec::new(),
            methods: vec![method],
            attributes: Vec::new(),
            bootstrap_methods: Vec::new(),
        };
        let effect_fields = BTreeSet::from(["UNLEASHING".to_owned(), "PHASED".to_owned()]);
        let plan = compiled_held_plan(
            &class, "compiled_entity_effects", "ItemCompiledEntityEffects", &effect_fields
        ).expect("compiled entity-use potion applications should be recovered");
        let interaction = plan.entity_interaction.as_ref().unwrap();
        assert!(interaction.succeeds);
        assert_eq!(interaction.target_effects.len(), 1);
        assert_eq!(interaction.target_effects[0].effect_field, "UNLEASHING");
        assert_eq!(interaction.target_effects[0].duration_ticks, 200);
        assert_eq!(interaction.player_effects.len(), 1);
        assert_eq!(interaction.player_effects[0].effect_field, "PHASED");
        assert_eq!(interaction.player_effects[0].duration_ticks, 80);
        let generated = generate_held_item_java(
            "com.example", "HeldCompiledEntityEffects", &plan, &[]
        );
        assert!(generated.contains("target.addEffect(new MobEffectInstance(ModEffects.EFFECT_UNLEASHING, 200, 2))"));
        assert!(generated.contains("player.addEffect(new MobEffectInstance(ModEffects.EFFECT_PHASED, 80, 0))"));
        assert!(generated.contains("return InteractionResult.SUCCESS;"));
    }

    #[test]
    fn recovers_compiled_entity_interaction_fixed_durability_damage() {
        use crate::bytecode::{ClassFile, CodeAttribute, ConstantPoolEntry, MemberInfo};

        let mut pool = vec![None; 9];
        pool[1] = Some(ConstantPoolEntry::Utf8("test/ItemCompiledEntityDamage".into()));
        pool[2] = Some(ConstantPoolEntry::Class { name_index: 1 });
        pool[3] = Some(ConstantPoolEntry::Utf8("net/minecraft/item/ItemStack".into()));
        pool[4] = Some(ConstantPoolEntry::Class { name_index: 3 });
        pool[5] = Some(ConstantPoolEntry::Utf8("damageItem".into()));
        pool[6] = Some(ConstantPoolEntry::Utf8("(ILnet/minecraft/entity/player/EntityPlayer;)V".into()));
        pool[7] = Some(ConstantPoolEntry::NameAndType { name_index: 5, descriptor_index: 6 });
        pool[8] = Some(ConstantPoolEntry::Methodref { class_index: 4, name_and_type_index: 7 });

        let method = MemberInfo {
            name: "itemInteractionForEntity".to_owned(),
            descriptor: "(Lnet/minecraft/item/ItemStack;Lnet/minecraft/entity/player/EntityPlayer;Lnet/minecraft/entity/EntityLivingBase;Lnet/minecraft/util/EnumHand;)Z".to_owned(),
            code: Some(CodeAttribute {
                code: vec![
                    0x2b,                 // aload_1: ItemStack receiver
                    0x04,                 // iconst_1: fixed damage
                    0x2c,                 // aload_2: EntityPlayer argument
                    0xb6, 0x00, 0x08,     // invokevirtual ItemStack.damageItem
                    0x04,                 // iconst_1
                    0xac,                 // ireturn true
                ],
                ..CodeAttribute::default()
            }),
            ..MemberInfo::default()
        };
        let class = ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 1,
            this_class: 2,
            super_class: 0,
            interfaces: Vec::new(),
            constant_pool: pool,
            fields: Vec::new(),
            methods: vec![method],
            attributes: Vec::new(),
            bootstrap_methods: Vec::new(),
        };
        let plan = compiled_held_plan(
            &class, "compiled_entity_damage", "ItemCompiledEntityDamage", &BTreeSet::new()
        ).expect("compiled entity durability callback should create a held-item plan");
        let interaction = plan.entity_interaction.as_ref().unwrap();
        assert!(interaction.succeeds);
        assert_eq!(interaction.damage_amount, 1);
        assert!(!interaction.consumes_item);
        let generated = generate_held_item_java(
            "com.example", "HeldCompiledEntityDamage", &plan, &[]
        );
        assert!(generated.contains(
            "stack.hurtAndBreak(1, player, LivingEntity.getSlotForHand(hand))"
        ));
        assert!(generated.contains("return InteractionResult.SUCCESS;"));
    }

    #[test]
    fn recovers_source_hit_entity_effects_durability_consumption_and_result() {
        let source = r#"
            public class ItemVenomBlade extends ItemSword {
                public boolean hitEntity(ItemStack stack, EntityLivingBase target,
                        EntityLivingBase attacker) {
                    target.addPotionEffect(new PotionEffect(PotionInit.VENOM, 160, 2));
                    attacker.addPotionEffect(new PotionEffect(PotionInit.PHASED, 80, 0));
                    stack.damageItem(1, attacker);
                    stack.shrink(2);
                    return true;
                }
            }
        "#;
        let effects = BTreeSet::from(["VENOM".to_owned(), "PHASED".to_owned()]);
        let plan = source_held_plan(
            "venom_blade", "ItemVenomBlade", source, &effects
        ).expect("hitEntity callback should create a held item plan");
        let hit = plan.hit_entity.as_ref().expect("post-hit item callback plan");
        assert!(hit.succeeds);
        assert_eq!(hit.target_effects[0].effect_field, "VENOM");
        assert_eq!(hit.attacker_effects[0].effect_field, "PHASED");
        assert_eq!(hit.damage_amount, 1);
        assert!(hit.consumes_item);
        assert_eq!(hit.consume_count, 2);
        let generated = generate_held_item_java(
            "com.example", "HeldVenomBlade", &plan, &[]
        );
        assert!(generated.contains(
            "public boolean hurtEnemy(ItemStack stack, LivingEntity target, LivingEntity attacker)"
        ));
        assert!(generated.contains("target.addEffect(new MobEffectInstance(ModEffects.EFFECT_VENOM, 160, 2))"));
        assert!(generated.contains("attacker.addEffect(new MobEffectInstance(ModEffects.EFFECT_PHASED, 80, 0))"));
        assert!(generated.contains("stack.hurtAndBreak(1, attacker, EquipmentSlot.MAINHAND)"));
        assert!(generated.contains("stack.hurtAndBreak(1, attacker, EquipmentSlot.OFFHAND)"));
        assert!(generated.contains("stack.shrink(2)"));
        assert!(generated.contains("return true;"));
    }

    #[test]
    fn rejects_conditional_hit_entity_callbacks_without_flattening_them() {
        let source = r#"
            public class ItemConditionalHit extends Item {
                public boolean hitEntity(ItemStack stack, EntityLivingBase target,
                        EntityLivingBase attacker) {
                    if (target.isAlive()) {
                        target.addPotionEffect(new PotionEffect(PotionInit.VENOM, 160, 2));
                    }
                    return false;
                }
            }
        "#;
        assert!(source_item_hit_entity_interaction(
            source, &BTreeSet::from(["VENOM".to_owned()])
        ).is_none());
    }

    #[test]
    fn recovers_left_click_entity_cancellation_effects_consumption_and_hand_damage() {
        let source = r#"
            public class ItemEntityCancel extends Item {
                public boolean onLeftClickEntity(ItemStack stack, EntityPlayer player,
                        EntityLivingBase target) {
                    target.addPotionEffect(new PotionEffect(PotionInit.UNLEASHING, 200, 2));
                    player.addPotionEffect(new PotionEffect(PotionInit.PHASED, 80, 0));
                    stack.damageItem(1, player);
                    stack.shrink(2);
                    return true;
                }
            }
        "#;
        let effects = BTreeSet::from(["UNLEASHING".to_owned(), "PHASED".to_owned()]);
        let plan = source_held_plan(
            "entity_cancel", "ItemEntityCancel", source, &effects
        ).expect("left-click entity hook should create an item plan");
        let interaction = plan.left_click_entity.as_ref().expect("left-click plan");
        assert!(interaction.cancels_attack);
        assert_eq!(interaction.target_effects[0].effect_field, "UNLEASHING");
        assert_eq!(interaction.player_effects[0].effect_field, "PHASED");
        assert!(interaction.consumes_item);
        assert_eq!(interaction.consume_count, 2);
        assert_eq!(interaction.damage_amount, 1);
        let generated = generate_held_item_java(
            "com.example", "HeldEntityCancel", &plan, &[]
        );
        assert!(generated.contains(
            "public boolean onLeftClickEntity(ItemStack stack, Player player, Entity entity)"
        ));
        assert!(generated.contains("if (entity instanceof LivingEntity livingTarget)"));
        assert!(generated.contains("livingTarget.addEffect(new MobEffectInstance(ModEffects.EFFECT_UNLEASHING, 200, 2))"));
        assert!(generated.contains("player.addEffect(new MobEffectInstance(ModEffects.EFFECT_PHASED, 80, 0))"));
        assert!(generated.contains("stack.hurtAndBreak(1, player, EquipmentSlot.MAINHAND)"));
        assert!(generated.contains("stack.hurtAndBreak(1, player, EquipmentSlot.OFFHAND)"));
        assert!(generated.contains("stack.shrink(2)"));
        assert!(generated.contains("return true;"));
    }

    #[test]
    fn preserves_left_click_false_result_and_rejects_conditional_behavior() {
        let false_source = r#"
            public class ItemEntityPass extends Item {
                public boolean onLeftClickEntity(ItemStack stack, EntityPlayer player, Entity target) {
                    return false;
                }
            }
        "#;
        let false_plan = source_held_plan(
            "entity_left_pass", "ItemEntityPass", false_source, &BTreeSet::new()
        ).expect("literal false left-click result should be retained");
        assert!(!false_plan.left_click_entity.as_ref().unwrap().cancels_attack);
        let generated = generate_held_item_java(
            "com.example", "HeldEntityPass", &false_plan, &[]
        );
        assert!(generated.contains("public boolean onLeftClickEntity(ItemStack stack, Player player, Entity entity)"));
        assert!(generated.contains("return false;"));

        let conditional = r#"
            public class ItemConditionalEntity extends Item {
                public boolean onLeftClickEntity(ItemStack stack, EntityPlayer player, Entity target) {
                    if (target.isAlive()) return true;
                    return false;
                }
            }
        "#;
        assert!(source_item_left_click_entity_interaction(
            conditional, &BTreeSet::new()
        ).is_none(), "conditional cancel/continue paths must not be flattened");
    }

    #[test]
    fn recovers_compiled_left_click_entity_cancel_result() {
        use crate::bytecode::{ClassFile, CodeAttribute, ConstantPoolEntry, MemberInfo};
        let mut pool = vec![None; 2];
        pool[1] = Some(ConstantPoolEntry::Utf8("test/ItemCompiledLeftClick".into()));
        let method = MemberInfo {
            name: "onLeftClickEntity".to_owned(),
            descriptor: "(Lnet/minecraft/item/ItemStack;Lnet/minecraft/entity/player/EntityPlayer;Lnet/minecraft/entity/Entity;)Z".to_owned(),
            code: Some(CodeAttribute {
                code: vec![0x04, 0xac], // iconst_1; ireturn (cancel vanilla attack)
                ..CodeAttribute::default()
            }),
            ..MemberInfo::default()
        };
        let class = ClassFile {
            minor_version: 0, major_version: 52, access_flags: 1,
            this_class: 0, super_class: 0, interfaces: Vec::new(),
            constant_pool: pool, fields: Vec::new(), methods: vec![method],
            attributes: Vec::new(), bootstrap_methods: Vec::new(),
        };
        let plan = compiled_held_plan(
            &class, "compiled_left_click", "ItemCompiledLeftClick", &BTreeSet::new()
        ).expect("compiled left-click callback should create an item plan");
        assert!(plan.left_click_entity.as_ref().unwrap().cancels_attack);
        let generated = generate_held_item_java(
            "com.example", "HeldCompiledLeftClick", &plan, &[]
        );
        assert!(generated.contains("public boolean onLeftClickEntity(ItemStack stack, Player player, Entity entity)"));
        assert!(generated.contains("return true;"));
    }

    #[test]
    fn recovers_compiled_hit_entity_target_attacker_effects_and_durability() {
        use crate::bytecode::{ClassFile, CodeAttribute, ConstantPoolEntry, MemberInfo};

        let mut pool = vec![None; 32];
        pool[1] = Some(ConstantPoolEntry::Utf8("test/ItemCompiledHitEntity".into()));
        pool[2] = Some(ConstantPoolEntry::Class { name_index: 1 });
        pool[3] = Some(ConstantPoolEntry::Utf8("net/minecraft/potion/PotionInit".into()));
        pool[4] = Some(ConstantPoolEntry::Class { name_index: 3 });
        pool[5] = Some(ConstantPoolEntry::Utf8("UNLEASHING".into()));
        pool[6] = Some(ConstantPoolEntry::Utf8("Lnet/minecraft/potion/Potion;".into()));
        pool[7] = Some(ConstantPoolEntry::NameAndType { name_index: 5, descriptor_index: 6 });
        pool[8] = Some(ConstantPoolEntry::Fieldref { class_index: 4, name_and_type_index: 7 });
        pool[9] = Some(ConstantPoolEntry::Utf8("net/minecraft/potion/PotionEffect".into()));
        pool[10] = Some(ConstantPoolEntry::Class { name_index: 9 });
        pool[11] = Some(ConstantPoolEntry::Utf8("<init>".into()));
        pool[12] = Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/potion/Potion;II)V".into()));
        pool[13] = Some(ConstantPoolEntry::NameAndType { name_index: 11, descriptor_index: 12 });
        pool[14] = Some(ConstantPoolEntry::Methodref { class_index: 10, name_and_type_index: 13 });
        pool[15] = Some(ConstantPoolEntry::Utf8("net/minecraft/entity/EntityLivingBase".into()));
        pool[16] = Some(ConstantPoolEntry::Class { name_index: 15 });
        pool[17] = Some(ConstantPoolEntry::Utf8("addPotionEffect".into()));
        pool[18] = Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/potion/PotionEffect;)V".into()));
        pool[19] = Some(ConstantPoolEntry::NameAndType { name_index: 17, descriptor_index: 18 });
        pool[20] = Some(ConstantPoolEntry::Methodref { class_index: 16, name_and_type_index: 19 });
        pool[21] = Some(ConstantPoolEntry::Utf8("PHASED".into()));
        pool[22] = Some(ConstantPoolEntry::NameAndType { name_index: 21, descriptor_index: 6 });
        pool[23] = Some(ConstantPoolEntry::Fieldref { class_index: 4, name_and_type_index: 22 });
        pool[24] = Some(ConstantPoolEntry::Utf8("net/minecraft/item/ItemStack".into()));
        pool[25] = Some(ConstantPoolEntry::Class { name_index: 24 });
        pool[26] = Some(ConstantPoolEntry::Utf8("damageItem".into()));
        pool[27] = Some(ConstantPoolEntry::Utf8("(ILnet/minecraft/entity/EntityLivingBase;)V".into()));
        pool[28] = Some(ConstantPoolEntry::NameAndType { name_index: 26, descriptor_index: 27 });
        pool[29] = Some(ConstantPoolEntry::Methodref { class_index: 25, name_and_type_index: 28 });

        let method = MemberInfo {
            name: "hitEntity".to_owned(),
            descriptor: "(Lnet/minecraft/item/ItemStack;Lnet/minecraft/entity/EntityLivingBase;Lnet/minecraft/entity/EntityLivingBase;)Z".to_owned(),
            code: Some(CodeAttribute {
                code: vec![
                    0x2c,                         // aload_2: target
                    0xbb, 0x00, 0x0a,             // new PotionEffect
                    0x59,
                    0xb2, 0x00, 0x08,             // getstatic PotionInit.UNLEASHING
                    0x11, 0x00, 0xc8,             // sipush 200
                    0x05,                         // iconst_2
                    0xb7, 0x00, 0x0e,             // invokespecial PotionEffect.<init>
                    0xb6, 0x00, 0x14,             // target.addPotionEffect
                    0x2d,                         // aload_3: attacker
                    0xbb, 0x00, 0x0a,             // new PotionEffect
                    0x59,
                    0xb2, 0x00, 0x17,             // getstatic PotionInit.PHASED
                    0x10, 0x50,                   // bipush 80
                    0x03,                         // iconst_0
                    0xb7, 0x00, 0x0e,
                    0xb6, 0x00, 0x14,             // attacker.addPotionEffect
                    0x2b,                         // aload_1: stack
                    0x04,                         // iconst_1: damage
                    0x2d,                         // aload_3: attacker
                    0xb6, 0x00, 0x1d,             // ItemStack.damageItem
                    0x04,                         // iconst_1
                    0xac,                         // ireturn true
                ],
                ..CodeAttribute::default()
            }),
            ..MemberInfo::default()
        };
        let class = ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 1,
            this_class: 2,
            super_class: 0,
            interfaces: Vec::new(),
            constant_pool: pool,
            fields: Vec::new(),
            methods: vec![method],
            attributes: Vec::new(),
            bootstrap_methods: Vec::new(),
        };
        let effect_fields = BTreeSet::from(["UNLEASHING".to_owned(), "PHASED".to_owned()]);
        let plan = compiled_held_plan(
            &class, "compiled_hit_entity", "ItemCompiledHitEntity", &effect_fields
        ).expect("compiled hitEntity callback should create a held-item plan");
        let hit = plan.hit_entity.as_ref().expect("compiled post-hit plan");
        assert!(hit.succeeds);
        assert_eq!(hit.target_effects.len(), 1);
        assert_eq!(hit.target_effects[0].effect_field, "UNLEASHING");
        assert_eq!(hit.attacker_effects.len(), 1);
        assert_eq!(hit.attacker_effects[0].effect_field, "PHASED");
        assert_eq!(hit.damage_amount, 1);
        let generated = generate_held_item_java(
            "com.example", "HeldCompiledHitEntity", &plan, &[]
        );
        assert!(generated.contains("public boolean hurtEnemy(ItemStack stack, LivingEntity target, LivingEntity attacker)"));
        assert!(generated.contains("target.addEffect(new MobEffectInstance(ModEffects.EFFECT_UNLEASHING, 200, 2))"));
        assert!(generated.contains("attacker.addEffect(new MobEffectInstance(ModEffects.EFFECT_PHASED, 80, 0))"));
        assert!(generated.contains("stack.hurtAndBreak(1, attacker, EquipmentSlot.MAINHAND)"));
        assert!(generated.contains("return true;"));
    }

    #[test]
    fn inlines_one_compiled_hit_entity_void_helper_with_receiver_slots() {
        use crate::bytecode::{ClassFile, CodeAttribute, ConstantPoolEntry, MemberInfo};

        let mut pool = vec![None; 35];
        pool[1] = Some(ConstantPoolEntry::Utf8("test/ItemCompiledHitHelper".into()));
        pool[2] = Some(ConstantPoolEntry::Class { name_index: 1 });
        pool[3] = Some(ConstantPoolEntry::Utf8("net/minecraft/potion/PotionInit".into()));
        pool[4] = Some(ConstantPoolEntry::Class { name_index: 3 });
        pool[5] = Some(ConstantPoolEntry::Utf8("UNLEASHING".into()));
        pool[6] = Some(ConstantPoolEntry::Utf8("Lnet/minecraft/potion/Potion;".into()));
        pool[7] = Some(ConstantPoolEntry::NameAndType { name_index: 5, descriptor_index: 6 });
        pool[8] = Some(ConstantPoolEntry::Fieldref { class_index: 4, name_and_type_index: 7 });
        pool[9] = Some(ConstantPoolEntry::Utf8("net/minecraft/potion/PotionEffect".into()));
        pool[10] = Some(ConstantPoolEntry::Class { name_index: 9 });
        pool[11] = Some(ConstantPoolEntry::Utf8("<init>".into()));
        pool[12] = Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/potion/Potion;II)V".into()));
        pool[13] = Some(ConstantPoolEntry::NameAndType { name_index: 11, descriptor_index: 12 });
        pool[14] = Some(ConstantPoolEntry::Methodref { class_index: 10, name_and_type_index: 13 });
        pool[15] = Some(ConstantPoolEntry::Utf8("net/minecraft/entity/EntityLivingBase".into()));
        pool[16] = Some(ConstantPoolEntry::Class { name_index: 15 });
        pool[17] = Some(ConstantPoolEntry::Utf8("addPotionEffect".into()));
        pool[18] = Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/potion/PotionEffect;)V".into()));
        pool[19] = Some(ConstantPoolEntry::NameAndType { name_index: 17, descriptor_index: 18 });
        pool[20] = Some(ConstantPoolEntry::Methodref { class_index: 16, name_and_type_index: 19 });
        pool[21] = Some(ConstantPoolEntry::Utf8("PHASED".into()));
        pool[22] = Some(ConstantPoolEntry::NameAndType { name_index: 21, descriptor_index: 6 });
        pool[23] = Some(ConstantPoolEntry::Fieldref { class_index: 4, name_and_type_index: 22 });
        pool[24] = Some(ConstantPoolEntry::Utf8("net/minecraft/item/ItemStack".into()));
        pool[25] = Some(ConstantPoolEntry::Class { name_index: 24 });
        pool[26] = Some(ConstantPoolEntry::Utf8("damageItem".into()));
        pool[27] = Some(ConstantPoolEntry::Utf8("(ILnet/minecraft/entity/EntityLivingBase;)V".into()));
        pool[28] = Some(ConstantPoolEntry::NameAndType { name_index: 26, descriptor_index: 27 });
        pool[29] = Some(ConstantPoolEntry::Methodref { class_index: 25, name_and_type_index: 28 });
        pool[30] = Some(ConstantPoolEntry::Utf8("applyHitEffects".into()));
        pool[31] = Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/entity/EntityLivingBase;Lnet/minecraft/entity/EntityLivingBase;Lnet/minecraft/item/ItemStack;)V".into()));
        pool[32] = Some(ConstantPoolEntry::NameAndType { name_index: 30, descriptor_index: 31 });
        pool[33] = Some(ConstantPoolEntry::Methodref { class_index: 2, name_and_type_index: 32 });

        let root = MemberInfo {
            name: "hitEntity".to_owned(),
            descriptor: "(Lnet/minecraft/item/ItemStack;Lnet/minecraft/entity/EntityLivingBase;Lnet/minecraft/entity/EntityLivingBase;)Z".to_owned(),
            code: Some(CodeAttribute {
                code: vec![
                    0x2a,                         // aload_0: this
                    0x2c,                         // aload_2: target
                    0x2d,                         // aload_3: attacker
                    0x2b,                         // aload_1: stack
                    0xb7, 0x00, 0x21,             // invokespecial applyHitEffects
                    0x04,                         // iconst_1
                    0xac,                         // ireturn true
                ],
                ..CodeAttribute::default()
            }),
            ..MemberInfo::default()
        };
        let helper = MemberInfo {
            name: "applyHitEffects".to_owned(),
            descriptor: "(Lnet/minecraft/entity/EntityLivingBase;Lnet/minecraft/entity/EntityLivingBase;Lnet/minecraft/item/ItemStack;)V".to_owned(),
            code: Some(CodeAttribute {
                code: vec![
                    0x2b,                         // aload_1: target parameter
                    0xbb, 0x00, 0x0a,             // new PotionEffect
                    0x59,
                    0xb2, 0x00, 0x08,             // getstatic PotionInit.UNLEASHING
                    0x11, 0x00, 0xc8,
                    0x05,
                    0xb7, 0x00, 0x0e,
                    0xb6, 0x00, 0x14,             // target.addPotionEffect
                    0x2c,                         // aload_2: attacker parameter
                    0xbb, 0x00, 0x0a,
                    0x59,
                    0xb2, 0x00, 0x17,             // getstatic PotionInit.PHASED
                    0x10, 0x50,
                    0x03,
                    0xb7, 0x00, 0x0e,
                    0xb6, 0x00, 0x14,             // attacker.addPotionEffect
                    0x2d,                         // aload_3: stack parameter
                    0x04,
                    0x2c,                         // aload_2: attacker parameter
                    0xb6, 0x00, 0x1d,             // stack.damageItem(1, attacker)
                    0xb1,                         // return
                ],
                ..CodeAttribute::default()
            }),
            ..MemberInfo::default()
        };
        let class = ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 1,
            this_class: 2,
            super_class: 0,
            interfaces: Vec::new(),
            constant_pool: pool,
            fields: Vec::new(),
            methods: vec![root, helper],
            attributes: Vec::new(),
            bootstrap_methods: Vec::new(),
        };
        let effects = BTreeSet::from(["UNLEASHING".to_owned(), "PHASED".to_owned()]);
        let plan = compiled_held_plan(
            &class, "compiled_hit_helper", "ItemCompiledHitHelper", &effects
        ).expect("compiled hitEntity helper should produce a held item plan");
        let hit = plan.hit_entity.as_ref().unwrap();
        assert_eq!(hit.target_effects[0].effect_field, "UNLEASHING");
        assert_eq!(hit.attacker_effects[0].effect_field, "PHASED");
        assert_eq!(hit.damage_amount, 1);
        let generated = generate_held_item_java(
            "com.example", "HeldCompiledHitHelper", &plan, &[]
        );
        assert!(generated.contains("target.addEffect(new MobEffectInstance(ModEffects.EFFECT_UNLEASHING, 200, 2))"));
        assert!(generated.contains("attacker.addEffect(new MobEffectInstance(ModEffects.EFFECT_PHASED, 80, 0))"));
        assert!(generated.contains("stack.hurtAndBreak(1, attacker, EquipmentSlot.MAINHAND)"));
    }

    #[test]
    fn inlines_compiled_void_helpers_for_use_tick_release_and_finish() {
        use crate::bytecode::{ClassFile, CodeAttribute, ConstantPoolEntry, MemberInfo};

        let mut pool = vec![None; 41];
        pool[1] = Some(ConstantPoolEntry::Utf8("test/ItemCompiledLifecycleHelpers".into()));
        pool[2] = Some(ConstantPoolEntry::Class { name_index: 1 });
        pool[3] = Some(ConstantPoolEntry::Utf8("net/minecraft/item/ItemStack".into()));
        pool[4] = Some(ConstantPoolEntry::Class { name_index: 3 });
        pool[5] = Some(ConstantPoolEntry::Utf8("net/minecraft/world/World".into()));
        pool[6] = Some(ConstantPoolEntry::Class { name_index: 5 });
        pool[7] = Some(ConstantPoolEntry::Utf8("net/minecraft/entity/EntityLivingBase".into()));
        pool[8] = Some(ConstantPoolEntry::Class { name_index: 7 });
        pool[9] = Some(ConstantPoolEntry::Utf8("net/minecraft/potion/PotionInit".into()));
        pool[10] = Some(ConstantPoolEntry::Class { name_index: 9 });
        pool[11] = Some(ConstantPoolEntry::Utf8("UNLEASHING".into()));
        pool[12] = Some(ConstantPoolEntry::Utf8("Lnet/minecraft/potion/Potion;".into()));
        pool[13] = Some(ConstantPoolEntry::NameAndType { name_index: 11, descriptor_index: 12 });
        pool[14] = Some(ConstantPoolEntry::Fieldref { class_index: 10, name_and_type_index: 13 });
        pool[15] = Some(ConstantPoolEntry::Utf8("net/minecraft/potion/PotionEffect".into()));
        pool[16] = Some(ConstantPoolEntry::Class { name_index: 15 });
        pool[17] = Some(ConstantPoolEntry::Utf8("<init>".into()));
        pool[18] = Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/potion/Potion;II)V".into()));
        pool[19] = Some(ConstantPoolEntry::NameAndType { name_index: 17, descriptor_index: 18 });
        pool[20] = Some(ConstantPoolEntry::Methodref { class_index: 16, name_and_type_index: 19 });
        pool[21] = Some(ConstantPoolEntry::Utf8("addPotionEffect".into()));
        pool[22] = Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/potion/PotionEffect;)V".into()));
        pool[23] = Some(ConstantPoolEntry::NameAndType { name_index: 21, descriptor_index: 22 });
        pool[24] = Some(ConstantPoolEntry::Methodref { class_index: 8, name_and_type_index: 23 });
        pool[25] = Some(ConstantPoolEntry::Utf8("shrink".into()));
        pool[26] = Some(ConstantPoolEntry::Utf8("(I)V".into()));
        pool[27] = Some(ConstantPoolEntry::NameAndType { name_index: 25, descriptor_index: 26 });
        pool[28] = Some(ConstantPoolEntry::Methodref { class_index: 4, name_and_type_index: 27 });
        pool[29] = Some(ConstantPoolEntry::Utf8("applyTickEffect".into()));
        pool[30] = Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/entity/EntityLivingBase;)V".into()));
        pool[31] = Some(ConstantPoolEntry::NameAndType { name_index: 29, descriptor_index: 30 });
        pool[32] = Some(ConstantPoolEntry::Methodref { class_index: 2, name_and_type_index: 31 });
        pool[33] = Some(ConstantPoolEntry::Utf8("applyUseEffects".into()));
        pool[34] = Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/entity/EntityLivingBase;Lnet/minecraft/item/ItemStack;)V".into()));
        pool[35] = Some(ConstantPoolEntry::NameAndType { name_index: 33, descriptor_index: 34 });
        pool[36] = Some(ConstantPoolEntry::Methodref { class_index: 2, name_and_type_index: 35 });
        pool[37] = Some(ConstantPoolEntry::Utf8("applyFinishEffects".into()));
        pool[38] = Some(ConstantPoolEntry::NameAndType { name_index: 37, descriptor_index: 34 });
        pool[39] = Some(ConstantPoolEntry::Methodref { class_index: 2, name_and_type_index: 38 });

        let tick = MemberInfo {
            name: "onUsingTick".into(),
            descriptor: "(Lnet/minecraft/item/ItemStack;ILnet/minecraft/entity/EntityLivingBase;)V".into(),
            code: Some(CodeAttribute {
                code: vec![0x2a, 0x2d, 0xb7, 0x00, 0x20, 0xb1],
                ..CodeAttribute::default()
            }),
            ..MemberInfo::default()
        };
        let tick_helper = MemberInfo {
            name: "applyTickEffect".into(),
            descriptor: "(Lnet/minecraft/entity/EntityLivingBase;)V".into(),
            code: Some(CodeAttribute {
                code: vec![
                    0x2b, 0xbb, 0x00, 0x10, 0x59, 0xb2, 0x00, 0x0e,
                    0x10, 0x3c, 0x03, 0xb7, 0x00, 0x14, 0xb6, 0x00, 0x18, 0xb1,
                ],
                ..CodeAttribute::default()
            }),
            ..MemberInfo::default()
        };
        let release = MemberInfo {
            name: "onPlayerStoppedUsing".into(),
            descriptor: "(Lnet/minecraft/item/ItemStack;Lnet/minecraft/world/World;Lnet/minecraft/entity/EntityLivingBase;I)V".into(),
            code: Some(CodeAttribute {
                code: vec![0x2a, 0x2d, 0x2b, 0xb7, 0x00, 0x24, 0xb1],
                ..CodeAttribute::default()
            }),
            ..MemberInfo::default()
        };
        let finish = MemberInfo {
            name: "onItemUseFinish".into(),
            descriptor: "(Lnet/minecraft/item/ItemStack;Lnet/minecraft/world/World;Lnet/minecraft/entity/EntityLivingBase;)Lnet/minecraft/item/ItemStack;".into(),
            code: Some(CodeAttribute {
                code: vec![0x2a, 0x2d, 0x2b, 0xb7, 0x00, 0x27, 0x2b, 0xb0],
                ..CodeAttribute::default()
            }),
            ..MemberInfo::default()
        };
        let finish_helper = MemberInfo {
            name: "applyFinishEffects".into(),
            descriptor: "(Lnet/minecraft/entity/EntityLivingBase;Lnet/minecraft/item/ItemStack;)V".into(),
            code: Some(CodeAttribute {
                code: vec![
                    0x2b, 0xbb, 0x00, 0x10, 0x59, 0xb2, 0x00, 0x0e,
                    0x11, 0x01, 0x2c, 0x04, 0xb7, 0x00, 0x14,
                    0xb6, 0x00, 0x18, 0x2c, 0x06, 0xb6, 0x00, 0x1c, 0xb1,
                ],
                ..CodeAttribute::default()
            }),
            ..MemberInfo::default()
        };
        let use_helper = MemberInfo {
            name: "applyUseEffects".into(),
            descriptor: "(Lnet/minecraft/entity/EntityLivingBase;Lnet/minecraft/item/ItemStack;)V".into(),
            code: Some(CodeAttribute {
                code: vec![
                    0x2b, 0xbb, 0x00, 0x10, 0x59, 0xb2, 0x00, 0x0e,
                    0x11, 0x01, 0x2c, 0x04, 0xb7, 0x00, 0x14,
                    0xb6, 0x00, 0x18, 0x2c, 0x05, 0xb6, 0x00, 0x1c, 0xb1,
                ],
                ..CodeAttribute::default()
            }),
            ..MemberInfo::default()
        };
        let class = ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 1,
            this_class: 2,
            super_class: 0,
            interfaces: Vec::new(),
            constant_pool: pool,
            fields: Vec::new(),
            methods: vec![tick, tick_helper, release, finish, use_helper, finish_helper],
            attributes: Vec::new(),
            bootstrap_methods: Vec::new(),
        };
        let effects = BTreeSet::from(["UNLEASHING".to_owned()]);
        let plan = compiled_held_plan(
            &class, "compiled_lifecycle_helpers", "ItemCompiledLifecycleHelpers", &effects
        ).expect("compiled lifecycle helper methods should create a held item plan");

        let use_tick = plan.use_tick.as_ref().expect("compiled helper use tick");
        assert_eq!(use_tick.effect_field, "UNLEASHING");
        assert_eq!(use_tick.effect_duration_ticks, 60);

        let release = plan.release_using.as_ref().expect("compiled helper early release");
        assert_eq!(release.effects.len(), 1);
        assert_eq!(release.effects[0].effect_field, "UNLEASHING");
        assert!(release.consumes_item);
        assert_eq!(release.consume_count, 2);

        assert_eq!(plan.finish_effects.len(), 1);
        assert_eq!(plan.finish_effects[0].effect_field, "UNLEASHING");
        assert!(plan.finish_consumes_item);
        assert_eq!(plan.finish_consume_count, 3);

        let generated = generate_held_item_java(
            "com.example", "HeldCompiledLifecycleHelpers", &plan, &[]
        );
        assert!(generated.contains("public void onUseTick(Level level, LivingEntity entity, ItemStack stack, int remainingUseDuration)"));
        assert!(generated.contains("public void releaseUsing(ItemStack stack, Level level, LivingEntity entity, int timeLeft)"));
        assert!(generated.contains("public ItemStack finishUsingItem(ItemStack stack, Level level, LivingEntity entity)"));
        assert!(generated.contains("stack.shrink(2)"));
        assert!(generated.contains("stack.shrink(3)"));
    }

    #[test]
    fn recovers_compiled_same_and_different_item_continue_using_predicates() {
        use crate::bytecode::{ClassFile, CodeAttribute, ConstantPoolEntry, MemberInfo};

        let mut pool = vec![None; 8];
        pool[1] = Some(ConstantPoolEntry::Utf8("test/ItemCompiledCanContinue".into()));
        pool[2] = Some(ConstantPoolEntry::Class { name_index: 1 });
        pool[3] = Some(ConstantPoolEntry::Utf8("net/minecraft/item/ItemStack".into()));
        pool[4] = Some(ConstantPoolEntry::Class { name_index: 3 });
        pool[5] = Some(ConstantPoolEntry::Utf8("getItem".into()));
        pool[6] = Some(ConstantPoolEntry::Utf8("()Lnet/minecraft/world/item/Item;".into()));
        pool[7] = Some(ConstantPoolEntry::NameAndType { name_index: 5, descriptor_index: 6 });
        // Reuse the same Methodref entry for both oldStack and newStack lookups.
        let mut pool = pool;
        pool.push(Some(ConstantPoolEntry::Methodref { class_index: 4, name_and_type_index: 7 }));

        let method = MemberInfo {
            name: "canContinueUsing".to_owned(),
            descriptor: "(Lnet/minecraft/item/ItemStack;Lnet/minecraft/item/ItemStack;)Z".to_owned(),
            code: Some(CodeAttribute {
                // aload_1; oldStack.getItem(); aload_2; newStack.getItem();
                // if_acmpne false; iconst_1; ireturn; iconst_0; ireturn.
                code: vec![
                    0x2b, 0xb6, 0x00, 0x08, 0x2c, 0xb6, 0x00, 0x08,
                    0xa6, 0x00, 0x05, 0x04, 0xac, 0x03, 0xac,
                ],
                ..CodeAttribute::default()
            }),
            ..MemberInfo::default()
        };
        let class = ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 1,
            this_class: 2,
            super_class: 0,
            interfaces: Vec::new(),
            constant_pool: pool,
            fields: Vec::new(),
            methods: vec![method.clone()],
            attributes: Vec::new(),
            bootstrap_methods: Vec::new(),
        };
        assert_eq!(
            compiled_item_continue_use_behavior(&class, &method).as_deref(),
            Some("same_item")
        );
        let mut different = method.clone();
        different.code.as_mut().unwrap().code[8] = 0xa5;
        assert_eq!(
            compiled_item_continue_use_behavior(&class, &different).as_deref(),
            Some("different_item")
        );

        let plan = compiled_held_plan(
            &class, "same_item_continuation", "ItemCompiledCanContinue", &BTreeSet::new()
        ).expect("compiled stack identity callback should create an item plan");
        let generated = generate_held_item_java(
            "com.example", "HeldSameItemContinuation", &plan, &[]
        );
        assert!(generated.contains("return oldStack.getItem() == newStack.getItem();"));
    }

    #[test]
    fn recovers_compiled_constant_can_continue_using_predicates() {
        use crate::bytecode::{ClassFile, MemberInfo, CodeAttribute};

        let method = MemberInfo {
            name: "canContinueUsing".to_owned(),
            descriptor: "(Lnet/minecraft/item/ItemStack;Lnet/minecraft/item/ItemStack;)Z".to_owned(),
            code: Some(CodeAttribute { code: vec![0x03, 0xac], ..CodeAttribute::default() }),
            ..MemberInfo::default()
        };
        let class = ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 1,
            this_class: 0,
            super_class: 0,
            interfaces: Vec::new(),
            constant_pool: vec![None],
            fields: Vec::new(),
            methods: vec![method],
            attributes: Vec::new(),
            bootstrap_methods: Vec::new(),
        };
        let plan = compiled_held_plan(
            &class, "compiled_never_continue", "CompiledNeverContinue", &BTreeSet::new()
        ).expect("compiled constant continuation callback should create a plan");
        assert_eq!(plan.can_continue_using.as_deref(), Some("always_false"));
        let java = generate_held_item_java(
            "com.example", "CompiledNeverContinueItem", &plan, &[]
        );
        assert!(java.contains("public boolean canContinueUsing(ItemStack oldStack, ItemStack newStack)"));
        assert!(java.contains("return false;"));
    }

    #[test]
    fn recovers_compiled_set_active_hand_and_generates_start_using_item() {
        use crate::bytecode::{ClassFile, ConstantPoolEntry, MemberInfo, CodeAttribute};

        let mut pool = vec![None; 13];
        pool[1] = Some(ConstantPoolEntry::Utf8("test/ItemCompiledCharge".into()));
        pool[2] = Some(ConstantPoolEntry::Class { name_index: 1 });
        pool[3] = Some(ConstantPoolEntry::Utf8("onItemRightClick".into()));
        pool[4] = Some(ConstantPoolEntry::Utf8("()V".into()));
        pool[5] = Some(ConstantPoolEntry::NameAndType { name_index: 3, descriptor_index: 4 });
        pool[6] = Some(ConstantPoolEntry::Methodref { class_index: 2, name_and_type_index: 5 });
        pool[7] = Some(ConstantPoolEntry::Utf8("func_184598_c".into()));
        pool[8] = Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/util/EnumHand;)V".into()));
        pool[9] = Some(ConstantPoolEntry::NameAndType { name_index: 7, descriptor_index: 8 });
        pool[10] = Some(ConstantPoolEntry::Utf8("net/minecraft/entity/player/EntityPlayer".into()));
        pool[11] = Some(ConstantPoolEntry::Class { name_index: 10 });
        pool[12] = Some(ConstantPoolEntry::Methodref { class_index: 11, name_and_type_index: 9 });

        let method = |name: &str, code: Vec<u8>| MemberInfo {
            name: name.to_owned(),
            descriptor: "()V".to_owned(),
            code: Some(CodeAttribute { code, ..CodeAttribute::default() }),
            ..MemberInfo::default()
        };
        let class = ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 1,
            this_class: 2,
            super_class: 0,
            interfaces: Vec::new(),
            constant_pool: pool,
            fields: Vec::new(),
            methods: vec![
                method("onItemRightClick", vec![0x2a, 0xb6, 0x00, 0x0c, 0xb1]),
                method("getMaxItemUseDuration", vec![0x10, 32, 0xac]),
            ],
            attributes: Vec::new(),
            bootstrap_methods: Vec::new(),
        };
        let plan = compiled_held_plan(
            &class, "compiled_charge", "ItemCompiledCharge", &BTreeSet::new()
        ).expect("compiled active-use action should be recovered");
        assert!(plan.use_starts_active_use);
        assert_eq!(plan.use_duration_ticks, Some(32));
        let java = generate_held_item_java("com.example", "HeldCompiledCharge", &plan, &[]);
        assert!(java.contains("player.startUsingItem(hand);"));
    }

    #[test]
    fn recovers_compiled_sniper_held_tick_selection_counter() {
        let fixture_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/lost-infinity-1.12.2");
        let class_path = fixture_root.join(
            "xol/lostinfinity/item/weapon/ItemSniperOfSelection.class"
        );
        let bytes = fs::read(&class_path).expect("compiled Sniper of Selection fixture");
        let class = ClassFile::parse(&bytes).expect("parse compiled Sniper of Selection");
        let plan = compiled_held_plan(
            &class, "sniper_of_selection", "ItemSniperOfSelection", &BTreeSet::new()
        ).expect("compiled held tick item plan");
        let mode = plan.mode_update.as_ref()
            .expect("compiled modeUpdate boolean must be registered for key cycling");
        assert_eq!(mode.tag, "cycling_style");
        assert!(!mode.integer_mode);
        assert!(plan.use_requires_bar_hidden);
        assert_eq!(plan.stack_cooldown_millis, Some(2_500));
        assert_eq!(plan.cooldown_ticks, 0);
        let tick = plan.held_state_tick.as_ref()
            .expect("compiled held tick selection state should be recovered");
        assert_eq!(tick.integer_tag.as_deref(), Some("characters_data"));
        assert_eq!(tick.integer_step, 1);
        assert_eq!(tick.interval_ticks, 5);
        assert_eq!(tick.required_boolean_tag.as_deref(), Some("cycling_style"));
        assert_eq!(tick.required_boolean_value, Some(true));
        let generated = generate_held_item_java(
            "com.example", "HeldSniperOfSelection", &plan, &[]
        );
        assert!(generated.contains("heldState.putInt(\"characters_data\", heldValue)"));
        assert!(generated.contains("player.tickCount % 5 == 0"));
        assert!(generated.contains("heldState.getBoolean(\"cycling_style\")"));
    }

    #[test]
    fn compiled_block_use_guard_preserves_both_sneaking_polarities() {
        use crate::bytecode::{ClassFile, ConstantPoolEntry, decode_instructions};

        let mut pool = vec![None; 13];
        pool[1] = Some(ConstantPoolEntry::Utf8("net/minecraft/entity/player/EntityPlayer".into()));
        pool[2] = Some(ConstantPoolEntry::Class { name_index: 1 });
        pool[3] = Some(ConstantPoolEntry::Utf8("isSneaking".into()));
        pool[4] = Some(ConstantPoolEntry::Utf8("()Z".into()));
        pool[5] = Some(ConstantPoolEntry::NameAndType { name_index: 3, descriptor_index: 4 });
        pool[6] = Some(ConstantPoolEntry::Methodref { class_index: 2, name_and_type_index: 5 });
        pool[7] = Some(ConstantPoolEntry::Utf8("net/minecraft/world/World".into()));
        pool[8] = Some(ConstantPoolEntry::Class { name_index: 7 });
        pool[9] = Some(ConstantPoolEntry::Utf8("setBlockState".into()));
        pool[10] = Some(ConstantPoolEntry::Utf8("()Z".into()));
        pool[11] = Some(ConstantPoolEntry::NameAndType { name_index: 9, descriptor_index: 10 });
        pool[12] = Some(ConstantPoolEntry::Methodref { class_index: 8, name_and_type_index: 11 });
        let class = ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 0,
            this_class: 2,
            super_class: 0,
            interfaces: vec![],
            constant_pool: pool,
            fields: vec![],
            methods: vec![],
            attributes: vec![],
            bootstrap_methods: vec![],
        };

        let sneaking_branch = decode_instructions(&[
            0x2b, 0xb6, 0x00, 0x06,
            0x99, 0x00, 0x07,
            0x2b, 0xb6, 0x00, 0x0c,
            0xb1
        ]).expect("decode sneak-required placement");
        assert_eq!(
            compiled_block_use_sneak_requirement(&class, &sneaking_branch),
            Some((true, false))
        );

        let not_sneaking_branch = decode_instructions(&[
            0x2b, 0xb6, 0x00, 0x06,
            0x9a, 0x00, 0x07,
            0x2b, 0xb6, 0x00, 0x0c,
            0xb1
        ]).expect("decode non-sneak placement");
        assert_eq!(
            compiled_block_use_sneak_requirement(&class, &not_sneaking_branch),
            Some((false, true))
        );
    }

    #[test]
    fn recovers_generic_on_item_use_block_placement_and_emits_use_on() {
        let item_source = r#"
            public class ItemStoneCrafter extends Item {
                public boolean onItemUse(EntityPlayer player, World world, BlockPos pos,
                        EnumHand hand, EnumFacing facing, float hitX, float hitY, float hitZ) {
                    BlockPos target = pos.offset(facing);
                    ItemStack stack = player.getHeldItem(hand);
                    if (world.isAirBlock(target)) {
                        world.setBlockState(target, BlockInit.REINFORCED_BLOCK.getDefaultState());
                        stack.stackSize--;
                        return true;
                    }
                    return false;
                }
            }
        "#;
        let blocks = vec![crate::source::forge::common::blocks::source::BlockSource {
            class_name: "BlockReinforcedBlock".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "lostinfinity:reinforced_block".to_owned(),
            source_path: "BlockReinforcedBlock.java".to_owned(),
            source_text: String::new(),
        }];
        let plan = source_held_plan_with_blocks(
            "stone_crafter", "ItemStoneCrafter", item_source, &BTreeSet::new(), &blocks
        ).expect("onItemUse placement adapter");
        let placement = plan.use_on_block.as_ref().expect("registered block placement");
        assert_eq!(placement.block_registry_name, "lostinfinity:reinforced_block");
        assert!(placement.place_adjacent_to_clicked_face);
        assert!(placement.require_air);
        assert!(placement.consumes_item);

        let generated = generate_held_item_java(
            "com.example", "HeldStoneCrafter", &plan, &[]
        );
        assert!(!placement.before_block_use);
        assert!(generated.contains("InteractionResult useOn(UseOnContext context)"));
        assert!(generated.contains("context.getClickedPos().relative(context.getClickedFace())"));
        assert!(generated.contains("ModBlocks.BLOCK_REINFORCED_BLOCK.get().defaultBlockState()"));
        assert!(generated.contains("if (!level.isEmptyBlock(target)) return InteractionResult.PASS;"));
        assert!(generated.contains("stack.shrink(1)"));
    }

    #[test]
    fn preserves_literal_enum_action_result_for_block_use() {
        let source = r#"
            public class ItemFailedCrafter extends Item {
                public EnumActionResult onItemUseFirst(ItemStack stack, EntityPlayer player,
                        World world, BlockPos pos, EnumFacing facing, float hitX, float hitY, float hitZ) {
                    world.setBlockState(pos, BlockInit.REINFORCED_BLOCK.getDefaultState());
                    return EnumActionResult.FAIL;
                }
            }
        "#;
        let blocks = vec![crate::source::forge::common::blocks::source::BlockSource {
            class_name: "BlockReinforcedBlock".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "lostinfinity:reinforced_block".to_owned(),
            source_path: "BlockReinforcedBlock.java".to_owned(),
            source_text: String::new(),
        }];
        let plan = source_held_plan_with_blocks(
            "failed_crafter", "ItemFailedCrafter", source, &BTreeSet::new(), &blocks
        ).expect("literal block use result should create a held item plan");
        let placement = plan.use_on_block.as_ref().unwrap();
        assert_eq!(placement.success_result, "FAIL");
        assert!(placement.before_block_use);
        let generated = generate_held_item_java(
            "com.example", "HeldFailedCrafter", &plan, &[]
        );
        assert!(generated.contains(
            "InteractionResult onItemUseFirst(ItemStack stack, UseOnContext context)"
        ));
        assert!(!generated.contains("InteractionResult useOn(UseOnContext context)"));
        assert!(generated.contains("if (level.isClientSide()) return InteractionResult.FAIL;"));
        assert!(generated.contains("return InteractionResult.FAIL;"));

        let pass_source = source.replace("FAIL", "PASS");
        let pass_plan = source_held_plan_with_blocks(
            "pass_crafter", "ItemPassCrafter", &pass_source, &BTreeSet::new(), &blocks
        ).expect("single literal PASS result should be preserved");
        assert_eq!(pass_plan.use_on_block.as_ref().unwrap().success_result, "PASS");
        let pass_java = generate_held_item_java(
            "com.example", "HeldPassCrafter", &pass_plan, &[]
        );
        assert!(pass_java.contains("return InteractionResult.PASS;"));

        let mixed_source = r#"
            public class ItemMixedCrafter extends Item {
                public EnumActionResult onItemUseFirst(ItemStack stack, EntityPlayer player,
                        World world, BlockPos pos, EnumFacing facing, float hitX, float hitY, float hitZ) {
                    if (world.isAirBlock(pos)) {
                        return EnumActionResult.SUCCESS;
                    }
                    world.setBlockState(pos, BlockInit.REINFORCED_BLOCK.getDefaultState());
                    return EnumActionResult.FAIL;
                }
            }
        "#;
        assert!(source_item_block_placement(&mixed_source, &blocks).is_none(),
            "mixed enum return branches must not become one unconditional placement result");
    }

    #[test]
    fn preserves_compiled_literal_enum_action_result_for_block_use() {
        use crate::bytecode::{ClassFile, CodeAttribute, ConstantPoolEntry, MemberInfo};

        let mut pool = vec![None; 22];
        pool[1] = Some(ConstantPoolEntry::Utf8("test/ItemCompiledBlockFail".into()));
        pool[2] = Some(ConstantPoolEntry::Class { name_index: 1 });
        pool[3] = Some(ConstantPoolEntry::Utf8("net/minecraft/init/BlockInit".into()));
        pool[4] = Some(ConstantPoolEntry::Class { name_index: 3 });
        pool[5] = Some(ConstantPoolEntry::Utf8("REINFORCED_BLOCK".into()));
        pool[6] = Some(ConstantPoolEntry::Utf8("Lnet/minecraft/block/Block;".into()));
        pool[7] = Some(ConstantPoolEntry::NameAndType { name_index: 5, descriptor_index: 6 });
        pool[8] = Some(ConstantPoolEntry::Fieldref { class_index: 4, name_and_type_index: 7 });
        pool[9] = Some(ConstantPoolEntry::Utf8("net/minecraft/world/World".into()));
        pool[10] = Some(ConstantPoolEntry::Class { name_index: 9 });
        pool[11] = Some(ConstantPoolEntry::Utf8("setBlockState".into()));
        pool[12] = Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/util/math/BlockPos;Lnet/minecraft/block/state/IBlockState;I)Z".into()));
        pool[13] = Some(ConstantPoolEntry::NameAndType { name_index: 11, descriptor_index: 12 });
        pool[14] = Some(ConstantPoolEntry::Methodref { class_index: 10, name_and_type_index: 13 });
        pool[15] = Some(ConstantPoolEntry::Utf8("net/minecraft/util/EnumActionResult".into()));
        pool[16] = Some(ConstantPoolEntry::Class { name_index: 15 });
        pool[17] = Some(ConstantPoolEntry::Utf8("FAIL".into()));
        pool[18] = Some(ConstantPoolEntry::Utf8("Lnet/minecraft/util/EnumActionResult;".into()));
        pool[19] = Some(ConstantPoolEntry::NameAndType { name_index: 17, descriptor_index: 18 });
        pool[20] = Some(ConstantPoolEntry::Fieldref { class_index: 16, name_and_type_index: 19 });

        let method = MemberInfo {
            name: "onItemUseFirst".to_owned(),
            descriptor: "(Lnet/minecraft/item/ItemStack;Lnet/minecraft/entity/player/EntityPlayer;Lnet/minecraft/world/World;Lnet/minecraft/util/math/BlockPos;Lnet/minecraft/util/EnumFacing;FFF)Lnet/minecraft/util/EnumActionResult;".to_owned(),
            code: Some(CodeAttribute {
                code: vec![
                    0xb2, 0x00, 0x08, // getstatic BlockInit.REINFORCED_BLOCK
                    0xb6, 0x00, 0x0e, // invokevirtual World.setBlockState
                    0xb2, 0x00, 0x14, // getstatic EnumActionResult.FAIL
                    0xb0,             // areturn
                ],
                ..CodeAttribute::default()
            }),
            ..MemberInfo::default()
        };
        let class = ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 1,
            this_class: 2,
            super_class: 0,
            interfaces: Vec::new(),
            constant_pool: pool,
            fields: Vec::new(),
            methods: vec![method],
            attributes: Vec::new(),
            bootstrap_methods: Vec::new(),
        };
        let blocks = vec![crate::source::forge::common::blocks::source::BlockSource {
            class_name: "BlockReinforcedBlock".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "lostinfinity:reinforced_block".to_owned(),
            source_path: "BlockReinforcedBlock.java".to_owned(),
            source_text: String::new(),
        }];
        let plan = compiled_held_plan_with_blocks(
            &class, "compiled_block_fail", "ItemCompiledBlockFail", &BTreeSet::new(), &blocks
        ).expect("compiled block use should create a held-item plan");
        let placement = plan.use_on_block.as_ref().unwrap();
        assert_eq!(placement.success_result, "FAIL");
        assert!(placement.before_block_use);
        let generated = generate_held_item_java(
            "com.example", "HeldCompiledBlockFail", &plan, &[]
        );
        assert!(generated.contains(
            "InteractionResult onItemUseFirst(ItemStack stack, UseOnContext context)"
        ));
        assert!(generated.contains("return InteractionResult.FAIL;"));
    }

    #[test]
    fn recovers_source_bow_use_animation_and_duration() {
        let source = r#"
            public class ItemHeldBow extends Item {
                public EnumAction getItemUseAction(ItemStack stack) {
                    return EnumAction.BOW;
                }
                public int getMaxItemUseDuration(ItemStack stack) {
                    return 72000;
                }
            }
        "#;
        let plan = source_held_plan(
            "held_bow", "ItemHeldBow", source, &BTreeSet::new()
        ).expect("static use animation and duration should produce an item plan");
        assert_eq!(plan.use_animation.as_deref(), Some("BOW"));
        assert_eq!(plan.use_duration_ticks, Some(72_000));
        let generated = generate_held_item_java("com.example", "HeldBow", &plan, &[]);
        assert!(generated.contains("UseAnim getUseAnimation(ItemStack stack)"));
        assert!(generated.contains("return UseAnim.BOW;"));
        assert!(generated.contains("getUseDuration(ItemStack stack, LivingEntity entity)"));
        assert!(generated.contains("return 72000;"));
    }

    #[test]
    fn recovers_compiled_bow_use_animation_and_duration() {
        use crate::bytecode::{ClassFile, CodeAttribute, ConstantPoolEntry, MemberInfo};

        let mut pool = vec![None; 11];
        pool[1] = Some(ConstantPoolEntry::Utf8("test/ItemHeldBow".into()));
        pool[2] = Some(ConstantPoolEntry::Class { name_index: 1 });
        pool[3] = Some(ConstantPoolEntry::Utf8("net/minecraft/util/EnumAction".into()));
        pool[4] = Some(ConstantPoolEntry::Class { name_index: 3 });
        pool[5] = Some(ConstantPoolEntry::Utf8("BOW".into()));
        pool[6] = Some(ConstantPoolEntry::Utf8("Lnet/minecraft/util/EnumAction;".into()));
        pool[7] = Some(ConstantPoolEntry::NameAndType { name_index: 5, descriptor_index: 6 });
        pool[8] = Some(ConstantPoolEntry::Fieldref { class_index: 4, name_and_type_index: 7 });
        pool[9] = Some(ConstantPoolEntry::Utf8("unused".into()));
        pool[10] = Some(ConstantPoolEntry::Integer(72_000));
        let member = |name: &str, descriptor: &str, code: Vec<u8>| MemberInfo {
            name: name.to_owned(),
            descriptor: descriptor.to_owned(),
            code: Some(CodeAttribute { code, ..CodeAttribute::default() }),
            ..MemberInfo::default()
        };
        let class = ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 1,
            this_class: 2,
            super_class: 0,
            interfaces: Vec::new(),
            constant_pool: pool,
            fields: Vec::new(),
            methods: vec![
                member("getItemUseAction", "()Lnet/minecraft/util/EnumAction;",
                    vec![0xb2, 0x00, 0x08, 0xb0]),
                member("getMaxItemUseDuration", "()I", vec![0x12, 0x0a, 0xac]),
            ],
            attributes: Vec::new(),
            bootstrap_methods: Vec::new(),
        };
        let plan = compiled_held_plan(
            &class, "held_bow", "ItemHeldBow", &BTreeSet::new()
        ).expect("compiled constant use getters should produce an item plan");
        assert_eq!(plan.use_animation.as_deref(), Some("BOW"));
        assert_eq!(plan.use_duration_ticks, Some(72_000));
        let generated = generate_held_item_java("com.example", "HeldBow", &plan, &[]);
        assert!(generated.contains("return UseAnim.BOW;"));
        assert!(generated.contains("return 72000;"));
    }

    #[test]
    fn refuses_source_finish_empty_inference_when_another_return_returns_stack() {
        let source = r#"
            public class ItemConditionalFinish extends Item {
                public ItemStack onItemUseFinish(ItemStack stack, World world, EntityLivingBase entity) {
                    if (entity.isAlive()) return null;
                    return stack;
                }
            }
        "#;
        assert!(!source_finish_returns_empty(
            &expanded_method_body(source, &["onItemUseFinish"]).unwrap()
        ));
    }

    #[test]
    fn refuses_compiled_finish_empty_inference_when_another_return_returns_stack() {
        use crate::bytecode::{CodeAttribute, ConstantPoolEntry, MemberInfo};
        let method = MemberInfo {
            name: "onItemUseFinish".to_owned(),
            descriptor: "()Ljava/lang/Object;".to_owned(),
            code: Some(CodeAttribute {
                // One branch returns null; the other returns local stack.
                code: vec![0x03, 0x99, 0x00, 0x05, 0x01, 0xb0, 0x2a, 0xb0],
                ..CodeAttribute::default()
            }),
            ..MemberInfo::default()
        };
        let class = ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 1,
            this_class: 2,
            super_class: 0,
            interfaces: Vec::new(),
            constant_pool: vec![
                None,
                Some(ConstantPoolEntry::Utf8("test/ItemConditionalFinish".into())),
                Some(ConstantPoolEntry::Class { name_index: 1 }),
            ],
            fields: Vec::new(),
            methods: vec![method.clone()],
            attributes: Vec::new(),
            bootstrap_methods: Vec::new(),
        };
        assert!(!compiled_finish_returns_empty(&class, &method));
    }

    #[test]
    fn rejects_source_use_animation_and_duration_with_mixed_return_values() {
        let source = r#"
            public class ItemConditionalUse extends Item {
                public EnumAction getItemUseAction(ItemStack stack) {
                    if (stack.isEmpty()) return EnumAction.BOW;
                    return EnumAction.BLOCK;
                }
                public int getMaxItemUseDuration(ItemStack stack) {
                    if (stack.isEmpty()) return 72000;
                    return 32;
                }
            }
        "#;
        assert_eq!(source_item_use_animation(source), None);
        assert_eq!(source_item_use_duration(source), None);
    }

    #[test]
    fn rejects_compiled_use_animation_and_duration_with_mixed_returns() {
        use crate::bytecode::{ClassFile, CodeAttribute, ConstantPoolEntry, MemberInfo};

        let mut pool = vec![None; 18];
        pool[1] = Some(ConstantPoolEntry::Utf8("test/ItemConditionalUse".into()));
        pool[2] = Some(ConstantPoolEntry::Class { name_index: 1 });
        pool[3] = Some(ConstantPoolEntry::Utf8("net/minecraft/util/EnumAction".into()));
        pool[4] = Some(ConstantPoolEntry::Class { name_index: 3 });
        pool[5] = Some(ConstantPoolEntry::Utf8("BOW".into()));
        pool[6] = Some(ConstantPoolEntry::Utf8("Lnet/minecraft/util/EnumAction;".into()));
        pool[7] = Some(ConstantPoolEntry::NameAndType { name_index: 5, descriptor_index: 6 });
        pool[8] = Some(ConstantPoolEntry::Fieldref { class_index: 4, name_and_type_index: 7 });
        pool[9] = Some(ConstantPoolEntry::Utf8("BLOCK".into()));
        pool[10] = Some(ConstantPoolEntry::NameAndType { name_index: 9, descriptor_index: 6 });
        pool[11] = Some(ConstantPoolEntry::Fieldref { class_index: 4, name_and_type_index: 10 });
        pool[12] = Some(ConstantPoolEntry::Integer(72_000));
        pool[13] = Some(ConstantPoolEntry::Integer(32));
        let method = |name: &str, descriptor: &str, code: Vec<u8>| MemberInfo {
            name: name.to_owned(),
            descriptor: descriptor.to_owned(),
            code: Some(CodeAttribute { code, ..CodeAttribute::default() }),
            ..MemberInfo::default()
        };
        let class = ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 1,
            this_class: 2,
            super_class: 0,
            interfaces: Vec::new(),
            constant_pool: pool,
            fields: Vec::new(),
            methods: vec![
                method("getItemUseAction", "()Lnet/minecraft/util/EnumAction;", vec![
                    0x03, 0x99, 0x00, 0x08,
                    0xb2, 0x00, 0x08, 0xb0,
                    0x00,
                    0xb2, 0x00, 0x0b, 0xb0,
                ]),
                method("getMaxItemUseDuration", "()I", vec![
                    0x03, 0x99, 0x00, 0x06,
                    0x12, 0x0c, 0xac,
                    0x12, 0x0d, 0xac,
                ]),
            ],
            attributes: Vec::new(),
            bootstrap_methods: Vec::new(),
        };
        let animation_method = compiled_method(
            &class, &["getItemUseAction"]
        ).expect("compiled animation method");
        let duration_method = compiled_method(
            &class, &["getMaxItemUseDuration"]
        ).expect("compiled duration method");
        assert_eq!(compiled_item_use_animation(&class, animation_method), None);
        assert_eq!(compiled_item_use_duration(&class, duration_method), None);
    }

    #[test]
    fn preserves_source_finish_callback_empty_stack_result() {
        let source = r#"
            public class ItemEmptyFinish extends Item {
                public ItemStack onItemUseFinish(ItemStack stack, World world, EntityLivingBase entity) {
                    return null;
                }
            }
        "#;
        let plan = source_held_plan_with_blocks(
            "empty_finish", "ItemEmptyFinish", source, &BTreeSet::new(), &[]
        ).expect("empty finish result should produce an adapter");
        assert!(plan.finish_returns_empty);
        let generated = generate_held_item_java("com.example", "HeldEmptyFinish", &plan, &[]);
        assert!(generated.contains("return ItemStack.EMPTY;"));
        assert!(!generated.contains("return stack;"));
    }

    #[test]
    fn preserves_compiled_finish_callback_empty_stack_result() {
        use crate::bytecode::{ClassFile, CodeAttribute, ConstantPoolEntry, MemberInfo};

        let class = ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 1,
            this_class: 2,
            super_class: 0,
            interfaces: Vec::new(),
            constant_pool: vec![
                None,
                Some(ConstantPoolEntry::Utf8("test/ItemEmptyFinish".into())),
                Some(ConstantPoolEntry::Class { name_index: 1 }),
            ],
            fields: Vec::new(),
            methods: vec![MemberInfo {
                name: "onItemUseFinish".to_owned(),
                descriptor: "()Ljava/lang/Object;".to_owned(),
                code: Some(CodeAttribute {
                    code: vec![0x01, 0xb0], // aconst_null; areturn
                    ..CodeAttribute::default()
                }),
                ..MemberInfo::default()
            }],
            attributes: Vec::new(),
            bootstrap_methods: Vec::new(),
        };
        let plan = compiled_held_plan(
            &class, "empty_finish", "ItemEmptyFinish", &BTreeSet::new()
        ).expect("compiled empty finish result should produce an adapter");
        assert!(plan.finish_returns_empty);
        let generated = generate_held_item_java("com.example", "HeldEmptyFinish", &plan, &[]);
        assert!(generated.contains("return ItemStack.EMPTY;"));
        assert!(!generated.contains("return stack;"));
    }



    #[test]
    fn recovers_source_using_tick_effect_every_tick() {
        let source = r#"
            public class ItemTickEffect extends Item {
                public ActionResult<ItemStack> onItemRightClick(World world, EntityPlayer player, EnumHand hand) {
                    player.setActiveHand(hand);
                    return ActionResult.SUCCESS;
                }
                public int getMaxItemUseDuration(ItemStack stack) { return 72000; }
                public void onUsingTick(ItemStack stack, EntityLivingBase entity, int count) {
                    entity.addPotionEffect(new PotionEffect(PotionInit.UNLEASHING, 40, 1));
                }
            }
        "#;
        let effects = BTreeSet::from(["UNLEASHING".to_owned()]);
        let plan = source_held_plan(
            "tick_effect", "ItemTickEffect", source, &effects
        ).expect("straight-line onUsingTick effect should be adapted");
        let tick = plan.use_tick.as_ref().expect("held-use tick plan");
        assert_eq!(tick.effect_field, "UNLEASHING");
        assert_eq!(tick.effect_duration_ticks, 40);
        assert_eq!(tick.effect_amplifier, 1);
        assert_eq!(tick.interval_ticks, None);
        assert!(plan.use_starts_active_use);

        let generated = generate_held_item_java(
            "com.example", "HeldTickEffect", &plan, &[]
        );
        assert!(generated.contains(
            "public void onUseTick(Level level, LivingEntity entity, ItemStack stack, int remainingUseDuration)"
        ));
        assert!(generated.contains("if (level.isClientSide()) return;"));
        assert!(generated.contains(
            "entity.addEffect(new MobEffectInstance(ModEffects.EFFECT_UNLEASHING, 40, 1))"
        ));
        assert!(generated.contains("player.startUsingItem(hand)"));
    }

    #[test]
    fn converts_using_tick_modulo_guard_from_elapsed_to_remaining_duration() {
        let source = r#"
            public class ItemTickCadence extends Item {
                public int getMaxItemUseDuration(ItemStack stack) { return 72000; }
                public void onUsingTick(ItemStack stack, EntityLivingBase entity, int elapsed) {
                    if (elapsed % 5 == 0) {
                        entity.addPotionEffect(new PotionEffect(PotionInit.UNLEASHING, 20, 0));
                    }
                }
            }
        "#;
        let effects = BTreeSet::from(["UNLEASHING".to_owned()]);
        let plan = source_held_plan(
            "tick_cadence", "ItemTickCadence", source, &effects
        ).expect("modulo-gated use tick should be recovered");
        assert_eq!(plan.use_tick.as_ref().and_then(|tick| tick.interval_ticks), Some(5));
        let generated = generate_held_item_java(
            "com.example", "HeldTickCadence", &plan, &[]
        );
        assert!(generated.contains(
            "int elapsedUseTicks = this.getUseDuration(stack, entity) - remainingUseDuration;"
        ));
        assert!(generated.contains("if (elapsedUseTicks % 5 != 0) return;"));
    }

    #[test]
    fn recovers_multiple_source_using_tick_effects_in_source_order() {
        let source = r#"
            public class ItemMultiTickEffect extends Item {
                public ActionResult<ItemStack> onItemRightClick(World world, EntityPlayer player, EnumHand hand) {
                    player.setActiveHand(hand);
                    return ActionResult.SUCCESS;
                }
                public int getMaxItemUseDuration(ItemStack stack) { return 72000; }
                public void onUsingTick(ItemStack stack, EntityLivingBase entity, int elapsed) {
                    if (elapsed % 5 == 0) {
                        entity.addPotionEffect(new PotionEffect(PotionInit.UNLEASHING, 40, 1));
                        entity.addPotionEffect(new PotionEffect(PotionInit.PHASED, 60, 0));
                    }
                }
            }
        "#;
        let effects = BTreeSet::from(["UNLEASHING".to_owned(), "PHASED".to_owned()]);
        let plan = source_held_plan(
            "multi_tick_effect", "ItemMultiTickEffect", source, &effects
        ).expect("multi-effect held-use callback should be recovered");
        let tick = plan.use_tick.as_ref().expect("held-use tick plan");
        assert_eq!(tick.effects.len(), 2);
        assert_eq!(tick.effects[0].effect_field, "UNLEASHING");
        assert_eq!(tick.effects[0].duration_ticks, 40);
        assert_eq!(tick.effects[0].amplifier, 1);
        assert_eq!(tick.effects[1].effect_field, "PHASED");
        assert_eq!(tick.effects[1].duration_ticks, 60);
        assert_eq!(tick.interval_ticks, Some(5));

        let generated = generate_held_item_java(
            "com.example", "HeldMultiTickEffect", &plan, &[]
        );
        let first = generated.find("ModEffects.EFFECT_UNLEASHING").unwrap();
        let second = generated.find("ModEffects.EFFECT_PHASED").unwrap();
        assert!(first < second, "effect order should match the source callback");
        assert!(generated.contains("if (elapsedUseTicks % 5 != 0) return;"));
        assert_eq!(generated.matches("entity.addEffect(new MobEffectInstance").count(), 2);
    }

    #[test]
    fn inlines_parameterized_void_helpers_for_using_tick_effects() {
        let source = r#"
            public class ItemDelegatedTick extends Item {
                public int getMaxItemUseDuration(ItemStack stack) { return 72000; }
                public void onUsingTick(ItemStack stack, EntityLivingBase entity, int elapsed) {
                    if (elapsed % 5 == 0) {
                        this.applyTickEffects(entity);
                    }
                }
                private void applyTickEffects(EntityLivingBase target) {
                    target.addPotionEffect(new PotionEffect(PotionInit.UNLEASHING, 40, 1));
                    target.addPotionEffect(new PotionEffect(PotionInit.PHASED, 60, 0));
                }
            }
        "#;
        let effects = BTreeSet::from(["UNLEASHING".to_owned(), "PHASED".to_owned()]);
        let plan = source_held_plan(
            "delegated_tick", "ItemDelegatedTick", source, &effects
        ).expect("parameterized helper effects should be recovered");
        let tick = plan.use_tick.as_ref().expect("held-use tick plan");
        assert_eq!(tick.effects.len(), 2);
        assert_eq!(tick.effects[0].effect_field, "UNLEASHING");
        assert_eq!(tick.effects[1].effect_field, "PHASED");
        assert_eq!(tick.interval_ticks, Some(5));
        let generated = generate_held_item_java(
            "com.example", "HeldDelegatedTick", &plan, &[]
        );
        assert!(generated.contains("if (elapsedUseTicks % 5 != 0) return;"));
        assert_eq!(generated.matches("entity.addEffect(new MobEffectInstance").count(), 2);
    }

    #[test]
    fn rejects_unsupported_using_tick_conditions_without_flattening_them() {
        let source = r#"
            public class ItemConditionalTick extends Item {
                public void onUsingTick(ItemStack stack, EntityLivingBase entity, int count) {
                    if (count >= 20) {
                        entity.addPotionEffect(new PotionEffect(PotionInit.UNLEASHING, 20, 0));
                    }
                }
            }
        "#;
        let effects = BTreeSet::from(["UNLEASHING".to_owned()]);
        assert!(source_item_use_tick_behavior(source, &effects).is_none());
        assert!(source_held_plan(
            "conditional_tick", "ItemConditionalTick", source, &effects
        ).is_none());
    }

    #[test]
    fn does_not_inline_qualified_calls_to_another_owner() {
        let source = r#"
            public class ItemQualifiedHelper extends Item {
                public void onUsingTick(ItemStack stack, EntityLivingBase entity, int elapsed) {
                    ExternalEffects.apply(entity);
                }
                private void apply(EntityLivingBase target) {
                    target.addPotionEffect(new PotionEffect(PotionInit.UNLEASHING, 40, 1));
                }
            }
        "#;
        let effects = BTreeSet::from(["UNLEASHING".to_owned()]);
        assert!(source_held_plan(
            "qualified_helper", "ItemQualifiedHelper", source, &effects
        ).is_none(), "a differently-qualified method must not resolve to a same-name local helper");
    }

    #[test]
    fn rejects_void_helper_calls_with_nontrivial_arguments() {
        let source = r#"
            public class ItemDynamicHelperArgument extends Item {
                public void onUsingTick(ItemStack stack, EntityLivingBase entity, int elapsed) {
                    applyTickEffect(entity.getLastHurtByMob());
                }
                private void applyTickEffect(EntityLivingBase target) {
                    target.addPotionEffect(new PotionEffect(PotionInit.UNLEASHING, 40, 1));
                }
            }
        "#;
        let effects = BTreeSet::from(["UNLEASHING".to_owned()]);
        assert!(source_held_plan(
            "dynamic_helper_argument", "ItemDynamicHelperArgument", source, &effects
        ).is_none(), "complex helper arguments must not be approximated");
    }

    #[test]
    fn recovers_straight_line_early_release_effect_and_stack_consumption() {
        let source = r#"
            public class ItemEarlyRelease extends Item {
                public void onPlayerStoppedUsing(ItemStack stack, World world,
                        EntityLivingBase entity, int timeLeft) {
                    entity.addPotionEffect(new PotionEffect(PotionInit.UNLEASHING, 200, 2));
                    stack.shrink(3);
                }
            }
        "#;
        let effects = BTreeSet::from(["UNLEASHING".to_owned()]);
        let plan = source_held_plan(
            "early_release", "ItemEarlyRelease", source, &effects
        ).expect("straight-line release callback should be adapted");
        let release = plan.release_using.as_ref().expect("release plan");
        assert_eq!(release.effect_field.as_deref(), Some("UNLEASHING"));
        assert_eq!(release.effect_duration_ticks, 200);
        assert_eq!(release.effect_amplifier, 2);
        assert!(release.consumes_item);
        assert_eq!(release.consume_count, 3);

        let generated = generate_held_item_java(
            "com.example", "HeldEarlyRelease", &plan, &[]
        );
        assert!(generated.contains(
            "public void releaseUsing(ItemStack stack, Level level, LivingEntity entity, int timeLeft)"
        ));
        assert!(generated.contains(
            "entity.addEffect(new MobEffectInstance(ModEffects.EFFECT_UNLEASHING, 200, 2))"
        ));
        assert!(generated.contains("stack.shrink(3)"));
        assert!(!generated.contains("finishUsingItem(ItemStack stack"));
    }

    #[test]
    fn preserves_literal_time_left_threshold_for_guarded_early_release() {
        let source = r#"
            public class ItemThresholdRelease extends Item {
                public void onPlayerStoppedUsing(ItemStack stack, World world,
                        EntityLivingBase entity, int timeLeft) {
                    if (timeLeft <= 8) {
                        entity.addPotionEffect(new PotionEffect(PotionInit.UNLEASHING, 200, 2));
                        stack.shrink(2);
                    }
                }
            }
        "#;
        let effects = BTreeSet::from(["UNLEASHING".to_owned()]);
        let plan = source_held_plan(
            "threshold_release", "ItemThresholdRelease", source, &effects
        ).expect("single literal release threshold should be adapted");
        let release = plan.release_using.as_ref().expect("release plan");
        assert_eq!(release.time_left_operator.as_deref(), Some("<="));
        assert_eq!(release.time_left_threshold, Some(8));
        assert_eq!(release.effect_field.as_deref(), Some("UNLEASHING"));
        assert_eq!(release.consume_count, 2);

        let generated = generate_held_item_java(
            "com.example", "HeldThresholdRelease", &plan, &[]
        );
        assert!(generated.contains("if (timeLeft <= 8) {"));
        assert!(generated.contains(
            "entity.addEffect(new MobEffectInstance(ModEffects.EFFECT_UNLEASHING, 200, 2))"
        ));
        assert!(generated.contains("stack.shrink(2)"));
        assert!(!generated.contains("finishUsingItem(ItemStack stack"));
    }

    #[test]
    fn recovers_multiple_early_release_effects_and_stack_consumption() {
        let source = r#"
            public class ItemMultiRelease extends Item {
                public void onPlayerStoppedUsing(ItemStack stack, World world,
                        EntityLivingBase entity, int timeLeft) {
                    if (timeLeft <= 8) {
                        entity.addPotionEffect(new PotionEffect(PotionInit.UNLEASHING, 200, 2));
                        entity.addPotionEffect(new PotionEffect(PotionInit.PHASED, 80, 0));
                        stack.shrink(2);
                    }
                }
            }
        "#;
        let effects = BTreeSet::from(["UNLEASHING".to_owned(), "PHASED".to_owned()]);
        let plan = source_held_plan(
            "multi_release", "ItemMultiRelease", source, &effects
        ).expect("multi-effect early-release callback should be recovered");
        let release = plan.release_using.as_ref().expect("release plan");
        assert_eq!(release.effects.len(), 2);
        assert_eq!(release.effects[0].effect_field, "UNLEASHING");
        assert_eq!(release.effects[1].effect_field, "PHASED");
        assert_eq!(release.time_left_operator.as_deref(), Some("<="));
        assert_eq!(release.time_left_threshold, Some(8));
        assert_eq!(release.consume_count, 2);

        let generated = generate_held_item_java(
            "com.example", "HeldMultiRelease", &plan, &[]
        );
        let first = generated.find("ModEffects.EFFECT_UNLEASHING").unwrap();
        let second = generated.find("ModEffects.EFFECT_PHASED").unwrap();
        let consume = generated.find("stack.shrink(2)").unwrap();
        assert!(first < second && second < consume);
        assert!(generated.contains("if (timeLeft <= 8) {"));
    }

    #[test]
    fn does_not_expand_multi_statement_helper_under_unbraced_control_flow() {
        let source = r#"
            public class ItemUnbracedHelper extends Item {
                public void onUsingTick(ItemStack stack, EntityLivingBase entity, int elapsed) {
                    if (elapsed % 5 == 0) applyTickEffects(entity);
                }
                private void applyTickEffects(EntityLivingBase target) {
                    target.addPotionEffect(new PotionEffect(PotionInit.UNLEASHING, 40, 1));
                    target.addPotionEffect(new PotionEffect(PotionInit.PHASED, 60, 0));
                }
            }
        "#;
        let effects = BTreeSet::from(["UNLEASHING".to_owned(), "PHASED".to_owned()]);
        assert!(source_held_plan(
            "unbraced_helper", "ItemUnbracedHelper", source, &effects
        ).is_none(), "multi-statement helpers must not escape an unbraced condition");
    }

    #[test]
    fn inlines_parameterized_void_helpers_for_early_release_effects_and_consumption() {
        let source = r#"
            public class ItemDelegatedRelease extends Item {
                public void onPlayerStoppedUsing(ItemStack stack, World world,
                        EntityLivingBase entity, int timeLeft) {
                    if (timeLeft <= 8) {
                        applyReleaseEffects(entity, stack);
                    }
                }
                private void applyReleaseEffects(EntityLivingBase target, ItemStack input) {
                    target.addPotionEffect(new PotionEffect(PotionInit.UNLEASHING, 200, 2));
                    target.addPotionEffect(new PotionEffect(PotionInit.PHASED, 80, 0));
                    input.shrink(2);
                }
            }
        "#;
        let effects = BTreeSet::from(["UNLEASHING".to_owned(), "PHASED".to_owned()]);
        let plan = source_held_plan(
            "delegated_release", "ItemDelegatedRelease", source, &effects
        ).expect("parameterized release helper should be recovered");
        let release = plan.release_using.as_ref().expect("release plan");
        assert_eq!(release.effects.len(), 2);
        assert_eq!(release.effects[0].effect_field, "UNLEASHING");
        assert_eq!(release.effects[1].effect_field, "PHASED");
        assert_eq!(release.time_left_operator.as_deref(), Some("<="));
        assert_eq!(release.time_left_threshold, Some(8));
        assert!(release.consumes_item);
        assert_eq!(release.consume_count, 2);
        let generated = generate_held_item_java(
            "com.example", "HeldDelegatedRelease", &plan, &[]
        );
        assert!(generated.contains("if (timeLeft <= 8) {"));
        assert_eq!(generated.matches("entity.addEffect(new MobEffectInstance").count(), 2);
        assert!(generated.contains("stack.shrink(2)"));
    }

    #[test]
    fn rejects_compound_time_left_release_predicates() {
        let source = r#"
            public class ItemCompoundRelease extends Item {
                public void onPlayerStoppedUsing(ItemStack stack, World world,
                        EntityLivingBase entity, int timeLeft) {
                    if (timeLeft < 10 && entity.isSneaking()) {
                        entity.addPotionEffect(new PotionEffect(PotionInit.UNLEASHING, 20, 0));
                    }
                }
            }
        "#;
        let effects = BTreeSet::from(["UNLEASHING".to_owned()]);
        assert!(source_item_release_behavior(source, &effects).is_none());
    }

    #[test]
    fn rejects_conditional_early_release_body_instead_of_dropping_its_gate() {
        let source = r#"
            public class ItemConditionalRelease extends Item {
                public void onPlayerStoppedUsing(ItemStack stack, World world,
                        EntityLivingBase entity, int timeLeft) {
                    if (timeLeft < 10) {
                        entity.addPotionEffect(new PotionEffect(PotionInit.UNLEASHING, 200, 2));
                    }
                    stack.shrink(1);
                }
            }
        "#;
        let effects = BTreeSet::from(["UNLEASHING".to_owned()]);
        assert!(source_item_release_behavior(source, &effects).is_none());
        assert!(source_held_plan(
            "conditional_release", "ItemConditionalRelease", source, &effects
        ).is_none());
    }



    #[test]
    fn ray_traced_target_potion_effects_are_not_emitted_as_self_effects() {
        let source = r#"
            public class ItemContagionater extends ItemCooldown {
                public ActionResult<ItemStack> func_77659_a(
                    World worldIn, EntityPlayer playerIn, EnumHand handIn
                ) {
                    ItemStack stack = playerIn.func_184586_b(handIn);
                    if (!this.showDurabilityBar(stack)) {
                        CustomRayTraceResult trace_result = this.entityTrace(
                            worldIn, playerIn, 45, EntityLivingBase.class
                        );
                        if (trace_result != null && trace_result.getResultEntity() != null) {
                            EntityLivingBase hit_entity =
                                (EntityLivingBase)trace_result.getResultEntity();
                            hit_entity.func_70690_d(new PotionEffect(PotionInit.PLAGUE, 500, 5));
                            hit_entity.func_70690_d(new PotionEffect(PotionInit.CONTAGIOUS, 500));
                        }
                    }
                    return super.func_77659_a(worldIn, playerIn, handIn);
                }
                protected int getCooldown() { return 100; }
            }
        "#;
        let effects = BTreeSet::from(["PLAGUE".to_owned(), "CONTAGIOUS".to_owned()]);
        let plan = source_held_plan(
            "contagionater", "ItemContagionater", source, &effects
        ).expect("ray-traced effect item should still have a held use plan");
        assert!(plan.effect_field.is_none());
        let generated = generate_held_item_java(
            "com.example", "HeldContagionater", &plan, &[]
        );
        assert!(!generated.contains("player.addEffect(new MobEffectInstance"));
    }

    #[test]
    fn recovers_two_argument_right_click_potion_effect_with_default_amplifier() {
        let source = r#"
            public class ItemIronheartElixir extends ItemCooldown {
                public ActionResult<ItemStack> func_77659_a(
                    World worldIn, EntityPlayer playerIn, EnumHand handIn
                ) {
                    if (!this.showDurabilityBar(playerIn.func_184586_b(handIn))) {
                        playerIn.func_70690_d(new PotionEffect(PotionInit.IRONHEART, 300));
                        playerIn.func_184586_b(handIn).func_77978_p().func_74772_a(
                            "lastUse", System.currentTimeMillis()
                        );
                    }
                    return super.func_77659_a(worldIn, playerIn, handIn);
                }
                protected int getCooldown() { return 45000; }
            }
        "#;
        let effects = BTreeSet::from(["IRONHEART".to_owned()]);
        let plan = source_held_plan(
            "ironheart_elixir", "ItemIronheartElixir", source, &effects
        ).expect("simple right-click consumable must be recovered");
        assert_eq!(plan.effect_field.as_deref(), Some("IRONHEART"));
        assert_eq!(plan.effect_duration_ticks, 300);
        assert_eq!(plan.effect_amplifier, 0);
        assert!(plan.use_requires_bar_hidden);
        let generated = generate_held_item_java(
            "com.example", "HeldIronheartElixir", &plan, &[]
        );
        assert!(generated.contains(
            "player.addEffect(new MobEffectInstance(ModEffects.EFFECT_IRONHEART, 300, 0))"
        ));
    }

    #[test]
    fn recovers_finish_using_item_effect_and_explicit_consumption() {
        let source = r#"
            public class ItemFinishPotion extends Item {
                public ItemStack onItemUseFinish(ItemStack stack, World world, EntityLivingBase entity) {
                    entity.addPotionEffect(new PotionEffect(PotionInit.UNLEASHING, 200, 2));
                    entity.addPotionEffect(new PotionEffect(PotionInit.PHASED, 80, 0));
                    stack.stackSize--;
                    return stack;
                }
            }
        "#;
        let effects = BTreeSet::from(["UNLEASHING".to_owned(), "PHASED".to_owned()]);
        let plan = source_held_plan_with_blocks(
            "finish_potion", "ItemFinishPotion", source, &effects, &[]
        ).expect("finish-use handler should be recovered without IHeldTick or right-click");
        assert_eq!(plan.finish_effects.len(), 2);
        assert_eq!(plan.finish_effect_field.as_deref(), Some("UNLEASHING"));
        assert_eq!(plan.finish_effect_duration_ticks, 200);
        assert_eq!(plan.finish_effect_amplifier, 2);
        assert_eq!(plan.finish_effects[1].effect_field, "PHASED");
        assert_eq!(plan.finish_effects[1].duration_ticks, 80);
        assert_eq!(plan.finish_effects[1].amplifier, 0);
        assert!(plan.finish_consumes_item);
        let generated = generate_held_item_java("com.example", "HeldFinishPotion", &plan, &[]);
        assert!(generated.contains("ItemStack finishUsingItem(ItemStack stack, Level level, LivingEntity entity)"));
        assert!(generated.contains("entity.addEffect(new MobEffectInstance(ModEffects.EFFECT_UNLEASHING, 200, 2))"));
        assert!(generated.contains("entity.addEffect(new MobEffectInstance(ModEffects.EFFECT_PHASED, 80, 0))"));
        assert_eq!(generated.matches("entity.addEffect(new MobEffectInstance").count(), 2);
        assert!(generated.contains("stack.shrink(1)"));
    }

    #[test]
    fn recovers_finish_effects_and_consumption_from_local_void_helper() {
        let source = r#"
            public class ItemFinishHelper extends Item {
                public ItemStack onItemUseFinish(ItemStack stack, World world, EntityLivingBase entity) {
                    applyFinishEffects(entity, stack);
                    return stack;
                }
                private void applyFinishEffects(EntityLivingBase target, ItemStack input) {
                    target.addPotionEffect(new PotionEffect(PotionInit.UNLEASHING, 200, 2));
                    target.addPotionEffect(new PotionEffect(PotionInit.PHASED, 80, 0));
                    input.shrink(2);
                }
            }
        "#;
        let effects = BTreeSet::from(["UNLEASHING".to_owned(), "PHASED".to_owned()]);
        let plan = source_held_plan(
            "finish_helper", "ItemFinishHelper", source, &effects
        ).expect("finish-use helper should produce a held item plan");
        assert_eq!(plan.finish_effects.len(), 2);
        assert_eq!(plan.finish_effects[0].effect_field, "UNLEASHING");
        assert_eq!(plan.finish_effects[1].effect_field, "PHASED");
        assert!(plan.finish_consumes_item);
        assert_eq!(plan.finish_consume_count, 2);
        let generated = generate_held_item_java(
            "com.example", "HeldFinishHelper", &plan, &[]
        );
        assert!(generated.contains("stack.shrink(2)"));
        assert_eq!(generated.matches("entity.addEffect(new MobEffectInstance").count(), 2);
    }

    #[test]
    fn rejects_conditional_finish_effects_without_flattening_the_gate() {
        let source = r#"
            public class ItemConditionalFinish extends Item {
                public ItemStack onItemUseFinish(ItemStack stack, World world, EntityLivingBase entity) {
                    if (entity.isSneaking()) {
                        entity.addPotionEffect(new PotionEffect(PotionInit.UNLEASHING, 200, 2));
                    }
                    return stack;
                }
            }
        "#;
        let effects = BTreeSet::from(["UNLEASHING".to_owned()]);
        assert!(source_item_finish_effects(
            source,
            &method_body(source, &["onItemUseFinish"]).unwrap(),
            &effects
        ).is_none());
    }

    #[test]
    fn preserves_explicit_false_default_for_source_boolean_toggle() {
        let source = r#"
            public class ItemFalseDefaultToggle extends Item {
                public ActionResult<ItemStack> onItemRightClick(World world, EntityPlayer player, EnumHand hand) {
                    ItemStack stack = player.getHeldItem(hand);
                    NBTTagCompound data = stack.getTagCompound();
                    if (!stack.hasTagCompound()) {
                        data = new NBTTagCompound();
                        data.setBoolean("armed", false);
                        stack.setTagCompound(data);
                    } else {
                        data.setBoolean("armed", !data.getBoolean("armed"));
                        stack.setTagCompound(data);
                    }
                    return ActionResult.SUCCESS;
                }
            }
        "#;
        let plan = source_held_plan(
            "false_default_toggle", "ItemFalseDefaultToggle", source, &BTreeSet::new()
        ).expect("source toggle should be recovered");
        assert_eq!(plan.use_toggle_boolean_tag.as_deref(), Some("armed"));
        assert_eq!(plan.use_toggle_default_value, Some(false));
        let generated = generate_held_item_java(
            "com.example", "HeldFalseDefaultToggle", &plan, &[]
        );
        assert!(generated.contains("? !customData.getBoolean(\"armed\") : false;"));
    }


    #[test]
    fn recovers_dynamic_offhand_potion_beacon_area_effects_from_nbt_list() {
        let source = r#"
            public class ItemPortableBeacon extends Item implements IHeldTick {
                public Collection<PotionEffect> getPotionEffects(ItemStack stack) {
                    Collection<PotionEffect> potionEffects = new ArrayList();
                    if (stack.func_77942_o()
                        && stack.func_77978_p().func_150297_b("PotionEffects", 9)) {
                        NBTTagList list = stack.func_77978_p().func_150295_c("PotionEffects", 10);
                        for (int i = 0; i < list.func_74745_c(); ++i) {
                            PotionEffect effect = PotionEffect.func_82722_b(list.func_150305_b(i));
                            if (effect != null) potionEffects.add(effect);
                        }
                    }
                    return potionEffects;
                }

                public void heldTick(EntityPlayer player, EnumHand hand, ItemStack stack) {
                    if (!player.field_70170_p.field_72995_K
                        && hand == EnumHand.OFF_HAND
                        && player.field_70173_aa % 40 == 0) {
                        Collection<PotionEffect> effects = this.getPotionEffects(stack);
                        if (!effects.isEmpty()) {
                            AxisAlignedBB area = player.func_174813_aQ().func_72314_b(
                                (double)64.0F, (double)64.0F, (double)64.0F);
                            player.field_70170_p.func_72872_a(EntityLivingBase.class, area).forEach((target) -> {
                                for (PotionEffect effect : effects) {
                                    target.func_70690_d(new PotionEffect(
                                        effect.func_188419_a(), 400, effect.func_76458_c(),
                                        effect.func_82720_e(), effect.func_188418_e()));
                                }
                            });
                        }
                    }
                }
            }
        "#;
        let plan = source_held_plan(
            "portable_beacon", "ItemPortableBeacon", source, &BTreeSet::new()
        ).expect("dynamic IHeldTick effect-list item plan");
        let effects = plan.held_effect_list.as_ref()
            .expect("NBT potion effect list should be recovered");
        assert_eq!(effects.tag, "PotionEffects");
        assert_eq!(effects.interval_ticks, 40);
        assert_eq!(effects.duration_ticks, 400);
        assert_eq!(effects.radius, 64.0);
        assert!(effects.offhand_only);

        let generated = generate_held_item_java(
            "com.example", "HeldPortableBeacon", &plan, &[]
        );
        assert!(generated.contains("hand == InteractionHand.OFF_HAND"));
        assert!(generated.contains("getList(\"PotionEffects\", Tag.TAG_COMPOUND)"));
        assert!(generated.contains("player.getBoundingBox().inflate(64D, 64D, 64D)"));
        assert!(generated.contains("for (LivingEntity affected"));
        assert!(generated.contains("MobEffectInstance.load(storedEffects.getCompound(index))"));
        assert!(generated.contains("affected.addEffect(new MobEffectInstance"));
        assert!(!generated.contains("player.addEffect(new MobEffectInstance"));
    }

    #[test]
    fn recovers_generic_inventory_tick_charge_state_for_unheld_stacks() {
        let source = r#"
            public class ItemInventoryCharger extends Item {
                public void onUpdate(ItemStack stack, World world, Entity entity, int slot, boolean selected) {
                    if (!world.isRemote && entity.ticksExisted % 5 == 0) {
                        NBTTagCompound data = stack.getTagCompound();
                        data.setInteger("charge", data.getInteger("charge") + 1);
                    }
                }
            }
        "#;
        let plan = source_held_plan_with_blocks(
            "inventory_charger", "ItemInventoryCharger", source, &BTreeSet::new(), &[]
        ).expect("onUpdate inventory state should receive a generic adapter");
        let tick = plan.inventory_tick.as_ref().expect("inventory tick plan");
        assert_eq!(tick.integer_tag.as_deref(), Some("charge"));
        assert_eq!(tick.integer_step, 1);
        assert_eq!(tick.interval_ticks, 5);
        assert!(!tick.requires_player);
        let generated = generate_held_item_java("com.example", "HeldInventoryCharger", &plan, &[]);
        assert!(generated.contains("void inventoryTick(ItemStack stack, Level level, Entity entity, int slot, boolean selected)"));
        assert!(generated.contains("if (entity.tickCount % 5 != 0) return;"));
        assert!(generated.contains("inventoryState.putInt(\"charge\", inventoryValue)"));
        assert!(generated.contains("stack.set(DataComponents.CUSTOM_DATA, CustomData.of(inventoryState))"));
        assert!(generated.contains("Mode: "));
    }

    #[test]
    fn recovers_prefix_stack_size_decrement_consumption() {
        let source = r#"
            public class ItemPrefixConsumable extends Item {
                public ActionResult<ItemStack> onItemRightClick(World world, EntityPlayer player, EnumHand hand) {
                    consumeOne(player.getHeldItem(hand));
                    return ActionResult.SUCCESS;
                }
                private void consumeOne(ItemStack stack) {
                    --stack.stackSize;
                }
            }
        "#;
        let plan = source_held_plan(
            "prefix_consumable", "ItemPrefixConsumable", source, &BTreeSet::new()
        ).expect("prefix decrement use action should be recovered");
        assert!(plan.use_consumes_item);
        assert_eq!(plan.use_consume_count, 1);
    }

    #[test]
    fn recovers_constant_stack_size_subtraction_assignment() {
        let source = r#"
            public class ItemMultiConsumable extends Item {
                public ActionResult<ItemStack> onItemRightClick(World world, EntityPlayer player, EnumHand hand) {
                    ItemStack stack = player.getHeldItem(hand);
                    stack.stackSize = stack.stackSize - 4;
                    return ActionResult.SUCCESS;
                }
            }
        "#;
        let plan = source_held_plan(
            "multi_consumable", "ItemMultiConsumable", source, &BTreeSet::new()
        ).expect("constant subtraction use action should be recovered");
        assert!(plan.use_consumes_item);
        assert_eq!(plan.use_consume_count, 4);
    }

    #[test]
    fn sums_repeated_compiled_straight_line_stack_consumption() {
        use crate::bytecode::{ClassFile, ConstantPoolEntry, decode_instructions};

        let mut pool = vec![None; 7];
        pool[1] = Some(ConstantPoolEntry::Utf8("net/minecraft/item/ItemStack".into()));
        pool[2] = Some(ConstantPoolEntry::Class { name_index: 1 });
        pool[3] = Some(ConstantPoolEntry::Utf8("shrink".into()));
        pool[4] = Some(ConstantPoolEntry::Utf8("(I)V".into()));
        pool[5] = Some(ConstantPoolEntry::NameAndType { name_index: 3, descriptor_index: 4 });
        pool[6] = Some(ConstantPoolEntry::Methodref { class_index: 2, name_and_type_index: 5 });
        let class = ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 0,
            this_class: 2,
            super_class: 0,
            interfaces: vec![],
            constant_pool: pool,
            fields: vec![],
            methods: vec![],
            attributes: vec![],
            bootstrap_methods: vec![],
        };
        let repeated = decode_instructions(&[
            0x2b, 0x04, 0xb6, 0x00, 0x06,
            0x2b, 0x04, 0xb6, 0x00, 0x06,
            0xb1,
        ]).expect("decode two sequential shrink calls");
        assert_eq!(compiled_stack_consume_count(&class, &[repeated]), Some(2));

        let branchy = decode_instructions(&[
            0x03, 0x99, 0x00, 0x0d,
            0x2b, 0x04, 0xb6, 0x00, 0x06,
            0x2b, 0x04, 0xb6, 0x00, 0x06,
            0xb1,
        ]).expect("decode conditional consumption");
        assert_eq!(compiled_stack_consume_count(&class, &[branchy]), None);
    }

    #[test]
    fn recovers_compiled_stack_size_decrement_and_subtraction() {
        use crate::bytecode::{ClassFile, ConstantPoolEntry, decode_instructions};

        let mut pool = vec![None; 7];
        pool[1] = Some(ConstantPoolEntry::Utf8("net/minecraft/item/ItemStack".into()));
        pool[2] = Some(ConstantPoolEntry::Class { name_index: 1 });
        pool[3] = Some(ConstantPoolEntry::Utf8("stackSize".into()));
        pool[4] = Some(ConstantPoolEntry::Utf8("I".into()));
        pool[5] = Some(ConstantPoolEntry::NameAndType { name_index: 3, descriptor_index: 4 });
        pool[6] = Some(ConstantPoolEntry::Fieldref { class_index: 2, name_and_type_index: 5 });
        let class = ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 0,
            this_class: 2,
            super_class: 0,
            interfaces: vec![],
            constant_pool: pool,
            fields: vec![],
            methods: vec![],
            attributes: vec![],
            bootstrap_methods: vec![],
        };

        // javac form for stack.stackSize--: aload_1; dup; getfield;
        // iconst_1; isub; putfield.
        let decrement = decode_instructions(&[
            0x2b, 0x2b, 0xb4, 0x00, 0x06, 0x04, 0x64, 0xb5, 0x00, 0x06, 0xb1
        ]).expect("decode decrement bytecode");
        assert_eq!(compiled_stack_consume_count(&class, &[decrement]), Some(1));

        // javac form for stack.stackSize = stack.stackSize - 4.
        let subtract_four = decode_instructions(&[
            0x2b, 0x2b, 0xb4, 0x00, 0x06, 0x07, 0x64, 0xb5, 0x00, 0x06, 0xb1
        ]).expect("decode subtraction bytecode");
        assert_eq!(compiled_stack_consume_count(&class, &[subtract_four]), Some(4));
    }

    #[test]
    fn recovers_stack_consumption_delegated_to_private_helper() {
        let source = r#"
            public class ItemHelperConsumable extends Item {
                public ActionResult<ItemStack> onItemRightClick(World world, EntityPlayer player, EnumHand hand) {
                    consumeOne(player.getHeldItem(hand));
                    return ActionResult.SUCCESS;
                }
                private void consumeOne(ItemStack stack) {
                    stack.stackSize--;
                }
            }
        "#;
        let plan = source_held_plan(
            "helper_consumable", "ItemHelperConsumable", source, &BTreeSet::new()
        ).expect("delegated use action should still recover an adapter");
        assert!(plan.use_consumes_item);
        let generated = generate_held_item_java(
            "com.example", "HeldHelperConsumable", &plan, &[]
        );
        assert!(generated.contains("stack.shrink(1)"));
    }

    #[test]
    fn recovers_compiled_block_use_delegated_to_private_helper() {
        use crate::bytecode::{CodeAttribute, ConstantPoolEntry, MemberInfo};
        use crate::source::forge::common::blocks::source::BlockSource;

        let mut pool = vec![None; 43];
        pool[1] = Some(ConstantPoolEntry::Utf8("test/ItemBlockDelegated".into()));
        pool[2] = Some(ConstantPoolEntry::Class { name_index: 1 });
        pool[3] = Some(ConstantPoolEntry::Utf8("onItemUse".into()));
        pool[4] = Some(ConstantPoolEntry::Utf8("()V".into()));
        pool[5] = Some(ConstantPoolEntry::NameAndType { name_index: 3, descriptor_index: 4 });
        pool[6] = Some(ConstantPoolEntry::Methodref { class_index: 2, name_and_type_index: 5 });
        pool[7] = Some(ConstantPoolEntry::Utf8("placeBlock".into()));
        pool[8] = Some(ConstantPoolEntry::Utf8("()V".into()));
        pool[9] = Some(ConstantPoolEntry::NameAndType { name_index: 7, descriptor_index: 8 });
        pool[10] = Some(ConstantPoolEntry::Methodref { class_index: 2, name_and_type_index: 9 });
        pool[11] = Some(ConstantPoolEntry::Utf8("xol/lostinfinity/init/BlockInit".into()));
        pool[12] = Some(ConstantPoolEntry::Class { name_index: 11 });
        pool[13] = Some(ConstantPoolEntry::Utf8("TEST_BLOCK".into()));
        pool[14] = Some(ConstantPoolEntry::Utf8("Lnet/minecraft/block/Block;".into()));
        pool[15] = Some(ConstantPoolEntry::NameAndType { name_index: 13, descriptor_index: 14 });
        pool[16] = Some(ConstantPoolEntry::Fieldref { class_index: 12, name_and_type_index: 15 });
        pool[17] = Some(ConstantPoolEntry::Utf8("net/minecraft/world/World".into()));
        pool[18] = Some(ConstantPoolEntry::Class { name_index: 17 });
        pool[19] = Some(ConstantPoolEntry::Utf8("setBlockState".into()));
        pool[20] = Some(ConstantPoolEntry::Utf8(
            "(Lnet/minecraft/util/math/BlockPos;Lnet/minecraft/block/state/IBlockState;I)Z".into()
        ));
        pool[21] = Some(ConstantPoolEntry::NameAndType { name_index: 19, descriptor_index: 20 });
        pool[22] = Some(ConstantPoolEntry::Methodref { class_index: 18, name_and_type_index: 21 });
        pool[23] = Some(ConstantPoolEntry::Utf8("net/minecraft/util/math/BlockPos".into()));
        pool[24] = Some(ConstantPoolEntry::Class { name_index: 23 });
        pool[25] = Some(ConstantPoolEntry::Utf8("offset".into()));
        pool[26] = Some(ConstantPoolEntry::Utf8(
            "(Lnet/minecraft/util/EnumFacing;)Lnet/minecraft/util/math/BlockPos;".into()
        ));
        pool[27] = Some(ConstantPoolEntry::NameAndType { name_index: 25, descriptor_index: 26 });
        pool[28] = Some(ConstantPoolEntry::Methodref { class_index: 24, name_and_type_index: 27 });
        pool[29] = Some(ConstantPoolEntry::Utf8("isAirBlock".into()));
        pool[30] = Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/util/math/BlockPos;)Z".into()));
        pool[31] = Some(ConstantPoolEntry::NameAndType { name_index: 29, descriptor_index: 30 });
        pool[32] = Some(ConstantPoolEntry::Methodref { class_index: 18, name_and_type_index: 31 });
        pool[33] = Some(ConstantPoolEntry::Utf8("net/minecraft/item/ItemStack".into()));
        pool[34] = Some(ConstantPoolEntry::Class { name_index: 33 });
        pool[35] = Some(ConstantPoolEntry::Utf8("shrink".into()));
        pool[36] = Some(ConstantPoolEntry::Utf8("(I)V".into()));
        pool[37] = Some(ConstantPoolEntry::NameAndType { name_index: 35, descriptor_index: 36 });
        pool[38] = Some(ConstantPoolEntry::Methodref { class_index: 34, name_and_type_index: 37 });
        pool[39] = Some(ConstantPoolEntry::Utf8("isSneaking".into()));
        pool[40] = Some(ConstantPoolEntry::Utf8("()Z".into()));
        pool[41] = Some(ConstantPoolEntry::NameAndType { name_index: 39, descriptor_index: 40 });
        pool[42] = Some(ConstantPoolEntry::Methodref { class_index: 18, name_and_type_index: 41 });

        let method = |name: &str, code: Vec<u8>| MemberInfo {
            name: name.to_owned(),
            descriptor: "()V".to_owned(),
            code: Some(CodeAttribute { code, ..CodeAttribute::default() }),
            ..MemberInfo::default()
        };
        let class = ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 1,
            this_class: 2,
            super_class: 0,
            interfaces: Vec::new(),
            constant_pool: pool,
            fields: Vec::new(),
            methods: vec![
                method("onItemUse", vec![0x2a, 0xb6, 0x00, 0x0a, 0xb1]),
                method("placeBlock", vec![
                    0x2b, 0x2c, 0xb2, 0x00, 0x10, // BlockInit.TEST_BLOCK
                    0x2c, 0xb6, 0x00, 0x1c,       // BlockPos.offset
                    0x2b, 0x2c, 0xb6, 0x00, 0x20, // World.isAirBlock
                    0x2b, 0xb6, 0x00, 0x2a, 0x99, 0x00, 0x0c, // isSneaking; false skips placement
                    0x2b, 0x2c, 0xb2, 0x00, 0x10, 0x04, 0xb6, 0x00, 0x16, // setBlockState
                    0x2d, 0x07, 0xb6, 0x00, 0x26, // stack.shrink(4)
                    0xb1,
                ]),
            ],
            attributes: Vec::new(),
            bootstrap_methods: Vec::new(),
        };
        let blocks = vec![BlockSource {
            class_name: "xol/lostinfinity/block/BlockTestBlock".into(),
            superclass: "Block".into(),
            registry_name: "lostinfinity:test_block".into(),
            source_path: "BlockTestBlock.java".into(),
            source_text: String::new(),
        }];

        let placement = compiled_item_block_placement(&class, &blocks)
            .expect("delegated block-use callback should be recovered");
        assert_eq!(placement.block_registry_name, "lostinfinity:test_block");
        assert!(placement.place_adjacent_to_clicked_face);
        assert!(placement.require_air);
        assert!(placement.consumes_item);
        assert_eq!(placement.consume_count, 4);
        assert!(placement.requires_sneaking);

        let mut inverse_class = class.clone();
        let place_code = inverse_class.methods[1].code.as_mut().unwrap();
        place_code.code[18] = 0x9a;
        let inverse = compiled_item_block_placement(&inverse_class, &blocks)
            .expect("compiled non-sneaking block interaction should be recovered");
        assert!(!inverse.requires_sneaking);
        assert!(inverse.requires_not_sneaking);
    }

    #[test]
    fn wires_compiled_sneak_guard_and_helper_stack_consumption_into_use_adapter() {
        use crate::bytecode::{CodeAttribute, ConstantPoolEntry, MemberInfo};

        let mut pool = vec![None; 19];
        pool[1] = Some(ConstantPoolEntry::Utf8("test/ItemCompiledHelper".into()));
        pool[2] = Some(ConstantPoolEntry::Class { name_index: 1 });
        pool[3] = Some(ConstantPoolEntry::Utf8("consumeMode".into()));
        pool[4] = Some(ConstantPoolEntry::Utf8("()V".into()));
        pool[5] = Some(ConstantPoolEntry::NameAndType { name_index: 3, descriptor_index: 4 });
        pool[6] = Some(ConstantPoolEntry::Methodref { class_index: 2, name_and_type_index: 5 });
        pool[7] = Some(ConstantPoolEntry::Utf8("isSneaking".into()));
        pool[8] = Some(ConstantPoolEntry::Utf8("()Z".into()));
        pool[9] = Some(ConstantPoolEntry::NameAndType { name_index: 7, descriptor_index: 8 });
        pool[10] = Some(ConstantPoolEntry::Utf8("net/minecraft/entity/player/EntityPlayer".into()));
        pool[11] = Some(ConstantPoolEntry::Class { name_index: 10 });
        pool[12] = Some(ConstantPoolEntry::Methodref { class_index: 11, name_and_type_index: 9 });
        pool[13] = Some(ConstantPoolEntry::Utf8("shrink".into()));
        pool[14] = Some(ConstantPoolEntry::Utf8("(I)V".into()));
        pool[15] = Some(ConstantPoolEntry::NameAndType { name_index: 13, descriptor_index: 14 });
        pool[16] = Some(ConstantPoolEntry::Utf8("net/minecraft/item/ItemStack".into()));
        pool[17] = Some(ConstantPoolEntry::Class { name_index: 16 });
        pool[18] = Some(ConstantPoolEntry::Methodref { class_index: 17, name_and_type_index: 15 });

        let method = |name: &str, code: Vec<u8>| MemberInfo {
            name: name.to_owned(),
            descriptor: "()V".to_owned(),
            code: Some(CodeAttribute {
                code,
                ..CodeAttribute::default()
            }),
            ..MemberInfo::default()
        };
        let class = ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 1,
            this_class: 2,
            super_class: 0,
            interfaces: Vec::new(),
            constant_pool: pool,
            fields: Vec::new(),
            methods: vec![
                method("onItemRightClick", vec![0x2a, 0xb7, 0x00, 0x06, 0xb1]),
                method("consumeMode", vec![
                    0x2a, 0xb6, 0x00, 0x0c, // player.isSneaking()
                    0x99, 0x00, 0x08,       // false skips the use action
                    0x2a, 0x06, 0xb6, 0x00, 0x12, 0xb1, // stack.shrink(3)
                ]),
            ],
            attributes: Vec::new(),
            bootstrap_methods: Vec::new(),
        };
        let plan = compiled_held_plan(
            &class, "compiled_helper", "ItemCompiledHelper", &BTreeSet::new()
        ).expect("compiled item use helper should produce a held-item plan");
        assert!(plan.use_requires_sneaking);
        assert!(plan.use_consumes_item);
        assert_eq!(plan.use_consume_count, 3);
        let generated = generate_held_item_java(
            "com.example", "HeldCompiledHelper", &plan, &[]
        );
        assert!(generated.contains("&& player.isShiftKeyDown()"));
        assert!(generated.contains("stack.shrink(3)"));

        let mut non_sneak_gated = class.clone();
        non_sneak_gated.methods[1].code.as_mut().unwrap().code[4] = 0x9a;
        let inverse_plan = compiled_held_plan(
            &non_sneak_gated, "compiled_helper_inverse", "ItemCompiledHelper", &BTreeSet::new()
        ).expect("inverse-branch item should still preserve its helper behavior");
        assert!(!inverse_plan.use_requires_sneaking);
        assert!(inverse_plan.use_requires_not_sneaking);
        let inverse_generated = generate_held_item_java(
            "com.example", "HeldCompiledHelperInverse", &inverse_plan, &[]
        );
        assert!(inverse_generated.contains("&& !player.isShiftKeyDown()"));
    }

    #[test]
    fn recovers_compiled_finish_consumption_delegated_to_private_helper() {
        use crate::bytecode::{CodeAttribute, ConstantPoolEntry, MemberInfo};

        let mut pool = vec![None; 13];
        pool[1] = Some(ConstantPoolEntry::Utf8("test/ItemFinishHelper".into()));
        pool[2] = Some(ConstantPoolEntry::Class { name_index: 1 });
        pool[3] = Some(ConstantPoolEntry::Utf8("consumeFinish".into()));
        pool[4] = Some(ConstantPoolEntry::Utf8("()V".into()));
        pool[5] = Some(ConstantPoolEntry::NameAndType { name_index: 3, descriptor_index: 4 });
        pool[6] = Some(ConstantPoolEntry::Methodref { class_index: 2, name_and_type_index: 5 });
        pool[7] = Some(ConstantPoolEntry::Utf8("shrink".into()));
        pool[8] = Some(ConstantPoolEntry::Utf8("(I)V".into()));
        pool[9] = Some(ConstantPoolEntry::NameAndType { name_index: 7, descriptor_index: 8 });
        pool[10] = Some(ConstantPoolEntry::Utf8("net/minecraft/item/ItemStack".into()));
        pool[11] = Some(ConstantPoolEntry::Class { name_index: 10 });
        pool[12] = Some(ConstantPoolEntry::Methodref { class_index: 11, name_and_type_index: 9 });

        let method = |name: &str, code: Vec<u8>| MemberInfo {
            name: name.to_owned(),
            descriptor: "()V".to_owned(),
            code: Some(CodeAttribute { code, ..CodeAttribute::default() }),
            ..MemberInfo::default()
        };
        let class = ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 1,
            this_class: 2,
            super_class: 0,
            interfaces: Vec::new(),
            constant_pool: pool,
            fields: Vec::new(),
            methods: vec![
                method("onItemUseFinish", vec![0x2a, 0xb7, 0x00, 0x06, 0xb1]),
                method("consumeFinish", vec![0x2a, 0x05, 0xb6, 0x00, 0x0c, 0xb1]),
            ],
            attributes: Vec::new(),
            bootstrap_methods: Vec::new(),
        };
        let plan = compiled_held_plan(
            &class, "finish_helper", "ItemFinishHelper", &BTreeSet::new()
        ).expect("compiled finish callback should preserve helper-delegated consumption");
        assert!(plan.finish_consumes_item);
        assert_eq!(plan.finish_consume_count, 2);
        let generated = generate_held_item_java(
            "com.example", "HeldFinishHelper", &plan, &[]
        );
        assert!(generated.contains("ItemStack finishUsingItem(ItemStack stack"));
        assert!(generated.contains("stack.shrink(2)"));
    }

    #[test]
    fn recovers_item_custom_state_updates_delegated_to_private_helpers() {
        let source = r#"
            public class ItemStoredEssence extends Item {
                public ActionResult<ItemStack> onItemRightClick(World world, EntityPlayer player, EnumHand hand) {
                    ItemStack stack = player.getHeldItem(hand);
                    increaseEssence(stack);
                    consumeFive(stack);
                    return ActionResult.SUCCESS;
                }
                private void consumeFive(ItemStack stack) {
                    stack.shrink(5);
                }
                private void increaseEssence(ItemStack stack) {
                    NBTTagCompound data = stack.getTagCompound();
                    data.setInteger("essence", data.getInteger("essence") + 1);
                    stack.setTagCompound(data);
                }
            }
        "#;
        let plan = source_held_plan_with_blocks(
            "stored_essence", "ItemStoredEssence", source, &BTreeSet::new(), &[]
        ).expect("the public item callback delegates its stack update to a private helper");
        assert_eq!(plan.use_integer_mode_tag.as_deref(), Some("essence"));
        assert_eq!(plan.use_integer_mode_step, 1);
        assert!(plan.use_consumes_item);
        assert_eq!(plan.use_consume_count, 5);
    }

    #[test]
    fn discovers_player_sound_overload_without_explicit_category() {
        let source = r#"
            class ItemRayOfSelection extends ItemCooldown implements IHeldTick {
                public ActionResult<ItemStack> func_77659_a(World worldIn, EntityPlayer playerIn, EnumHand handIn) {
                    ItemStack stack = playerIn.func_184586_b(handIn);
                    if (!this.showDurabilityBar(stack)) {
                        playerIn.func_184185_a(SoundInit.LASER_WEAPON_4, 1.0F, 1.0F);
                        stack.func_77978_p().func_74772_a("lastUse", System.currentTimeMillis());
                    }
                    return super.func_77659_a(worldIn, playerIn, handIn);
                }
                protected int getCooldown() { return 500; }
                public void heldTick(EntityPlayer player, EnumHand hand, ItemStack stack) {
                    if (player.field_70173_aa % 5 == 0) {
                        player.field_70170_p.func_184133_a((EntityPlayer)null,
                            player.func_180425_c(), SoundInit.GENERIC_WEAPON_3,
                            SoundCategory.MASTER, 1.0F, 0.9F);
                    }
                }
            }
        "#;
        let plan = source_held_plan(
            "ray_of_selection", "ItemRayOfSelection", source, &BTreeSet::new()
        ).unwrap();
        assert_eq!(plan.use_sound_id.as_deref(), Some("laser_weapon_4"));
        assert_eq!(plan.use_sound_category, "PLAYERS");
        assert!((plan.use_sound_volume - 1.0).abs() < 0.001);
        assert!((plan.use_sound_pitch - 1.0).abs() < 0.001);
        assert_eq!(plan.stack_cooldown_millis, Some(500));
        assert_eq!(plan.cooldown_ticks, 0);
        let generated = generate_held_item_java("com.example", "HeldItemRayOfSelection", &plan, &[]);
        assert!(generated.contains("public boolean isBarVisible(ItemStack stack)"));
        assert!(generated.contains("getBarWidth(ItemStack stack)"));
        assert!(!generated.contains("player.getCooldowns().addCooldown(this"));
        assert!(generated.contains("ModEntities.SND_LASER_WEAPON_4.get()"));
        assert!(generated.contains("SoundSource.PLAYERS, 1F, 1F"));
    }

    #[test]
    fn discovers_compiled_ray_selection_firing_sound_without_category() {
        let fixture_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/lost-infinity-1.12.2");
        let class_path = fixture_root.join(
            "xol/lostinfinity/item/weapon/ItemRayOfSelection.class"
        );
        let bytes = fs::read(&class_path).expect("compiled Ray of Selection fixture");
        let class = ClassFile::parse(&bytes).expect("parse compiled Ray of Selection");
        let plan = compiled_held_plan(
            &class, "ray_of_selection", "ItemRayOfSelection", &BTreeSet::new()
        ).expect("compiled IHeldTick plan");
        assert_eq!(plan.use_sound_id.as_deref(), Some("laser_weapon_4"));
        assert_eq!(plan.use_sound_category, "PLAYERS");
        assert!((plan.use_sound_volume - 1.0).abs() < 0.001);
        assert!((plan.use_sound_pitch - 1.0).abs() < 0.001);
        assert_eq!(plan.stack_cooldown_millis, Some(500));
        assert_eq!(plan.cooldown_ticks, 0);
        let generated = generate_held_item_java("com.example", "HeldItemRayOfSelection", &plan, &[]);
        assert!(generated.contains("public boolean isBarVisible(ItemStack stack)"));
        assert!(generated.contains("getBarWidth(ItemStack stack)"));
        assert!(!generated.contains("player.getCooldowns().addCooldown(this"));
    }

    #[test]
    fn recovers_toggle_gated_vanilla_invisibility_from_cloaking_device() {
        let source = r#"
            class ItemCloakingDevice extends ItemBasic implements IHeldTick {
                public ActionResult<ItemStack> func_77659_a(World worldIn, EntityPlayer playerIn, EnumHand handIn) {
                    ItemStack stack = playerIn.func_184586_b(handIn);
                    if (!stack.func_77942_o()) {
                        stack.func_77982_d(new NBTTagCompound());
                        stack.func_77978_p().func_74757_a("Cloaking", true);
                    } else {
                        stack.func_77978_p().func_74757_a("Cloaking", !stack.func_77978_p().func_74767_n("Cloaking"));
                    }
                    return super.func_77659_a(worldIn, playerIn, handIn);
                }
                public void heldTick(EntityPlayer player, EnumHand hand, ItemStack stack) {
                    if (player.field_70173_aa % 10 == 0 && stack.func_77942_o()
                            && stack.func_77978_p().func_74767_n("Cloaking")) {
                        player.func_70690_d(new PotionEffect(MobEffects.field_76441_p, 12));
                    }
                }
            }
        "#;
        let plan = source_held_plan("cloaking_device", "ItemCloakingDevice", source, &BTreeSet::new()).unwrap();
        assert_eq!(plan.held_effect_registry_id.as_deref(), Some("minecraft:invisibility"));
        assert_eq!(plan.held_effect_tag.as_deref(), Some("Cloaking"));
        assert_eq!(plan.held_effect_duration_ticks, 12);
        assert_eq!(plan.held_effect_amplifier, 0);
        assert_eq!(plan.held_effect_interval_ticks, 10);
        assert_eq!(plan.use_toggle_boolean_tag.as_deref(), Some("Cloaking"));
        assert_eq!(plan.use_toggle_default_value, Some(true));

        let lore = vec![
            "Cloaking: Active".to_owned(),
            "Cloaking: Inactive".to_owned(),
        ];
        let generated = generate_held_item_java(
            "com.example", "HeldItemCloakingDevice", &plan, &lore
        );
        assert!(generated.contains("MobEffects.INVISIBILITY"));
        assert!(generated.contains("new MobEffectInstance(MobEffects.INVISIBILITY, 12, 0)"));
        assert!(generated.contains("customData.contains(\"Cloaking\") ? !customData.getBoolean(\"Cloaking\")"));
        assert!(generated.contains("customData.putBoolean(\"Cloaking\", enabled)"));
        assert!(generated.contains("? !customData.getBoolean(\"Cloaking\") : true;"));
        assert!(generated.contains("player.tickCount % 10 == 0"));
        assert!(generated.contains("if (loreState.getBoolean(\"Cloaking\"))"));
        assert!(generated.contains("Cloaking: Active"));
        assert!(generated.contains("Cloaking: Inactive"));
        assert_eq!(lore_line_state("CLOAKING"), Some(true));
        let mut held_state_only = plan.clone();
        held_state_only.use_toggle_boolean_tag = None;
        let fallback = generate_held_item_java(
            "com.example", "HeldItemCloakingDevice", &held_state_only, &lore
        );
        assert!(fallback.contains("if (loreState.getBoolean(\"Cloaking\"))"));
        assert_eq!(fallback.matches("tooltip.add(Component.literal(\"Cloaking: Active\"))").count(), 1);
        assert_eq!(fallback.matches("tooltip.add(Component.literal(\"Cloaking: Inactive\"))").count(), 1);
        assert_eq!(dynamic_lore_state_pair(&[
            "Cloaking: Inactive".to_owned(),
            "Cloaking device".to_owned(),
        ]), None);
    }

    #[test]
    fn source_and_compiled_effect_tick_scanner_share_the_same_contract() {
        let temp = tempdir().unwrap();
        fs::write(temp.path().join("Events.java"), r#"
            class Events {
                void tick(EntityLivingBase entity) {
                    if (entity.func_70644_a(PotionInit.UNLEASHING)) {
                        int level = entity.func_70660_b(PotionInit.UNLEASHING).func_76458_c();
                        if (!entity.field_70170_p.field_72995_K) {
                            if (entity.field_70173_aa % 60 == 0) {
                                entity.func_70690_d(new PotionEffect(PotionInit.UNLEASHING, 400, Math.min(level + 1, 9)));
                            }
                            if (entity.field_70173_aa % (21 - level * 2) == 0) {
                                EntityEnergyBurst shot = new EntityEnergyBurst(entity.field_70170_p, entity);
                                shot.shootNoVel(entity, entity.field_70125_A, entity.field_70177_z, 0.0F, 2.0F, 0.0F);
                                entity.field_70170_p.func_184133_a((EntityPlayer)null, entity.func_180425_c(), SoundInit.LASER_WEAPON_7, SoundCategory.PLAYERS, 0.4F, 0.8F + entity.field_70170_p.field_73012_v.nextFloat() * 0.4F);
                            }
                        }
                    }
                }
            }
        "#).unwrap();
        let fields = BTreeSet::from(["UNLEASHING".to_owned()]);
        let projectiles = BTreeMap::from([("EntityEnergyBurst".to_owned(), "energyburst".to_owned())]);
        let result = scan_legacy_effect_tick_runtime_with_classes(
            &[temp.path().to_path_buf()], &fields, &projectiles, &BTreeMap::new()
        );
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].effect_field, "UNLEASHING");
        assert_eq!(result[0].projectile_registry_name, "energyburst");
    }

    #[test]
    fn discovers_unleashing_energy_burst_runtime_from_event_source() {
        let temp = tempdir().unwrap();
        fs::write(temp.path().join("Events.java"), r#"
            class Events {
                void tick(EntityLivingBase entity) {
                    if (entity.func_70644_a(PotionInit.UNLEASHING)) {
                        int level = entity.func_70660_b(PotionInit.UNLEASHING).func_76458_c();
                        int duration = entity.func_70660_b(PotionInit.UNLEASHING).func_76459_b();
                        if (!entity.field_70170_p.field_72995_K) {
                            if (entity.field_70173_aa % 60 == 0) {
                                entity.func_70690_d(new PotionEffect(PotionInit.UNLEASHING, duration, Math.min(level + 1, 9)));
                            }
                            if (entity.field_70173_aa % (21 - level * 2) == 0) {
                                EntityEnergyBurst shot = new EntityEnergyBurst(entity.field_70170_p, entity);
                                shot.shootNoVel(entity, entity.field_70125_A, entity.field_70177_z, 0.0F, 2.0F, 0.0F);
                                entity.field_70170_p.func_184133_a((EntityPlayer)null, entity.func_180425_c(), SoundInit.LASER_WEAPON_7, SoundCategory.PLAYERS, 0.4F, 0.8F + entity.field_70170_p.field_73012_v.nextFloat() * 0.4F);
                            }
                        }
                    }
                }
            }
        "#).unwrap();
        let fields = BTreeSet::from(["UNLEASHING".to_owned()]);
        let projectiles = BTreeMap::from([("EntityEnergyBurst".to_owned(), "energyburst".to_owned())]);
        let plans = scan_legacy_effect_tick_runtime(&[temp.path().to_path_buf()], &fields, &projectiles);
        assert_eq!(plans.len(), 1);
        assert_eq!(plans[0].effect_field, "UNLEASHING");
        assert_eq!(plans[0].refresh_interval_ticks, 60);
        assert_eq!(plans[0].burst_interval_base, 21);
        assert_eq!(plans[0].burst_interval_level_scale, 2);
        assert_eq!(plans[0].projectile_registry_name, "energyburst");
        assert_eq!(plans[0].burst_sound_id, "laser_weapon_7");
        assert!((plans[0].burst_pitch_variance - 0.4).abs() < 0.001);
        assert!((plans[0].burst_speed - 2.0).abs() < 0.001);
        let generated = generate_held_item_events_java("com.example", &[], &plans);
        assert!(generated.contains("import com.example.registry.ModEntities;"));
        assert!(generated.contains("ModEntities.SND_LASER_WEAPON_7.get()"));
        assert!(generated.contains("ModEntities.PROJECTILE_ENERGYBURST.get()"));
        assert!(generated.contains("shot.shootFromRotation(living, living.getXRot(), living.getYRot(), 0F, 2F, 0F)"));
        assert!(!generated.contains("living.getDeltaMovement()"));
        assert!(generated.contains("shot.hasImpulse = true"));
    }
    #[test]
    fn sums_repeated_straight_line_stack_consumption_without_merging_branch_paths() {
        assert_eq!(source_stack_consume_count("stack.shrink(1); stack.shrink(1);"), Some(2));
        assert_eq!(source_stack_consume_count("stack.shrink(2); stack.stackSize -= 3;"), Some(5));
        assert_eq!(
            source_stack_consume_count("if (ready) { stack.shrink(1); stack.shrink(1); }"),
            None
        );
        assert_eq!(
            source_stack_consume_count("ready ? stack.shrink(1) : stack.shrink(2)"),
            None
        );
    }

    #[test]
    fn recovers_literal_stack_size_decrement_counts_and_rejects_dynamic_counts() {
        assert_eq!(source_stack_consume_count("stack.stackSize--"), Some(1));
        assert_eq!(source_stack_consume_count("stack.stackSize -= 5"), Some(5));
        assert_eq!(source_stack_consume_count("stack.stackSize -= amount"), None);
        assert_eq!(source_stack_consume_count("stack.shrink(amount)"), None);
    }



    #[test]
    fn recovers_block_use_that_requires_not_sneaking() {
        use crate::source::forge::common::blocks::source::BlockSource;
        let source = r#"
            public class ItemNoSneakPlacer extends Item {
                public boolean onItemUse(ItemStack stack, EntityPlayer player, World world, BlockPos pos) {
                    if (player.isSneaking()) return false;
                    world.setBlockState(pos, BlockInit.TEST_BLOCK.getDefaultState());
                    stack.shrink(1);
                    return true;
                }
            }
        "#;
        let blocks = vec![BlockSource {
            class_name: "xol/lostinfinity/block/BlockTestBlock".into(),
            superclass: "Block".into(),
            registry_name: "lostinfinity:test_block".into(),
            source_path: "BlockTestBlock.java".into(),
            source_text: String::new(),
        }];
        let plan = source_held_plan_with_blocks(
            "no_sneak_placer", "ItemNoSneakPlacer", source, &BTreeSet::new(), &blocks
        ).expect("non-sneaking block placement should be recovered");
        let placement = plan.use_on_block.as_ref().expect("block placement adapter");
        assert!(!placement.requires_sneaking);
        assert!(placement.requires_not_sneaking);
        let generated = generate_held_item_java("com.example", "HeldNoSneakPlacer", &plan, &[]);
        assert!(generated.contains("player == null || player.isShiftKeyDown()"));
        assert!(generated.contains("stack.shrink(1)"));
    }

    #[test]
    fn recovers_sneaking_block_placement_inside_positive_condition() {
        use crate::source::forge::common::blocks::source::BlockSource;
        let source = r#"
            public class ItemSneakBranchPlacer extends Item {
                public boolean onItemUse(ItemStack stack, EntityPlayer player, World world, BlockPos pos) {
                    if (player.isSneaking()) {
                        world.setBlockState(pos, BlockInit.TEST_BLOCK.getDefaultState());
                        stack.shrink(1);
                        return true;
                    }
                    return false;
                }
            }
        "#;
        let blocks = vec![BlockSource {
            class_name: "xol/lostinfinity/block/BlockTestBlock".into(),
            superclass: "Block".into(),
            registry_name: "lostinfinity:test_block".into(),
            source_path: "BlockTestBlock.java".into(),
            source_text: String::new(),
        }];
        let plan = source_held_plan_with_blocks(
            "sneak_branch_placer", "ItemSneakBranchPlacer", source,
            &BTreeSet::new(), &blocks
        ).expect("positive sneaking branch should be recovered");
        let placement = plan.use_on_block.as_ref().expect("block placement adapter");
        assert!(placement.requires_sneaking);
        assert!(!placement.requires_not_sneaking);
    }

    #[test]
    fn recovers_source_block_use_sneaking_requirement() {
        use crate::source::forge::common::blocks::source::BlockSource;
        let source = r#"
            public class ItemSneakPlacer extends Item {
                public boolean onItemUse(ItemStack stack, EntityPlayer player, World world, BlockPos pos) {
                    if (!player.isSneaking()) return false;
                    if (world.isRemote) return true;
                    world.setBlockState(pos, BlockInit.TEST_BLOCK.getDefaultState());
                    stack.shrink(2);
                    return true;
                }
            }
        "#;
        let blocks = vec![BlockSource {
            class_name: "xol/lostinfinity/block/BlockTestBlock".into(),
            superclass: "Block".into(),
            registry_name: "lostinfinity:test_block".into(),
            source_path: "BlockTestBlock.java".into(),
            source_text: String::new(),
        }];
        let plan = source_held_plan_with_blocks(
            "sneak_placer", "ItemSneakPlacer", source, &BTreeSet::new(), &blocks
        ).expect("source block interaction should be recovered");
        let placement = plan.use_on_block.as_ref().expect("source placement adapter");
        assert!(placement.requires_sneaking);
        assert_eq!(placement.consume_count, 2);
        let generated = generate_held_item_java("com.example", "HeldSneakPlacer", &plan, &[]);
        assert!(generated.contains("player == null || !player.isShiftKeyDown()"));
        assert!(generated.contains("stack.shrink(2)"));
    }


    #[test]
    fn recovers_n_state_mode_cycles_and_resolves_each_registered_elementium_bow_limit() {
        let temp = tempdir().unwrap();
        let source_root = temp.path();
        let item_source = r#"
            public class ItemElementiumBow extends ItemCooldown implements IModeSelect {
                private int elements_stored;
                public ItemElementiumBow(String regName, int numElements) {
                    this.elements_stored = numElements;
                }
                public void modeUpdate(ItemStack stack, EntityPlayer player) {
                    if (!stack.hasTagCompound()) {
                        stack.setTagCompound(new NBTTagCompound());
                        stack.getTagCompound().setInteger("elements_data", 0);
                        stack.getTagCompound().setInteger("elements_stored", this.elements_stored);
                    }
                    if (!stack.getTagCompound().hasKey("elements_stored")) {
                        stack.getTagCompound().setInteger("elements_stored", this.elements_stored);
                    }
                    int new_element = stack.getTagCompound().getInteger("elements_data") + 1;
                    if (new_element >= stack.getTagCompound().getInteger("elements_stored")) {
                        new_element = 0;
                    }
                    stack.getTagCompound().setInteger("elements_data", new_element);
                }
            }
        "#;
        fs::write(source_root.join("ItemElementiumBow.java"), item_source).unwrap();
        fs::write(source_root.join("ItemInit.java"), r#"
            class ItemInit {
                Item elementiumBowMK1 = new ItemElementiumBow("elementium_bow_mk1", 4);
                Item elementiumBowMK2 = new ItemElementiumBow("elementium_bow_mk2", 5);
                Item elementiumBowMK3 = new ItemElementiumBow("elementium_bow_mk3", 7);
            }
        "#).unwrap();

        let plan = source_item_mode_update_plan("elementium_bow_mk3", item_source)
            .expect("N-state IModeSelect plan");
        assert_eq!(plan.tag, "elements_data");
        assert!(plan.integer_mode);
        assert_eq!(plan.cycle_limit_tag.as_deref(), Some("elements_stored"));
        for (id, expected) in [
            ("elementium_bow_mk1", 4),
            ("elementium_bow_mk2", 5),
            ("elementium_bow_mk3", 7),
        ] {
            assert_eq!(
                source_mode_cycle_limit(
                    &[source_root.to_path_buf()], "ItemElementiumBow", item_source, id,
                    plan.cycle_limit_tag.as_deref().unwrap()
                ),
                Some(expected),
                "{id} must retain its own constructor-defined element count"
            );
        }
    }

}


#[cfg(test)]
mod wrap_mode_cycle_tests {
    use super::*;

    #[test]
    fn recovers_generic_periodic_held_movement_aura_from_thunder_bauble_shape() {
        let source = r#"
            class ItemAura extends Item implements IHeldTick {
                public void heldTick(EntityPlayer player, EnumHand hand, ItemStack stack) {
                    World world = player.field_70170_p;
                    if (player.field_70173_aa % 20 == 0) { this.playSound(SoundInit.ITEM_THUNDERBAUBLE, SoundCategory.PLAYERS, MOVING, 0.7F, 1.0F); }
                    if (player.field_70173_aa % 5 == 0) {
                        for (EntityLivingBase li : world.func_72872_a(EntityLivingBase.class,
                                player.func_174813_aQ().func_72314_b((double)6.0F, (double)5.0F, (double)6.0F))) {
                            if (li.getUniqueID() != player.getUniqueID()) {
                                li.func_70024_g(Math.signum(player.field_70165_t - li.field_70165_t) * (double)-1.5F,
                                    0.2D, Math.signum(player.field_70161_v - li.field_70161_v) * (double)-1.5F);
                            }
                        }
                    }
                    float maxSpd = 1.5F;
                    if (player.isSprinting()) { maxSpd = 2.0F; }
                    else if (player.isSneaking()) { maxSpd = 1.0F; }
                    if (player.field_70159_w > (double)(-maxSpd) && player.field_70159_w < (double)maxSpd
                            && player.field_70179_y > (double)(-maxSpd) && player.field_70179_y < (double)maxSpd) {
                        player.field_70159_w *= (double)1.2F;
                        player.field_70179_y *= (double)1.2F;
                        player.field_70181_x *= (double)1.02F;
                    }
                }
            }
        "#;
        let plan = source_held_movement_plan(&crate::source::java::strip_java_comments(source))
            .expect("periodic held movement should be recovered");
        assert_eq!(plan.interval_ticks, 5);
        assert_eq!((plan.radius_x, plan.radius_y, plan.radius_z), (6.0, 5.0, 6.0));
        assert_eq!(plan.push_horizontal, 1.5);
        assert_eq!(plan.push_vertical, 0.2);
        assert_eq!(plan.base_max_speed, 1.5);
        assert_eq!(plan.sprint_max_speed, 2.0);
        assert_eq!(plan.sneak_max_speed, 1.0);
        assert_eq!(plan.horizontal_acceleration, 1.2);
        assert_eq!(plan.vertical_acceleration, 1.02);
    }

    #[test]
    fn resolves_elementium_bow_tier_cycle_limits_from_registry_constructor_arguments() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("src");
        fs::create_dir_all(&root).unwrap();

        let source = r#"
            class ItemElementiumBow extends ItemCooldown implements IModeSelect {
                private int elements_stored;
                public ItemElementiumBow(String regName, int numElements) {
                    this.elements_stored = numElements;
                }
                public void modeUpdate(ItemStack stack, EntityPlayer player) {
                    if (!stack.func_77942_o()) {
                        stack.func_77982_d(new NBTTagCompound());
                        stack.func_77978_p().func_74768_a("elements_data", 0);
                        stack.func_77978_p().func_74768_a("elements_stored", this.elements_stored);
                    }
                    if (!stack.func_77978_p().func_74764_b("elements_stored")) {
                        stack.func_77978_p().func_74768_a("elements_stored", this.elements_stored);
                    }
                    int new_element = stack.func_77978_p().func_74762_e("elements_data") + 1;
                    if (new_element >= stack.func_77978_p().func_74762_e("elements_stored")) {
                        new_element = 0;
                    }
                    stack.func_77978_p().func_74768_a("elements_data", new_element);
                }
            }
        "#;
        fs::write(root.join("ItemElementiumBow.java"), source).unwrap();
        fs::write(root.join("ItemInit.java"), r#"
            class ItemInit {
                static ItemElementiumBow mk1 = new ItemElementiumBow("elementium_bow_mk1", 4);
                static ItemElementiumBow mk2 = new ItemElementiumBow("elementium_bow_mk2", 5);
                static ItemElementiumBow mk3 = new ItemElementiumBow("elementium_bow_mk3", 7);
            }
        "#).unwrap();

        let mode = source_item_mode_update_plan("elementium_bow_mk1", source)
            .expect("Elementium Bow N-state IModeSelect cycle");
        assert_eq!(mode.tag, "elements_data");
        assert_eq!(mode.integer_mode, true);
        assert_eq!(mode.cycle_limit_tag.as_deref(), Some("elements_stored"));

        for (registry_name, expected) in [
            ("elementium_bow_mk1", 4),
            ("elementium_bow_mk2", 5),
            ("elementium_bow_mk3", 7),
        ] {
            assert_eq!(
                source_mode_cycle_limit(&[root.clone()], "ItemElementiumBow", source, registry_name, "elements_stored"),
                Some(expected),
                "registered tier {registry_name} should retain its own element count"
            );
        }
    }

    #[test]
    fn recovers_model_data_offset_from_override_only_item_models() {
        let temp = tempfile::tempdir().unwrap();
        let model_root = temp.path().join("assets/lostinfinity/models/item");
        fs::create_dir_all(&model_root).unwrap();

        fs::write(model_root.join("dawn_of_eternity.json"), r#"{
            "parent": "item/generated",
            "overrides": [
                {"predicate": {"lostinfinity:mode": 0}, "model": "lostinfinity:item/blade_of_eternity_ascendum"},
                {"predicate": {"lostinfinity:mode": 1}, "model": "lostinfinity:item/blade_of_eternity_restorum"}
            ]
        }"#).unwrap();
        fs::write(model_root.join("dusk_of_eternity.json"), r#"{
            "parent": "item/generated",
            "overrides": [
                {"predicate": {"lostinfinity:mode": 0}, "model": "lostinfinity:item/blade_of_eternity_hexcorum"},
                {"predicate": {"lostinfinity:mode": 1}, "model": "lostinfinity:item/blade_of_eternity_sentinum"}
            ]
        }"#).unwrap();
        fs::write(model_root.join("elementium_bow_mk1.json"), r#"{
            "parent": "item/generated",
            "textures": {"layer0": "lostinfinity:items/elementium_bow_air"},
            "overrides": [
                {"predicate": {"lostinfinity:mode": 0.25}, "model": "lostinfinity:item/elementium_bow_water"}
            ]
        }"#).unwrap();
        let roots = [temp.path().to_path_buf()];
        assert_eq!(source_item_mode_model_data_offset(&roots, "lostinfinity:dawn_of_eternity"), 1);
        assert_eq!(source_item_mode_model_data_offset(&roots, "lostinfinity:dusk_of_eternity"), 1);
        assert_eq!(source_item_mode_model_data_offset(&roots, "lostinfinity:elementium_bow_mk1"), 0);
    }

    #[test]
    fn recovers_wrap_and_multi_state_mode_cycles() {
        let skycrab = r#"class ItemSkycrabController implements IModeSelect {
            public void modeUpdate(ItemStack stack, EntityPlayer player) {
                int current_mode = stack.func_77978_p().func_74762_e("use_mode");
                ++current_mode;
                if (current_mode == 3) { current_mode = 0; }
                stack.func_77978_p().func_74768_a("use_mode", current_mode);
            } }"#;
        let plan = source_item_mode_update_plan("lostinfinity:skycrab_controller", skycrab).expect("wrap cycle");
        assert_eq!((plan.tag.as_str(), plan.integer_mode, plan.cycle_limit), ("use_mode", true, Some(3)));

        let wormhole = r#"class ItemWormholeRifle implements IModeSelect {
            public void modeUpdate(ItemStack stack, EntityPlayer player) {
                int type = stack.func_77978_p().func_74762_e("usetype_data");
                int newType;
                if (type < 4) { newType = type + 1; } else { newType = 0; }
                stack.func_77978_p().func_74768_a("usetype_data", newType);
            } }"#;
        let plan = source_item_mode_update_plan("lostinfinity:wormhole_rifle", wormhole).expect("less-than cycle");
        assert_eq!((plan.tag.as_str(), plan.cycle_limit), ("usetype_data", Some(5)));

        let selector = r#"class ItemTheSelector implements IModeSelect {
            public void modeUpdate(ItemStack stack, EntityPlayer player) {
                stack.func_77978_p().func_74757_a("cycling_style", !stack.func_77978_p().func_74767_n("cycling_style"));
            } }"#;
        let plan = source_item_mode_update_plan("lostinfinity:the_selector", selector).expect("negated boolean");
        assert_eq!((plan.tag.as_str(), plan.integer_mode), ("cycling_style", false));
    }
}


#[cfg(test)]
mod marked_block_action_tests {
    use super::*;
    use crate::source::forge::common::blocks::source::BlockSource;

    #[test]
    fn recovers_nuclear_receiver_markers_cooldowns_trace_and_mode_action() {
        let source = r#"
            public class ItemNuclearReceiver extends ItemCooldown
                    implements IModeSelect, ICustomRaytrace {
                private static final int MAX_BOMB = 3;
                public ActionResult<ItemStack> func_77659_a(World worldIn, EntityPlayer playerIn, EnumHand handIn) {
                    ItemStack stack = playerIn.getHeldItem(handIn);
                    if (!this.showDurabilityBar(stack)) {
                        if (!worldIn.isRemote) {
                            CustomRayTraceResult trace_result = this.simpleBlockTrace(worldIn, playerIn, 60);
                            if (trace_result != null) {
                                BlockInit.nuclearBomb.getDefaultState();
                                stack.getTagCompound().setInteger("BombX" + 0, trace_result.getResultPos().getX());
                                stack.getTagCompound().setInteger("BombY" + 0, trace_result.getResultPos().getY());
                                stack.getTagCompound().setInteger("BombZ" + 0, trace_result.getResultPos().getZ());
                            }
                        }
                        stack.getTagCompound().setInteger("ComplexCooldown", 150);
                        stack.getTagCompound().setLong("lastUse", System.currentTimeMillis());
                    }
                    return super.onItemRightClick(worldIn, playerIn, handIn);
                }
                private void clearBombs(ItemStack stack) {
                    for (int i = 0; i < 3; i++) {
                        stack.getTagCompound().setInteger("BombX" + i, -10);
                        stack.getTagCompound().setInteger("BombY" + i, -10);
                        stack.getTagCompound().setInteger("BombZ" + i, -10);
                    }
                }
                private boolean areNoBombs(ItemStack stack) { return true; }
                public void modeUpdate(ItemStack stack, EntityPlayer player) {
                    if (!areNoBombs(stack)) {
                        World world = player.world;
                        EntityNuclearExplosion bomb = new EntityNuclearExplosion(world);
                        world.func_175698_g(new BlockPos(0, 0, 0));
                        clearBombs(stack);
                        world.playSound(null, player.getPosition(), SoundInit.GENERIC_WEAPON_3, SoundCategory.MASTER, 1.5F, 1.0F);
                    }
                    stack.getTagCompound().setInteger("ComplexCooldown", 14000);
                }
                protected boolean hasSimpleCooldown() { return false; }
            }
        "#;
        let blocks = vec![BlockSource {
            class_name: "BlockNuclearBomb".to_owned(),
            superclass: "BlockBasicNoDrop".to_owned(),
            registry_name: "lostinfinity:nuclear_bomb".to_owned(),
            source_path: "BlockInit.java".to_owned(),
            source_text: String::new(),
        }];
        let plan = source_marked_block_action_plan(
            "lostinfinity:nuclear_receiver", source, &blocks
        ).expect("Nuclear Receiver's source-driven marker action");
        assert_eq!(plan.registry_name, "nuclear_receiver");
        assert_eq!(plan.block_registry_name, "lostinfinity:nuclear_bomb");
        assert_eq!(plan.marker_count, 3);
        assert_eq!(plan.trace_distance, 60);
        assert_eq!(plan.placement_cooldown_millis, 150);
        assert_eq!(plan.detonation_cooldown_millis, 14_000);
        let held_plan = source_held_plan(
            "lostinfinity:nuclear_receiver", "ItemNuclearReceiver", source, &BTreeSet::new()
        ).expect("held cooldown plan");
        assert!(held_plan.stack_uses_complex_cooldown);
        let generated_item = generate_held_item_java(
            "com.example", "HeldNuclearReceiver", &held_plan, &[]
        );
        assert!(generated_item.contains("public boolean isBarVisible(ItemStack stack)"));
        assert!(generated_item.contains(r#"cooldownData.getInt("ComplexCooldown")"#));
        assert_eq!(plan.marker_sentinel, -10);
        assert_eq!(plan.pull_ticks, 160);
        assert_eq!(plan.lifetime_ticks, 200);
        assert_eq!(plan.inner_true_damage_multiplier, 2.0);
        assert_eq!(plan.outer_max_health_multiplier, 4.0);
        assert_eq!(plan.removed_lives, 8);
    }

    #[test]
    fn ignores_mode_items_without_marked_block_detonation_callbacks() {
        let source = r#"
            public class ItemSimpleMode implements IModeSelect {
                public void modeUpdate(ItemStack stack, EntityPlayer player) {
                    stack.getTagCompound().setInteger("mode", stack.getTagCompound().getInteger("mode") + 1);
                }
            }
        "#;
        assert!(source_marked_block_action_plan("simple_mode", source, &[]).is_none());
    }
}
