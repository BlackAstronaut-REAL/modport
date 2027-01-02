//! Shared source and bytecode recovery for legacy projectile behavior.
//!
//! This module recovers projectile launch, impact, return, split, gravity,
//! selection, and trail contracts without generating target Java.

use regex::Regex;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Default)]
pub(crate) struct ProjectileHealthConditions {
    pub(crate) attacker_health_min_fraction: Option<f32>,
    pub(crate) attacker_health_max_fraction: Option<f32>,
    pub(crate) target_health_min_fraction: Option<f32>,
    pub(crate) target_health_max_fraction: Option<f32>,
}

#[derive(Debug, Clone)]
pub(crate) struct ProjectileImpactRule {
    pub(crate) form: u8,
    pub(crate) divisor: u32,
    pub(crate) multiplier: f32,
    pub(crate) additional_target_multiplier: f32,
    pub(crate) true_damage_multiplier: Option<f32>,
    pub(crate) upgraded_true_damage_multiplier: Option<f32>,
    pub(crate) damage_classes: Vec<String>,
    pub(crate) attacker_min_fraction: Option<f32>,
    pub(crate) attacker_max_fraction: Option<f32>,
    pub(crate) target_min_fraction: Option<f32>,
    pub(crate) target_max_fraction: Option<f32>,
    pub(crate) target_effect: Option<String>,
    pub(crate) target_effect_required: Option<bool>,
    pub(crate) consume_target_effect: bool,
    pub(crate) apply_target_effect_duration: Option<u32>,
}

#[derive(Debug, Clone)]
pub(crate) struct ProjectileReturnProfile {
    pub(crate) item_lock_tag: String,
    pub(crate) return_distance: f32,
    pub(crate) initial_speed: f32,
    pub(crate) maximum_speed: f32,
    pub(crate) speed_increment: f32,
    pub(crate) flight_timeout_ticks: Option<u32>,
    pub(crate) essence_tag: Option<String>,
}

#[derive(Debug, Clone)]
pub(crate) struct ProjectileSplitProfile {
    pub(crate) delay_ticks: u32,
    pub(crate) child_count: u32,
    pub(crate) child_velocity: f32,
    pub(crate) child_inaccuracy: f32,
    pub(crate) sound_id: Option<String>,
    pub(crate) sound_volume: f32,
    pub(crate) sound_pitch: f32,
}

#[derive(Debug, Clone)]
pub(crate) struct ProjectileChildSpawnProfile {
    pub(crate) child_class_name: String,
    pub(crate) child_registry_name: String,
    pub(crate) interval_ticks: u32,
    pub(crate) child_count: u32,
    pub(crate) child_velocity: f32,
    pub(crate) child_inaccuracy: f32,
    pub(crate) spawn_height_offset: f32,
    /// Symmetric random scatter added independently to each spawn coordinate.
    pub(crate) randomized_spawn_offset_radius: f32,
    /// Horizontal displacement along the rotated parent trajectory.
    pub(crate) spawn_motion_offset_scale: f32,
    /// The original tick method randomizes its inherited trajectory direction.
    pub(crate) randomized_spawn_direction: bool,
}

#[derive(Debug, Clone)]
pub(crate) struct ProjectileAreaEffect {
    pub(crate) effect_registry_name: String,
    pub(crate) duration_ticks: u32,
    pub(crate) amplifier: u32,
    /// This effect is inside a branch gated by a successful damage result.
    pub(crate) on_successful_hit: bool,
    /// This effect is inside the entity-hit branch, not the projectile's area loop.
    pub(crate) direct_hit_only: bool,
}

#[derive(Debug, Clone)]
pub(crate) struct ProjectileHomingProfile {
    /// Half-width of the legacy axis-aligned nearest-target search cube.
    pub(crate) search_radius: f32,
    /// Steering acceleration applied to the difference between desired and current unit direction.
    pub(crate) steering_speed: f32,
    /// Do not acquire or steer toward a target until this many ticks have elapsed.
    pub(crate) start_delay_ticks: u32,
    /// Discard the projectile once its legacy age cutoff is exceeded.
    pub(crate) flight_timeout_ticks: u32,
    /// Aim above the target's feet by target height divided by this value.
    pub(crate) target_height_divisor: f32,
}

#[derive(Debug, Clone)]
pub(crate) struct ProjectileTickFieldProfile {
    pub(crate) radius_x: f32,
    pub(crate) radius_y: f32,
    pub(crate) radius_z: f32,
    pub(crate) pull_x: f32,
    pub(crate) pull_y: f32,
    pub(crate) pull_z: f32,
    pub(crate) damage_interval_ticks: u32,
    pub(crate) damage_distance: f32,
    pub(crate) damage_divisor: u32,
    pub(crate) particle_registry_name: Option<String>,
    pub(crate) particle_count_per_tick: u32,
    /// Multiplier for the source getROD(n) random offset around the projectile.
    pub(crate) particle_offset_scale: f32,
}

#[derive(Debug, Clone)]
pub(crate) struct ProjectileImpactProfile {
    pub(crate) area_radius: Option<f32>,
    pub(crate) area_effects: Vec<ProjectileAreaEffect>,
    /// Ordinary hurt/attackEntityFrom amount recovered from a verified hit target.
    pub(crate) direct_hit_damage: Option<f32>,
    /// Legacy collision code explicitly kills the entity returned by the hit result.
    pub(crate) kill_target_on_direct_hit: bool,
    /// Fraction of the thrower's max health restored on a direct entity hit.
    pub(crate) thrower_heal_max_health_fraction: Option<f32>,
    /// Different registered projectiles created by this entity during its tick.
    pub(crate) child_spawns: Vec<ProjectileChildSpawnProfile>,
    pub(crate) rules: Vec<ProjectileImpactRule>,
    pub(crate) boost_negative_effects_on_hit: bool,
    pub(crate) return_behavior: Option<ProjectileReturnProfile>,
    pub(crate) block_impact_only: bool,
    pub(crate) accumulate_pierced_targets: bool,
    pub(crate) excluded_entity_class: Option<String>,
    pub(crate) selection_patterns: Vec<String>,
    pub(crate) zero_gravity: bool,
    /// Exact literal gravity returned by the legacy projectile class, when recoverable.
    pub(crate) gravity: Option<f32>,
    pub(crate) homing_behavior: Option<ProjectileHomingProfile>,
    /// Repeating in-flight entity field (pull and periodic close-range damage).
    pub(crate) tick_field_behavior: Option<ProjectileTickFieldProfile>,
    pub(crate) split_behavior: Option<ProjectileSplitProfile>,
}

#[derive(Debug, Clone)]
pub(crate) struct ProjectileRecord {
    pub(crate) id: String,
    pub(crate) class_name: String,
    pub(crate) source_path: String,
    pub(crate) bound_item: Option<String>,
    pub(crate) bound_items: Vec<String>,
    pub(crate) primary_bound_items: Vec<String>,
    pub(crate) is_arrow: bool,
    pub(crate) is_fireball: bool,
    pub(crate) impact: Option<ProjectileImpactProfile>,
}

/// Infer the return-to-owner contract from bytecode/decompiled source patterns.
pub(crate) fn projectile_return_profile(source_text: &str) -> Option<ProjectileReturnProfile> {
    let source = crate::source::java::strip_java_comments(source_text);
    let lower = source.to_ascii_lowercase();
    let rebound = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(?:rebound|returning)\s*=\s*true"
    ).ok()?.is_match(&source);
    let owner = crate::parsing::regex_cache::cached_regex(
        r"(?is)(?:getThrower|func_85052_h|getOwner)\s*\("
    ).ok()?.is_match(&source);
    let inventory = crate::parsing::regex_cache::cached_regex(
        r"(?is)(?:func_70441_a|addItemStackToInventory|inventory\s*\.\s*add)"
    ).ok()?.is_match(&source);
    if !rebound || !owner || !inventory { return None; }

    let lock_tag = crate::parsing::regex_cache::cached_regex(
        r#"(?is)(?:func_74768_a|setInteger|putInt)\s*\(\s*"([^"]+)"\s*,\s*0\s*\)"#
    ).ok()?.captures(&source)
        .and_then(|capture| capture.get(1))
        .map(|value| value.as_str().to_owned())?;
    let return_distance = crate::parsing::regex_cache::cached_regex(
        r"(?is)(?:length|func_72433_c)\s*\(\s*\)\s*<\s*(?:\(double\)\s*)?(\d+(?:\.\d+)?)[fFdD]?"
    ).ok()?.captures(&source)
        .and_then(|capture| capture.get(1))
        .and_then(|value| value.as_str().parse::<f32>().ok())
        .filter(|value| value.is_finite() && *value > 0.1 && *value <= 32.0)?;
    let initial_speed = crate::parsing::regex_cache::cached_regex(
        r"(?is)(?:double|float)\s+speed\s*=\s*(\d+(?:\.\d+)?)[fFdD]?"
    ).ok()?.captures(&source)
        .and_then(|capture| capture.get(1))
        .and_then(|value| value.as_str().parse::<f32>().ok())
        .filter(|value| value.is_finite() && *value > 0.0 && *value <= 4.0)?;
    let maximum_speed = crate::parsing::regex_cache::cached_regex(
        r"(?is)speed\s*<\s*(?:\(double\)\s*)?(\d+(?:\.\d+)?)[fFdD]?"
    ).ok()?.captures(&source)
        .and_then(|capture| capture.get(1))
        .and_then(|value| value.as_str().parse::<f32>().ok())
        .filter(|value| value.is_finite() && *value >= initial_speed && *value <= 16.0)?;
    let speed_increment = crate::parsing::regex_cache::cached_regex(
        r"(?is)speed\s*\+=\s*(\d+(?:\.\d+)?)[fFdD]?"
    ).ok()?.captures(&source)
        .and_then(|capture| capture.get(1))
        .and_then(|value| value.as_str().parse::<f32>().ok())
        .filter(|value| value.is_finite() && *value > 0.0 && *value <= 4.0)?;
    let flight_timeout_ticks = crate::parsing::regex_cache::cached_regex(
        r"(?is)(?:ticksExisted|field_70173_aa|tickCount)\s*>\s*(\d+)"
    ).ok().and_then(|regex| regex.captures(&source))
        .and_then(|capture| capture.get(1))
        .and_then(|value| value.as_str().parse::<u32>().ok())
        .filter(|value| (1..=12_000).contains(value));
    let essence_tag = if lower.contains("++this.essence") {
        crate::parsing::regex_cache::cached_regex(
            r#"(?is)(?:func_74768_a|setInteger|putInt)\s*\(\s*"([^"]+)"\s*,\s*this\s*\.\s*essence\s*\)"#
        ).ok().and_then(|regex| regex.captures(&source))
            .and_then(|capture| capture.get(1))
            .map(|value| value.as_str().to_owned())
    } else { None };
    Some(ProjectileReturnProfile {
        item_lock_tag: lock_tag, return_distance, initial_speed, maximum_speed,
        speed_increment, flight_timeout_ticks, essence_tag,
    })
}

/// Recover delayed splitting from the projectile's own tick method. This is
/// source-pattern driven: a disabled flag is armed by a launcher, then a timer
/// spawns same-class children with inherited ownership and recovered heading.
pub(crate) fn source_projectile_split_profile(source_text: &str) -> Option<ProjectileSplitProfile> {
    let source = crate::source::java::strip_java_comments(source_text);
    let tick_pattern = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(?:func_70071_h_|onUpdate|tick)\s*\([^)]*\)\s*\{"
    ).ok()?;
    let tick = tick_pattern.find(&source)?;
    let open = tick.end().checked_sub(1)?;
    let (body, _) = crate::source::java::extract_balanced(&source, open, '{', '}').ok()?;

    let flag = crate::parsing::regex_cache::cached_regex(
        r"(?is)\bboolean\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*false\b"
    ).ok()?.captures(&source)?.get(1)?.as_str().to_owned();
    if !body.contains(&flag) { return None; }

    let class_name = crate::parsing::regex_cache::cached_regex(
        r"(?is)\bclass\s+([A-Za-z_$][A-Za-z0-9_$]*)"
    ).ok()?.captures(&source)?.get(1)?.as_str().to_owned();
    let delay_ticks = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(?:field_70173_aa|ticksExisted|tickCount)\s*>=\s*(\d+)"
    ).ok()?.captures(&body)?.get(1)?.as_str().parse::<u32>().ok()?;
    if !(1..=1200).contains(&delay_ticks) { return None; }

    let child_constructor = format!(r"(?is)\bnew\s+{}\s*\(", regex::escape(&class_name));
    let child_constructor = crate::parsing::regex_cache::cached_regex(&child_constructor).ok()?;
    if !child_constructor.is_match(&body)
        || (!body.contains("setThrower") && !body.contains("setOwner"))
        || (!body.contains("func_70186_c") && !body.contains("setThrowableHeading") && !body.contains(".shoot("))
    {
        return None;
    }

    // Fear Bomb's client tick has a separate two-particle loop before the
    // server-side split loop. Select the loop that actually constructs children.
    let loop_pattern = crate::parsing::regex_cache::cached_regex(
        r"(?is)\bfor\s*\(\s*(?:int|var)\s+[A-Za-z_$][A-Za-z0-9_$]*\s*=\s*0\s*;\s*[A-Za-z_$][A-Za-z0-9_$]*\s*<\s*(\d+)\s*;\s*[^)]*\)"
    ).ok()?;
    let child_count = loop_pattern.captures_iter(&body).find_map(|capture| {
        let matched = capture.get(0)?;
        let after_header = &body[matched.end()..];
        let whitespace = after_header.len() - after_header.trim_start().len();
        let open = matched.end() + whitespace;
        if !body[open..].starts_with('{') { return None; }
        let (loop_body, _) = crate::source::java::extract_balanced(&body, open, '{', '}').ok()?;
        if !child_constructor.is_match(&loop_body) { return None; }
        capture.get(1)?.as_str().parse::<u32>().ok()
    })?;
    if !(1..=256).contains(&child_count) { return None; }

    let heading = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(?:func_70186_c|setThrowableHeading|shoot)\s*\("
    ).ok()?.find(&body)?;
    let open = heading.end().checked_sub(1)?;
    let (arguments, _) = crate::source::java::extract_balanced(&body, open, '(', ')').ok()?;
    let arguments = crate::source::java::split_top_level(&arguments, ',');
    let child_velocity = arguments.get(3).and_then(|value| parse_projectile_number(value))
        .filter(|value| (0.05..=16.0).contains(value))?;
    let child_inaccuracy = arguments.get(4).and_then(|value| parse_projectile_number(value))
        .filter(|value| *value <= 64.0)?;

    let sound_id = crate::parsing::regex_cache::cached_regex(
        r"(?is)\bSoundInit\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)"
    ).ok()?.captures(&body).and_then(|capture| capture.get(1))
        .and_then(|capture| crate::conversion::sounds::normalize_legacy_sound_id(capture.as_str()));
    let sound_calls = crate::parsing::regex_cache::cached_regex(
        r"(?is)(?:func_184185_a|playSound)\s*\("
    ).ok()?;
    let (sound_volume, sound_pitch) = sound_calls.find_iter(&body).find_map(|call| {
        let open = call.end().checked_sub(1)?;
        let (arguments, _) =
            crate::source::java::extract_balanced(&body, open, '(', ')').ok()?;
        let arguments = crate::source::java::split_top_level(&arguments, ',');
        // Entity.playSound(SoundEvent, volume, pitch) and world.playSound(
        // x, y, z, SoundEvent, volume, pitch, distanceDelay) are both common.
        let sound_index = arguments.iter().position(|argument| {
            argument.contains("SoundInit.") || argument.contains("SoundEvents.")
                || argument.contains("SoundEvent")
        })?;
        let volume = arguments.get(sound_index + 1)
            .and_then(|value| parse_projectile_number(value))?;
        let pitch = arguments.get(sound_index + 2)
            .and_then(|value| parse_projectile_number(value))?;
        Some((volume, pitch))
    }).unwrap_or((1.0, 1.0));

    Some(ProjectileSplitProfile {
        delay_ticks, child_count, child_velocity, child_inaccuracy,
        sound_id, sound_volume, sound_pitch,
    })
}

pub(crate) fn projectile_selection_patterns(source_text: &str) -> Vec<String> {
    let source = crate::source::java::strip_java_comments(source_text);
    let Some(patterns) = crate::parsing::regex_cache::cached_regex(
        r#"(?is)\bPattern\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*Pattern\s*\.\s*compile\s*\(\s*"([^"]+)"\s*\)"#
    ).ok() else { return Vec::new(); };
    let patterns = patterns.captures_iter(&source).filter_map(|capture| Some((
        capture.get(1)?.as_str().to_owned(), capture.get(2)?.as_str().to_owned()
    ))).collect::<BTreeMap<_, _>>();
    // Find the declaration, not the first call site inside onHit. The
    // call commonly appears before the helper declaration in legacy classes.
    let Some(method) = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(?:(?:private|public|protected)\s+)?(?:(?:static|final|synchronized)\s+)*(?:boolean|Boolean)\s+regexMatch\s*\("
    ).ok().and_then(|regex| regex.find(&source)) else { return Vec::new(); };
    let Some(open) = method.end().checked_sub(1) else { return Vec::new(); };
    let Ok((_, signature_end)) = crate::source::java::extract_balanced(&source, open, '(', ')')
        else { return Vec::new(); };
    let Some(body_open) = source[signature_end..].find('{').map(|offset| signature_end + offset)
        else { return Vec::new(); };
    let Ok((body, _)) = crate::source::java::extract_balanced(&source, body_open, '{', '}')
        else { return Vec::new(); };
    let Some(cases) = crate::parsing::regex_cache::cached_regex(
        r"(?is)\bcase\s+(\d+)\s*:\s*return\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*\.\s*matcher\s*\("
    ).ok() else { return Vec::new(); };
    let mut groups = BTreeMap::<usize, String>::new();
    for capture in cases.captures_iter(&body) {
        let Some(index) = capture.get(1).and_then(|value| value.as_str().parse::<usize>().ok()) else { continue; };
        let Some(pattern_name) = capture.get(2).map(|value| value.as_str()) else { continue; };
        let Some(pattern) = patterns.get(pattern_name) else { continue; };
        groups.insert(index, pattern.clone());
    }
    if groups.len() < 4 || !(0..4).all(|index| groups.contains_key(&index)) { return Vec::new(); }
    (0..4).filter_map(|index| groups.get(&index).cloned()).collect()
}

pub(crate) fn projectile_gravity(source_text: &str) -> Option<f32> {
    let source = crate::source::java::strip_java_comments(source_text);
    let method = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(?:func_70185_h|getGravityVelocity|getDefaultGravity)\s*\(\s*\)"
    ).ok()?.find(&source)?;
    let open = source[method.start()..method.end()].rfind('(')
        .map(|offset| method.start() + offset)?;
    let (_, signature_end) =
        crate::source::java::extract_balanced(&source, open, '(', ')').ok()?;
    let body_open = source[signature_end..].find('{')
        .map(|offset| signature_end + offset)?;
    let (body, _) =
        crate::source::java::extract_balanced(&source, body_open, '{', '}').ok()?;
    let returns = crate::parsing::regex_cache::cached_regex(
        r"(?is)\breturn\s+(-?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?)\s*[fFdD]?\s*;"
    ).ok()?;
    let captures = returns.captures_iter(&body).collect::<Vec<_>>();
    if captures.len() != 1 {
        return None;
    }
    captures[0].get(1)?.as_str().parse::<f32>().ok()
        .filter(|value| value.is_finite() && (0.0..=2.0).contains(value))
}

pub(crate) fn projectile_zero_gravity(source_text: &str) -> bool {
    projectile_gravity(source_text).is_some_and(|gravity| gravity.abs() < f32::EPSILON)
}

fn compiled_projectile_gravity(class: &crate::bytecode::ClassFile) -> Option<f32> {
    let method = class.methods.iter().find(|method| {
        matches!(method.name.as_str(), "func_70185_h" | "getGravityVelocity" | "getDefaultGravity")
            && method.descriptor.ends_with(")F")
            || matches!(method.name.as_str(), "getDefaultGravity") && method.descriptor.ends_with(")D")
    })?;
    let code = method.code.as_ref()?;
    if !code.exception_table.is_empty() {
        return None;
    }
    let instructions = crate::bytecode::decode_instructions(&code.code).ok()?;
    if instructions.iter().any(|instruction| {
        matches!(instruction.opcode, 0x99..=0xab | 0xc6..=0xc9)
    }) {
        return None;
    }
    let returns = instructions.iter().enumerate().filter(|(_, instruction)| {
        matches!(instruction.opcode, 0xae | 0xaf)
    }).collect::<Vec<_>>();
    if returns.len() != 1 {
        return None;
    }
    let (return_index, _) = returns[0];
    instructions[..return_index].iter().rev().take(4)
        .find_map(|instruction| compiled_instruction_number(class, instruction))
        .map(|value| value as f32)
        .filter(|value| value.is_finite() && (0.0..=2.0).contains(value))
}

pub(crate) fn source_projectile_trail_profile(source_text: &str) -> Option<(String, u32)> {
    if source_text.trim().is_empty() {
        return None;
    }
    let source = crate::source::java::strip_java_comments(source_text);
    let tick = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(?:func_70071_h_|onUpdate|tick)\s*\("
    ).ok()?.find(&source)?;
    let signature_open = tick.end().checked_sub(1)?;
    let (_, signature_end) = crate::source::java::extract_balanced(
        &source, signature_open, '(', ')'
    ).ok()?;
    let body_open = source[signature_end..].find('{')
        .map(|offset| signature_end + offset)?;
    let (raw_body, _) = crate::source::java::extract_balanced(
        &source, body_open, '{', '}'
    ).ok()?;
    // Trail emissions are tick-local visual work. Expanding impact helpers
    // can duplicate methods reached via super/update delegation and inflate
    // the per-tick particle count, so inspect only the actual tick body.
    let body = raw_body;
    if !body.contains("field_72995_K")
        && !body.contains("isRemote") && !body.contains("isClientSide")
    {
        return None;
    }
    let has_width = body.contains("field_70130_N")
        || body.contains("width") || body.contains("getBbWidth");
    let has_height = body.contains("field_70131_O")
        || body.contains("height") || body.contains("getBbHeight");
    if !has_width || !has_height {
        return None;
    }
    let particle = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(?:ParticleInit|ParticleTypes)\s*\.\s*([A-Z0-9_]+)"
    ).ok()?.captures(&body)?.get(1)?.as_str().to_ascii_lowercase();
    if particle != "laser_fizzle" {
        return None;
    }
    let spawn_call = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(?:func_175688_a|addParticle)\s*\(\s*(?:ParticleInit|ParticleTypes)\s*\.\s*LASER_FIZZLE\b"
    ).ok()?.is_match(&body);
    if !spawn_call {
        return None;
    }
    let loop_counts = crate::parsing::regex_cache::cached_regex(
        r"(?is)\bfor\s*\(\s*(?:int|var)\s+[A-Za-z_$][A-Za-z0-9_$]*\s*=\s*0\s*;\s*[A-Za-z_$][A-Za-z0-9_$]*\s*<\s*(\d+)\s*;\s*[^)]*\)"
    ).ok()?;
    let particle_spawn = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(?:func_175688_a|addParticle)\s*\(\s*(?:ParticleInit|ParticleTypes)\s*\.\s*LASER_FIZZLE\b"
    ).ok()?;
    // Count only a loop that actually contains the trail particle call;
    // unrelated physics/target loops in the same tick method do not define
    // the number of particles emitted per tick.
    let mut loop_values = Vec::new();
    for capture in loop_counts.captures_iter(&body) {
        let Some(matched) = capture.get(0) else { continue; };
        let after_header = &body[matched.end()..];
        let whitespace = after_header.len() - after_header.trim_start().len();
        let open = matched.end() + whitespace;
        if !body[open..].starts_with('{') {
            continue;
        }
        let Ok((loop_body, _)) =
            crate::source::java::extract_balanced(&body, open, '{', '}') else { continue; };
        if particle_spawn.is_match(&loop_body) {
            if let Some(count) = capture.get(1).and_then(|value| value.as_str().parse::<u32>().ok()) {
                loop_values.push(count);
            }
        }
    }
    let count = if loop_values.len() == 1 {
        loop_values[0]
    } else if loop_values.is_empty() {
        // A number of legacy projectiles emit exactly one randomized trail
        // particle per client tick without wrapping the spawn in a loop.
        let matching_trail_calls = particle_spawn.find_iter(&body).count();
        if matching_trail_calls != 1 { return None; }
        1
    } else {
        return None;
    };
    (1..=32).contains(&count).then_some((particle, count))
}

pub(crate) fn projectile_instruction_integer(
    class: &crate::bytecode::ClassFile,
    instruction: &crate::bytecode::Instruction,
) -> Option<i32> {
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
                crate::bytecode::ConstantValue::Integer(value) => Some(value),
                _ => None,
            }
        }
        _ => None,
    }
}

pub(crate) fn compiled_projectile_trail_profile(
    class: &crate::bytecode::ClassFile,
) -> Option<(String, u32)> {
    let tick = class.methods.iter().find(|method| {
        matches!(method.name.as_str(), "func_70071_h_" | "tick")
    })?;
    let instructions = crate::bytecode::decode_instructions(
        &tick.code.as_ref()?.code
    ).ok()?;
    let particle = instructions.iter().find_map(|instruction| {
        if instruction.opcode != 0xb2 || instruction.operands.len() < 2 {
            return None;
        }
        let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
        let (owner, field, _) = class.member_reference(index)?;
        (owner.ends_with("/ParticleInit") || owner.ends_with(".ParticleInit"))
            .then_some(field.to_ascii_lowercase())
    })?;
    if particle != "laser_fizzle" {
        return None;
    }
    let has_particle_spawn = instructions.iter().any(|instruction| {
        if !(0xb6..=0xb9).contains(&instruction.opcode) || instruction.operands.len() < 2 {
            return false;
        }
        let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
        class.member_reference(index).is_some_and(|(_, name, _)| name == "func_175688_a")
    });
    if !has_particle_spawn {
        return None;
    }
    let has_client_guard = instructions.iter().any(|instruction| {
        if !matches!(instruction.opcode, 0xb4 | 0xb2) || instruction.operands.len() < 2 {
            return false;
        }
        let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
        class.member_reference(index).is_some_and(|(_, name, _)| {
            name == "field_72995_K" || name == "isRemote"
        })
    });
    if !has_client_guard {
        return None;
    }
    let particles_per_tick = instructions.iter()
        .filter_map(|instruction| projectile_instruction_integer(class, instruction))
        .find(|value| *value == 4)? as u32;
    Some((particle, particles_per_tick))
}

pub(crate) fn projectile_selection_type_tag(source_text: &str) -> Option<String> {
    let source = crate::source::java::strip_java_comments(source_text);
    crate::parsing::regex_cache::cached_regex(
        r#"(?is)\bsetSelectionType\s*\([^;]*(?:func_74762_e|getInteger|getInt)\s*\(\s*"([^"]+)"\s*\)"#
    ).ok()?.captures(&source)
        .and_then(|capture| capture.get(1))
        .map(|value| value.as_str().to_owned())
}

/// Include source-backed private/protected helpers reached from a collision callback.
pub(crate) fn expand_projectile_impact_helpers(source: &str, initial_body: &str) -> String {
    let Ok(declaration) = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b([A-Za-z_$][A-Za-z0-9_$]*)\s*\([^;{}]*\)\s*(?:throws\s+[^{}]+)?\{"
    ) else { return initial_body.to_owned(); };
    let mut methods = BTreeMap::<String, Vec<String>>::new();
    for capture in declaration.captures_iter(source) {
        let Some(name) = capture.get(1).map(|value| value.as_str().to_owned()) else { continue; };
        let Some(matched) = capture.get(0) else { continue; };
        let Some(open) = matched.as_str().rfind('{').map(|offset| matched.start() + offset) else { continue; };
        if let Ok((body, _)) = crate::source::java::extract_balanced(source, open, '{', '}') {
            methods.entry(name).or_default().push(body);
        }
    }
    let Ok(invocation) = crate::parsing::regex_cache::cached_regex(r"\b([A-Za-z_$][A-Za-z0-9_$]*)\s*\(") else {
        return initial_body.to_owned();
    };
    let Ok(super_dispatch) = crate::parsing::regex_cache::cached_regex(r"(?is)\bsuper\s*\.\s*$") else {
        return initial_body.to_owned();
    };
    let mut expanded = initial_body.to_owned();
    let mut queue = vec![initial_body.to_owned()];
    let mut visited = BTreeSet::<String>::new();
    let control = ["if", "for", "while", "switch", "catch", "synchronized", "new", "return", "throw"];
    for _ in 0..4 {
        let Some(current) = queue.pop() else { break; };
        for capture in invocation.captures_iter(&current) {
            let Some(name) = capture.get(1).map(|value| value.as_str()) else { continue; };
            let Some(call) = capture.get(0) else { continue; };
            // Never inline an inherited super call by accidentally resolving
            // it to this class's override with the same method name.
            if super_dispatch.is_match(&current[..call.start()]) {
                continue;
            }
            if control.contains(&name) || !visited.insert(name.to_owned()) { continue; }
            if let Some(bodies) = methods.get(name) {
                for body in bodies {
                    expanded.push_str("\n/* recovered helper: ");
                    expanded.push_str(name);
                    expanded.push_str(" */\n");
                    expanded.push_str(body);
                    queue.push(body.clone());
                }
            }
        }
    }
    expanded
}

fn projectile_direct_hit_effect_ranges(body: &str) -> Vec<(usize, usize)> {
    let Ok(if_pattern) = crate::parsing::regex_cache::cached_regex(r"(?is)\bif\s*\(") else { return Vec::new(); };
    let mut ranges = Vec::new();
    for matched in if_pattern.find_iter(body) {
        let Some(condition_open) = matched.end().checked_sub(1) else { continue; };
        let Ok((condition, condition_end)) =
            crate::source::java::extract_balanced(body, condition_open, '(', ')') else { continue; };
        let checks_entity_hit = crate::parsing::regex_cache::cached_regex(
            r"(?is)(?:field_72308_g|entityHit|getEntity\s*\(\s*\))"
        ).ok().is_some_and(|pattern| pattern.is_match(&condition));
        let requires_hit_entity = crate::parsing::regex_cache::cached_regex(
            r"(?is)(?:field_72308_g|entityHit|getEntity\s*\(\s*\))\s*!=\s*null"
        ).ok().is_some_and(|pattern| pattern.is_match(&condition));
        if !checks_entity_hit || !requires_hit_entity {
            continue;
        }
        let Some(relative_body_open) = body[condition_end..].find('{') else { continue; };
        let body_open = condition_end + relative_body_open;
        let Ok((_, branch_end)) =
            crate::source::java::extract_balanced(body, body_open, '{', '}') else { continue; };
        ranges.push((body_open + 1, branch_end));
    }
    ranges
}

fn recover_projectile_thrower_heal_max_health_fraction(body: &str) -> Option<f32> {
    let pattern = crate::parsing::regex_cache::cached_regex(
        r"(?is)(?:this\s*\.\s*)?(?:func_85052_h|getOwner)\s*\(\s*\)\s*\.\s*(?:func_70691_i|heal)\s*\(\s*(?:this\s*\.\s*)?(?:func_85052_h|getOwner)\s*\(\s*\)\s*\.\s*(?:func_110138_aP|getMaxHealth)\s*\(\s*\)\s*/\s*(\d+(?:\.\d+)?)"
    ).ok()?;
    let denominator = pattern.captures(body)?.get(1)?.as_str().parse::<f32>().ok()?;
    let fraction = 1.0 / denominator;
    (fraction.is_finite() && (0.0..=1.0).contains(&fraction)).then_some(fraction)
}

fn projectile_successful_hit_effect_ranges(body: &str) -> Vec<(usize, usize)> {
    let Ok(if_pattern) = crate::parsing::regex_cache::cached_regex(r"(?is)\bif\s*\(") else { return Vec::new(); };
    let mut ranges = Vec::new();
    for matched in if_pattern.find_iter(body) {
        let Some(condition_open) = matched.end().checked_sub(1) else { continue; };
        let Ok((condition, condition_end)) =
            crate::source::java::extract_balanced(body, condition_open, '(', ')') else { continue; };
        if !condition.contains("didSuccessfulHit") {
            continue;
        }
        let Some(relative_body_open) = body[condition_end..].find('{') else { continue; };
        let body_open = condition_end + relative_body_open;
        let Ok((branch_body, branch_end)) =
            crate::source::java::extract_balanced(body, body_open, '{', '}') else { continue; };
        if (branch_body.contains("addPotionEffect") || branch_body.contains("addEffect"))
            && (branch_body.contains("new PotionEffect") || branch_body.contains("new MobEffectInstance"))
        {
            ranges.push((body_open + 1, branch_end));
        }
    }
    ranges
}

fn recover_projectile_area_effects(body: &str, effect_registry_names: &BTreeMap<String, String>) -> Vec<ProjectileAreaEffect> {
    let Ok(constructor) = crate::parsing::regex_cache::cached_regex(r"(?is)new\s+(?:PotionEffect|MobEffectInstance)\s*\(") else { return Vec::new(); };
    let Ok(field_pattern) = crate::parsing::regex_cache::cached_regex(r"(?is)(?:PotionInit|MobEffects|Potion|Effects)\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)") else { return Vec::new(); };
    let successful_hit_ranges = projectile_successful_hit_effect_ranges(body);
    let direct_hit_ranges = projectile_direct_hit_effect_ranges(body);
    let mut effects = Vec::new();
    for matched in constructor.find_iter(body) {
        let Some(open) = matched.end().checked_sub(1) else { continue; };
        let Ok((arguments, _)) = crate::source::java::extract_balanced(body, open, '(', ')') else { continue; };
        let arguments = crate::source::java::split_top_level(&arguments, ',');
        let Some(field) = arguments.first().and_then(|value| field_pattern.captures(value)
            .and_then(|capture| capture.get(1)).map(|value| value.as_str().to_owned())) else { continue; };
        let Some(registry_name) = effect_registry_names.get(&field).cloned() else { continue; };
        let Some(duration_ticks) = arguments.get(1).and_then(|value| parse_projectile_number(value))
            .filter(|value| value.is_finite() && (1.0..=72_000.0).contains(value))
            .map(|value| value.round() as u32) else { continue; };
        let amplifier = arguments.get(2).and_then(|value| parse_projectile_number(value))
            .filter(|value| value.is_finite() && (0.0..=255.0).contains(value))
            .map(|value| value.round() as u32).unwrap_or(0);
        let on_successful_hit = successful_hit_ranges.iter().any(|(start, end)| {
            matched.start() >= *start && matched.start() < *end
        });
        let direct_hit_only = direct_hit_ranges.iter().any(|(start, end)| {
            matched.start() >= *start && matched.start() < *end
        });
        if !effects.iter().any(|effect: &ProjectileAreaEffect| effect.effect_registry_name == registry_name
            && effect.duration_ticks == duration_ticks && effect.amplifier == amplifier
            && effect.on_successful_hit == on_successful_hit
            && effect.direct_hit_only == direct_hit_only) {
            effects.push(ProjectileAreaEffect {
                effect_registry_name: registry_name, duration_ticks, amplifier,
                on_successful_hit, direct_hit_only
            });
        }
    }
    effects
}

pub(crate) fn recover_boolean_mode_toggle(body: &str) -> (Option<String>, Option<bool>, bool) {
    let Ok(setter) = crate::parsing::regex_cache::cached_regex(r#"(?is)(?:func_74757_a|putBoolean|setBoolean)\s*\(\s*"([^"]+)"\s*,"#) else {
        return (None, None, false);
    };
    for capture in setter.captures_iter(body) {
        let Some(tag) = capture.get(1).map(|value| value.as_str().to_owned()) else { continue; };
        let escaped = regex::escape(&tag);
        let Ok(toggler) = crate::parsing::regex_cache::cached_regex(&format!(
            r#"(?is)(?:func_74757_a|putBoolean|setBoolean)\s*\(\s*"{escaped}"\s*,\s*!\s*[^;]*?(?:func_74767_n|getBoolean)\s*\(\s*"{escaped}"\s*\)"#
        )) else { continue; };
        if !toggler.is_match(body) { continue; }
        let default_true = crate::parsing::regex_cache::cached_regex(&format!(r#"(?is)(?:func_74757_a|putBoolean|setBoolean)\s*\(\s*"{escaped}"\s*,\s*true\s*\)"#))
            .ok().is_some_and(|pattern| pattern.is_match(body));
        let default_false = crate::parsing::regex_cache::cached_regex(&format!(r#"(?is)(?:func_74757_a|putBoolean|setBoolean)\s*\(\s*"{escaped}"\s*,\s*false\s*\)"#))
            .ok().is_some_and(|pattern| pattern.is_match(body));
        let requires_sneaking = crate::parsing::regex_cache::cached_regex(r"(?is)\b(?:isSneaking|isShiftKeyDown|func_70093_af)\s*\(\s*\)")
            .ok().is_some_and(|pattern| pattern.is_match(body));
        return (Some(tag), if default_true { Some(true) } else if default_false { Some(false) } else { None }, requires_sneaking);
    }
    (None, None, false)
}

pub(crate) fn recover_integer_mode_step(body: &str) -> (Option<String>, i32, Option<(i32, bool)>) {
    let Ok(setter) = crate::parsing::regex_cache::cached_regex(r#"(?is)(?:func_74768_a|putInt|setInteger)\s*\(\s*"([^"]+)"\s*,"#) else {
        return (None, 0, None);
    };
    for capture in setter.captures_iter(body) {
        let Some(tag) = capture.get(1).map(|value| value.as_str().to_owned()) else { continue; };
        let escaped = regex::escape(&tag);
        let Ok(increment) = crate::parsing::regex_cache::cached_regex(&format!(
            r#"(?is)(?:func_74768_a|putInt|setInteger)\s*\(\s*"{escaped}"\s*,\s*[^;]*?(?:func_74762_e|getInteger|getInt)\s*\(\s*"{escaped}"\s*\)\s*([+-])\s*(\d+)"#
        )) else { continue; };
        let Some(change) = increment.captures(body) else { continue; };
        let amount = change.get(2).and_then(|value| value.as_str().parse::<i32>().ok())
            .filter(|value| *value > 0 && *value <= 64).unwrap_or(0);
        if amount == 0 { continue; }
        let step = if change.get(1).is_some_and(|value| value.as_str() == "-") { -amount } else { amount };
        let wrap = crate::parsing::regex_cache::cached_regex(&format!(
            r#"(?is)(?:func_74762_e|getInteger|getInt)\s*\(\s*"{escaped}"\s*\)\s*(>=|>)\s*(\d+)"#
        )).ok().and_then(|pattern| pattern.captures(body))
            .and_then(|found| Some((found.get(2)?.as_str().parse::<i32>().ok()?, found.get(1)?.as_str() == ">=")))
            .filter(|(value, _)| *value > 0 && *value <= 256);
        return (Some(tag), step, wrap);
    }
    (None, 0, None)
}

fn recover_direct_projectile_hit_behavior(body: &str) -> (Option<f32>, bool) {
    let assignment = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(?:EntityLivingBase|LivingEntity|Entity)\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*(?:\(\s*(?:EntityLivingBase|LivingEntity|Entity)\s*\)\s*)?(?:result|rayTraceResult|movingObjectPosition|movingobjectposition)\s*\.\s*(?:entityHit|(?:getEntity)\s*\(\s*\))"
    ).expect("static projectile hit-target alias regex");
    let mut aliases = assignment.captures_iter(body)
        .filter_map(|capture| capture.get(1).map(|value| value.as_str().to_owned()))
        .collect::<BTreeSet<_>>();
    // Some decompilers keep the hit-result chain inline instead of assigning it.
    let direct_result = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(?:result|rayTraceResult|movingObjectPosition|movingobjectposition)\s*\.\s*(?:entityHit|(?:getEntity)\s*\(\s*\))"
    ).expect("static projectile hit-result regex");
    let mut damage = None;
    let mut kill = false;
    let mut targets = aliases.into_iter().collect::<Vec<_>>();
    if direct_result.is_match(body) {
        targets.extend(["result.entityHit".to_owned(), "rayTraceResult.entityHit".to_owned()]);
    }
    for target in targets {
        let escaped = regex::escape(&target);
        let kill_call = crate::parsing::regex_cache::cached_regex(&format!(
            r"(?is)\b{escaped}\s*\.\s*(?:setDead|kill)\s*\(\s*\)"
        )).expect("static projectile target kill regex");
        if kill_call.is_match(body) { kill = true; }
        let damage_call = crate::parsing::regex_cache::cached_regex(&format!(
            r"(?is)\b{escaped}\s*\.\s*(?:func_70097_a|attackEntityFrom|hurt)\s*\("
        )).expect("static projectile target damage regex");
        for matched in damage_call.find_iter(body) {
            let Some(open) = matched.end().checked_sub(1) else { continue; };
            let Ok((arguments, _)) = crate::source::java::extract_balanced(body, open, '(', ')') else { continue; };
            let arguments = crate::source::java::split_top_level(&arguments, ',');
            let Some(source) = arguments.first() else { continue; };
            let source_lower = source.to_ascii_lowercase();
            if !source_lower.contains("damagesource")
                && !source_lower.contains("causethrowndamage")
                && !source_lower.contains("damagesources")
                && !source_lower.contains("field_")
            {
                continue;
            }
            let Some(amount) = arguments.get(1) else { continue; };
            if amount.contains("Float.MAX_VALUE") || amount.contains("Double.MAX_VALUE") {
                kill = true;
                continue;
            }
            let numeric = crate::parsing::regex_cache::cached_regex(r"(?is)^\s*(?:\(float\)\s*)?(\d+(?:\.\d+)?)[fFdD]?\s*$")
                .expect("static direct projectile damage number regex");
            if let Some(value) = numeric.captures(amount).and_then(|capture| capture.get(1))
                .and_then(|value| value.as_str().parse::<f32>().ok())
                .filter(|value| value.is_finite() && *value > 0.0 && *value <= 1_000_000.0) {
                damage = Some(damage.map_or(value, |current: f32| current.max(value)));
            }
        }
    }
    (damage, kill)
}

fn source_projectile_child_spawns(
    source_text: &str,
    child_registry_names: &BTreeMap<String, (String, String)>,
) -> Vec<ProjectileChildSpawnProfile> {
    if source_text.trim().is_empty() || child_registry_names.is_empty() { return Vec::new(); }
    let source = crate::source::java::strip_java_comments(source_text);
    let tick_pattern = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(?:func_70071_h_|onUpdate|tick)\s*\([^)]*\)\s*\{"
    ).ok();
    let Some(tick) = tick_pattern.and_then(|pattern| pattern.find(&source)) else {
        return Vec::new();
    };
    let Some(open) = tick.end().checked_sub(1) else { return Vec::new(); };
    let Ok((raw_body, _)) = crate::source::java::extract_balanced(&source, open, '{', '}') else {
        return Vec::new();
    };
    let body = expand_projectile_impact_helpers(&source, &raw_body);
    let has_spawn = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(?:func_72838_d|spawnEntityInWorld|addFreshEntity|spawnEntity)\s*\("
    ).ok().is_some_and(|pattern| pattern.is_match(&body));
    if !has_spawn { return Vec::new(); }

    let tick_interval = crate::parsing::regex_cache::cached_regex(
        r"(?is)(?:field_70173_aa|ticksExisted|tickCount)\s*%\s*(\d+)"
    ).ok().and_then(|pattern| pattern.captures(&body))
        .and_then(|capture| capture.get(1))
        .and_then(|value| value.as_str().parse::<u32>().ok())
        .filter(|value| (1..=72_000).contains(value)).unwrap_or(1);
    let for_loop = crate::parsing::regex_cache::cached_regex(
        r"(?is)\bfor\s*\(\s*(?:int|var)\s+[A-Za-z_$][A-Za-z0-9_$]*\s*=\s*0\s*;\s*[A-Za-z_$][A-Za-z0-9_$]*\s*<\s*(\d+)\s*;\s*[^)]*\)"
    ).ok();
    let position_call = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(?:func_70107_b|setPosition|setPos|moveTo)\s*\("
    ).ok();
    let mut found = Vec::new();
    for (class_key, (child_class, registry_name)) in child_registry_names {
        let simple = child_class.rsplit(['/', '.']).next().unwrap_or(child_class);
        if compact_projectile_class(simple) != *class_key { continue; }
        let declaration = crate::parsing::regex_cache::cached_regex(&format!(
            r"(?is)\b[A-Za-z_$][A-Za-z0-9_$.<>?]*\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*new\s+{}\s*\(",
            regex::escape(simple)
        )).ok();
        let Some(declaration) = declaration else { continue; };
        let Some(variable) = declaration.captures(&body)
            .and_then(|capture| capture.get(1)).map(|value| value.as_str().to_owned()) else {
            continue;
        };
        let escaped = regex::escape(&variable);
        let has_world_spawn = crate::parsing::regex_cache::cached_regex(&format!(
            r"(?is)\b[A-Za-z_$][A-Za-z0-9_$.]*\s*\.\s*(?:func_72838_d|spawnEntityInWorld|addFreshEntity|spawnEntity)\s*\(\s*{escaped}\s*\)"
        )).ok().is_some_and(|pattern| pattern.is_match(&body));
        if !has_world_spawn { continue; }
        let owner_call = crate::parsing::regex_cache::cached_regex(&format!(
            r"(?is)\b{escaped}\s*\.\s*(?:setThrower|setOwner)\s*\("
        )).ok().is_some_and(|pattern| pattern.is_match(&body));
        if !owner_call { continue; }
        let heading_pattern = crate::parsing::regex_cache::cached_regex(&format!(
            r"(?is)\b{escaped}\s*\.\s*(?:func_70186_c|setThrowableHeading|shoot)\s*\("
        )).ok();
        let Some(heading) = heading_pattern.and_then(|pattern| pattern.find(&body)) else {
            continue;
        };
        let Some(heading_open) = heading.end().checked_sub(1) else { continue; };
        let Ok((arguments, _)) = crate::source::java::extract_balanced(
            &body, heading_open, '(', ')'
        ) else { continue; };
        let arguments = crate::source::java::split_top_level(&arguments, ',');
        let Some(child_velocity) = arguments.get(3).and_then(|value| parse_projectile_number(value))
            .filter(|value| (0.05..=16.0).contains(value)) else { continue; };
        let child_inaccuracy = arguments.get(4).and_then(|value| parse_projectile_number(value))
            .filter(|value| value.is_finite() && (0.0..=64.0).contains(value)).unwrap_or(0.0);
        let child_constructor = crate::parsing::regex_cache::cached_regex(&format!(
            r"(?is)\bnew\s+{}\s*\(", regex::escape(simple)
        )).ok();
        let child_count = for_loop.as_ref().and_then(|pattern| pattern.captures_iter(&body).find_map(|capture| {
            let matched = capture.get(0)?;
            let after_header = &body[matched.end()..];
            let whitespace = after_header.len() - after_header.trim_start().len();
            let open = matched.end() + whitespace;
            if !body[open..].starts_with('{') { return None; }
            let (loop_body, _) = crate::source::java::extract_balanced(&body, open, '{', '}').ok()?;
            child_constructor.as_ref()?.is_match(&loop_body).then(|| {
                capture.get(1)?.as_str().parse::<u32>().ok()
            })?
        })).filter(|count| (1..=256).contains(count)).unwrap_or(1);
        let spawn_height_offset = position_call.as_ref().and_then(|pattern| pattern.find_iter(&body).find_map(|matched| {
            let open = matched.end().checked_sub(1)?;
            let (args, _) = crate::source::java::extract_balanced(&body, open, '(', ')').ok()?;
            let args = crate::source::java::split_top_level(&args, ',');
            let y = args.get(1)?;
            let above = crate::parsing::regex_cache::cached_regex(
                r"(?is)(?:field_70163_u|posY|getY\s*\(\s*\))\s*\+\s*(\d+(?:\.\d+)?)[fFdD]?"
            ).ok()?;
            above.captures(y).and_then(|capture| capture.get(1))
                .and_then(|value| value.as_str().parse::<f32>().ok())
                .filter(|value| value.is_finite() && *value <= 256.0)
        })).unwrap_or(0.0);
        let randomized_spawn_offset_radius = if crate::parsing::regex_cache::cached_regex(
            r"(?is)nextDouble\s*\(\s*\)\s*\*\s*2(?:\.0)?\s*-\s*1(?:\.0)?"
        ).ok().is_some_and(|pattern| pattern.is_match(&body)) { 1.0 } else { 0.0 };
        let randomized_spawn_direction = [
            "rotatePitch", "rotateYaw", "xRot", "yRot"
        ].iter().any(|name| body.contains(name))
            && body.contains("nextDouble");
        let spawn_motion_offset_scale = crate::parsing::regex_cache::cached_regex(
            r"(?is)(?:motionX|motionZ|getDeltaMovement\s*\(\s*\)\s*\.\s*[xz])\s*\*\s*(\d+(?:\.\d+)?)"
        ).ok().and_then(|pattern| pattern.captures(&body))
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<f32>().ok())
            .filter(|value| value.is_finite() && *value >= 0.0 && *value <= 16.0)
            .unwrap_or(0.0);
        found.push(ProjectileChildSpawnProfile {
            child_class_name: simple.to_owned(),
            child_registry_name: registry_name.clone(),
            interval_ticks: tick_interval,
            child_count,
            child_velocity,
            child_inaccuracy,
            spawn_height_offset,
            randomized_spawn_offset_radius,
            spawn_motion_offset_scale,
            randomized_spawn_direction,
        });
    }
    found.sort_by(|left, right| left.child_registry_name.cmp(&right.child_registry_name));
    found.dedup_by(|left, right| left.child_registry_name == right.child_registry_name);
    found
}


/// Recognize a single-target nearest-living-entity homing projectile.
///
/// This is distinct from sequential collection/chain projectiles. It requires
/// an explicit target field, nearest-distance selection inside a bounded AABB,
/// owner exclusion, normalized direction correction, a literal steering speed,
/// and a bounded lifetime before producing a profile.
fn source_projectile_homing_behavior(source: &str) -> Option<ProjectileHomingProfile> {
    let target_field = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(?:EntityLivingBase|LivingEntity)\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*null"
    ).ok()?.captures(source)?.get(1)?.as_str().to_owned();
    let speed = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(?:double|float)\s+speed\s*=\s*(?:\(\s*double\s*\)\s*)?(\d+(?:\.\d+)?)\s*[fFdD]?"
    ).ok()?.captures(source)?.get(1)?.as_str().parse::<f32>().ok()
        .filter(|value| value.is_finite() && *value > 0.0 && *value <= 4.0)?;

    let tick_method = crate::parsing::regex_cache::cached_regex(r"(?is)\b(?:func_70071_h_|onUpdate|tick)\s*\(")
        .ok()?.find(source)?;
    let signature_open = tick_method.end().checked_sub(1)?;
    let (_, signature_end) =
        crate::source::java::extract_balanced(source, signature_open, '(', ')').ok()?;
    let body_open = source[signature_end..].find('{')
        .map(|offset| signature_end + offset)?;
    let (tick_body, _) =
        crate::source::java::extract_balanced(source, body_open, '{', '}').ok()?;

    let target_reacquire = crate::parsing::regex_cache::cached_regex(&format!(
        r"(?is)(?:this\s*\.\s*)?{}\s*==\s*null\s*\|\|\s*(?:(?:this\s*\.\s*)?{}\s*\.\s*(?:field_70128_L|isDead)\b|!\s*(?:this\s*\.\s*)?{}\s*\.\s*(?:isAlive|isAdded)\s*\()",
        regex::escape(&target_field),
        regex::escape(&target_field),
        regex::escape(&target_field),
    )).ok()?.is_match(&tick_body);
    let assigns_target = crate::parsing::regex_cache::cached_regex(&format!(
        r"(?is)\b{}\s*=\s*[A-Za-z_$][A-Za-z0-9_$]*\s*;",
        regex::escape(&target_field)
    )).ok()?.is_match(&tick_body);
    let nearest_selection = tick_body.contains("minDist")
        && crate::parsing::regex_cache::cached_regex(r"(?is)\b(?:dist|distance)\s*<\s*minDist")
            .ok()?.is_match(&tick_body);
    let target_query = tick_body.contains("func_72872_a")
        || tick_body.contains("getEntitiesOfClass")
        || tick_body.contains("getEntitiesWithinAABB");
    let owner_exclusion = (tick_body.contains("func_85052_h")
        || tick_body.contains("getOwner")
        || tick_body.contains("getThrower"))
        && (tick_body.contains("getUniqueID")
            || tick_body.contains("getUUID")
            || tick_body.contains("func_110124_au")
            || tick_body.contains("== this.getOwner()")
            || tick_body.contains("!= this.getOwner()"));
    let normalized_steering = tick_body.contains("func_72432_b")
        || tick_body.contains(".normalize()");
    let current_motion_normalized = tick_body.contains("field_70159_w")
        && tick_body.contains("field_70181_x")
        && tick_body.contains("field_70179_y")
        && (tick_body.contains("motionVec") || tick_body.contains("getDeltaMovement"));
    let velocity_correction = tick_body.contains("diff.")
        && (tick_body.contains("field_70159_w +=")
            || tick_body.contains("setDeltaMovement")
            || tick_body.contains("field_70181_x +="));
    let target_height_offset = tick_body.contains("field_70131_O")
        || tick_body.contains("getBbHeight")
        || tick_body.contains("height");
    if !target_reacquire || !assigns_target || !nearest_selection || !target_query
        || !owner_exclusion || !normalized_steering || !current_motion_normalized
        || !velocity_correction || !target_height_offset
    {
        return None;
    }

    let radius = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(?:homingRadius|searchRadius|targetRadius)\s*=\s*(?:\(\s*double\s*\)\s*)?(\d+(?:\.\d+)?)\s*[fFdD]?"
    ).ok()?.captures(source).and_then(|capture| capture.get(1))
        .and_then(|value| value.as_str().parse::<f32>().ok())
        .or_else(|| {
            crate::parsing::regex_cache::cached_regex(
                r"(?is)func_177982_a\s*\(\s*-(\d+)\s*,\s*-(\d+)\s*,\s*-(\d+)\s*\).*?func_177982_a\s*\(\s*(\d+)\s*,\s*(\d+)\s*,\s*(\d+)\s*\)"
            ).ok()?.captures(&tick_body).and_then(|capture| {
                let negative = [1, 2, 3].map(|index| capture.get(index)
                    .and_then(|value| value.as_str().parse::<f32>().ok()));
                let positive = [4, 5, 6].map(|index| capture.get(index)
                    .and_then(|value| value.as_str().parse::<f32>().ok()));
                if negative.iter().flatten().all(|value| *value > 0.0)
                    && negative == positive
                {
                    negative[0]
                } else {
                    None
                }
            })
        })
        .filter(|value| value.is_finite() && *value > 0.0 && *value <= 128.0)?;

    let start_delay_ticks = crate::parsing::regex_cache::cached_regex(
        r"(?is)(?:ticksExisted|field_70173_aa|tickCount)\s*>\s*(\d+)"
    ).ok()?.captures(&tick_body).and_then(|capture| capture.get(1))
        .and_then(|value| value.as_str().parse::<u32>().ok())
        .filter(|value| *value <= 1200)?;
    let flight_timeout_ticks = crate::parsing::regex_cache::cached_regex(
        r"(?is)(?:ticksExisted|field_70173_aa|tickCount)\s*>\s*(\d+)"
    ).ok()?.captures_iter(&tick_body).filter_map(|capture| {
        capture.get(1)?.as_str().parse::<u32>().ok()
    }).filter(|value| *value > start_delay_ticks && *value <= 72_000)
        .filter(|_| tick_body.contains("setDead") || tick_body.contains("discard") || tick_body.contains("func_70106_y"))
        .max()?;
    let target_height_divisor = crate::parsing::regex_cache::cached_regex(
        r"(?is)(?:field_70131_O|getBbHeight|height)\s*/\s*(?:\(\s*double\s*\)\s*)?(\d+(?:\.\d+)?)\s*[fFdD]?"
    ).ok()?.captures(&tick_body).and_then(|capture| capture.get(1))
        .and_then(|value| value.as_str().parse::<f32>().ok())
        .filter(|value| value.is_finite() && *value > 0.0 && *value <= 16.0)?;

    Some(ProjectileHomingProfile {
        search_radius: radius,
        steering_speed: speed,
        start_delay_ticks,
        flight_timeout_ticks,
        target_height_divisor,
    })
}

/// Recognize a projectile that collects nearby living targets and homes them
/// one at a time. This is intentionally stricter than ordinary area damage:
/// the impact hook must populate a collection, while the tick hook indexes it,
/// skips targets at close range, and steers the projectile toward each target.
fn source_projectile_chain_behavior(
    source: &str,
    impact_body: &str,
    has_area_radius: bool,
) -> (bool, Option<String>) {
    if !has_area_radius {
        return (false, None);
    }
    let Some(collection_field) = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(?:java\.util\.)?(?:ArrayList|List|Collection)\s*<[^<>]+>\s*([A-Za-z_$][A-Za-z0-9_$]*)"
    ).ok().and_then(|pattern| pattern.captures(source))
        .and_then(|capture| capture.get(1)).map(|value| value.as_str().to_owned()) else {
        return (false, None);
    };
    let Some(index_field) = crate::parsing::regex_cache::cached_regex(
        r"(?is)\bint\s+([A-Za-z_$][A-Za-z0-9_$]*(?:index|Index))\s*=\s*0\b"
    ).ok().and_then(|pattern| pattern.captures(source))
        .and_then(|capture| capture.get(1)).map(|value| value.as_str().to_owned()) else {
        return (false, None);
    };
    let collection_add = crate::parsing::regex_cache::cached_regex(&format!(
        r"(?is)\b{}\s*\.\s*add\s*\(",
        regex::escape(&collection_field)
    )).ok();
    if !collection_add.as_ref().is_some_and(|pattern| pattern.is_match(impact_body))
        || !impact_body.contains(&collection_field)
    {
        return (false, None);
    }

    let Some(tick_method) = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(?:func_70071_h_|onUpdate|tick)\s*\("
    ).ok().and_then(|pattern| pattern.find(source)) else {
        return (false, None);
    };
    let Some(signature_open) = tick_method.end().checked_sub(1) else {
        return (false, None);
    };
    let Ok((_, signature_end)) =
        crate::source::java::extract_balanced(source, signature_open, '(', ')') else {
            return (false, None);
        };
    let Some(body_open) = source[signature_end..].find('{')
        .map(|offset| signature_end + offset) else {
            return (false, None);
        };
    let Ok((tick_body, _)) =
        crate::source::java::extract_balanced(source, body_open, '{', '}') else {
            return (false, None);
        };

    let indexed_lookup = crate::parsing::regex_cache::cached_regex(&format!(
        r"(?is)\b{}\s*\.\s*get\s*\(\s*(?:this\s*\.\s*)?{}\s*\)",
        regex::escape(&collection_field),
        regex::escape(&index_field),
    )).ok().is_some_and(|pattern| pattern.is_match(&tick_body));
    let close_range = crate::parsing::regex_cache::cached_regex(
        r"(?is)(?:func_70032_d|distanceTo)\s*\([^)]*\)\s*<\s*(?:\(\s*double\s*\)\s*)?0\.5(?:[fFdD])?"
    ).ok().is_some_and(|pattern| pattern.is_match(&tick_body));
    let normalized_direction = tick_body.contains("func_72432_b")
        || tick_body.contains(".normalize(");
    let velocity_updates = tick_body.contains("setDeltaMovement")
        || ["field_70159_w", "field_70181_x", "field_70179_y"]
            .iter().all(|field| tick_body.contains(field));
    let chain_speed = crate::parsing::regex_cache::cached_regex(
        r"(?is)\bspeed\s*=\s*(?:\(\s*double\s*\)\s*)?1(?:\.0+)?[fFdD]?"
    ).ok().is_some_and(|pattern| pattern.is_match(&tick_body));
    if !indexed_lookup || !close_range || !normalized_direction
        || !velocity_updates || !chain_speed
    {
        return (false, None);
    }

    let exclusion_pattern = crate::parsing::regex_cache::cached_regex(r"(?is)\binstanceof\s+([A-Za-z_$][A-Za-z0-9_$.]*)").ok();
    let exclusion = collection_add.and_then(|pattern| {
        let add_start = pattern.find(impact_body)?.start();
        let loop_start = impact_body[..add_start].rfind("for").unwrap_or(0);
        exclusion_pattern.as_ref()?.captures_iter(&impact_body[loop_start..add_start])
            .filter_map(|capture| capture.get(1))
            .last()
            .map(|value| value.as_str().rsplit('.').next().unwrap_or(value.as_str()).to_owned())
    });
    (true, exclusion)
}


/// Recover a repeating projectile field only when source explicitly couples
/// owner-excluded living-entity queries, signed axis impulses, a tick cadence,
/// and a max-health damage call to the same entity variable.
pub(crate) fn source_projectile_tick_field_profile(
    source_text: &str,
) -> Option<ProjectileTickFieldProfile> {
    let source = crate::source::java::strip_java_comments(source_text);
    let tick_pattern = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(?:func_70071_h_|onUpdate|tick)\s*\([^)]*\)\s*\{"
    ).ok()?;
    let tick = tick_pattern.find(&source)?;
    let open = tick.end().checked_sub(1)?;
    let (body, _) = crate::source::java::extract_balanced(&source, open, '{', '}').ok()?;
    if !(body.contains("func_72872_a") || body.contains("getEntitiesOfClass"))
        || !body.contains("EntityLivingBase.class")
        || !(body.contains("func_85052_h") || body.contains("getThrower"))
        || !(body.contains("func_110124_au") || body.contains("getUUID"))
        || !body.contains("Math.signum")
    {
        return None;
    }

    let radius_pattern = crate::parsing::regex_cache::cached_regex(
        r"(?is)(?:func_72314_b|inflate|grow)\s*\(\s*(?:\(double\)\s*)?([0-9]+(?:\.[0-9]+)?)[fFdD]?\s*,\s*(?:\(double\)\s*)?([0-9]+(?:\.[0-9]+)?)[fFdD]?\s*,\s*(?:\(double\)\s*)?([0-9]+(?:\.[0-9]+)?)[fFdD]?\s*\)"
    ).ok()?;
    let radius = radius_pattern.captures(&body)?;
    let radius_x = radius.get(1)?.as_str().parse::<f32>().ok()?;
    let radius_y = radius.get(2)?.as_str().parse::<f32>().ok()?;
    let radius_z = radius.get(3)?.as_str().parse::<f32>().ok()?;
    if ![radius_x, radius_y, radius_z].iter()
        .all(|value| value.is_finite() && *value > 0.0 && *value <= 128.0)
    {
        return None;
    }

    let axis_impulse = |axis: &str| -> Option<(String, f32)> {
        let pattern = crate::parsing::regex_cache::cached_regex(&format!(
            r"(?is)Math\s*\.\s*signum\s*\(\s*this\s*\.\s*{axis}\s*-\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*\.\s*{axis}\s*\)\s*\*\s*(?:\(double\)\s*)?([0-9]+(?:\.[0-9]+)?)[fFdD]?"
        )).ok()?;
        let capture = pattern.captures(&body)?;
        let entity = capture.get(1)?.as_str().to_owned();
        let impulse = capture.get(2)?.as_str().parse::<f32>().ok()?;
        (impulse.is_finite() && impulse > 0.0 && impulse <= 4.0)
            .then_some((entity, impulse))
    };
    let (entity_x, pull_x) = axis_impulse("field_70165_t")?;
    let (entity_y, pull_y) = axis_impulse("field_70163_u")?;
    let (entity_z, pull_z) = axis_impulse("field_70161_v")?;
    if entity_x != entity_y || entity_x != entity_z {
        return None;
    }

    // Owner filtering must compare the iterated entity's UUID with the thrower's.
    let owner_filter = crate::parsing::regex_cache::cached_regex(&format!(
        r"(?is)!\s*{}\s*\.\s*(?:func_110124_au|getUUID)\s*\(\s*\)\s*\.equals\s*\(\s*this\s*\.\s*(?:func_85052_h|getThrower)\s*\(\s*\)\s*\.\s*(?:func_110124_au|getUUID)\s*\(\s*\)\s*\)",
        regex::escape(&entity_x)
    )).ok()?;
    if !owner_filter.is_match(&body) {
        return None;
    }

    let interval_pattern = crate::parsing::regex_cache::cached_regex(
        r"(?is)(?:field_70173_aa|ticksExisted|tickCount)\s*%\s*(\d+)\s*==\s*0"
    ).ok()?;
    let distance_pattern = crate::parsing::regex_cache::cached_regex(&format!(
        r"(?is)(?:func_70032_d|distanceTo)\s*\(\s*{}\s*\)\s*<\s*(?:\(double\)\s*)?([0-9]+(?:\.[0-9]+)?)[fFdD]?",
        regex::escape(&entity_x)
    )).ok()?;
    let if_pattern = crate::parsing::regex_cache::cached_regex(r"(?is)\bif\s*\(").ok()?;
    let (damage_interval_ticks, damage_distance) = if_pattern.find_iter(&body).find_map(|found| {
        let open = found.end().checked_sub(1)?;
        let (condition, _) =
            crate::source::java::extract_balanced(&body, open, '(', ')').ok()?;
        let interval = interval_pattern.captures(&condition)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<u32>().ok())
            .filter(|value| (1..=1200).contains(value))?;
        let distance = distance_pattern.captures(&condition)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<f32>().ok())
            .filter(|value| value.is_finite() && *value > 0.0 && *value <= 32.0)?;
        Some((interval, distance))
    })?;

    let damage_call = crate::parsing::regex_cache::cached_regex(r"(?is)\bIMaxAttack\s*\.\s*dealMaxHealth\s*\(").ok()?;
    let call = damage_call.find(&body)?;
    let call_open = call.end().checked_sub(1)?;
    let (arguments, _) =
        crate::source::java::extract_balanced(&body, call_open, '(', ')').ok()?;
    let arguments = crate::source::java::split_top_level(&arguments, ',');
    if arguments.len() < 3
        || !arguments[0].contains("func_85052_h") && !arguments[0].contains("getThrower")
        || arguments[1].trim() != entity_x
    {
        return None;
    }
    let damage_divisor = arguments[2].trim().parse::<u32>().ok()
        .filter(|value| (1..=1000).contains(value))?;

    let particle_registry_name = crate::parsing::regex_cache::cached_regex(
        r"(?is)ParticleInit\s*\.\s*([A-Za-z_$][A-Za-z0-9_$]*)"
    ).ok()?.captures(&body).and_then(|capture| capture.get(1))
        .map(|value| value.as_str().to_ascii_lowercase());
    let mut particle_count_per_tick = 0u32;
    let mut particle_offset_scale = 0.0f32;
    if let Some(particle_name) = particle_registry_name.as_deref() {
        let for_pattern = crate::parsing::regex_cache::cached_regex(r"(?is)\bfor\s*\(").ok()?;
        let count_pattern = crate::parsing::regex_cache::cached_regex(
            r"(?is)\b[A-Za-z_$][A-Za-z0-9_$]*\s*=\s*0\s*;\s*[A-Za-z_$][A-Za-z0-9_$]*\s*<\s*(\d+)"
        ).ok()?;
        let offset_pattern = crate::parsing::regex_cache::cached_regex(r"(?is)\bgetROD\s*\(\s*(\d+)\s*\)").ok()?;
        for found in for_pattern.find_iter(&body) {
            let open = found.end().checked_sub(1)?;
            let (condition, condition_end) =
                crate::source::java::extract_balanced(&body, open, '(', ')').ok()?;
            let start = condition_end + body[condition_end..].len()
                - body[condition_end..].trim_start().len();
            if !body.get(start..)?.starts_with('{') { continue; }
            let (loop_body, _) =
                crate::source::java::extract_balanced(&body, start, '{', '}').ok()?;
            if !loop_body.contains(&format!("ParticleInit.{particle_name}"))
                && !loop_body.to_ascii_lowercase().contains(&format!("particleinit.{particle_name}")) {
                continue;
            }
            let Some(count) = count_pattern.captures(&condition)
                .and_then(|capture| capture.get(1))
                .and_then(|value| value.as_str().parse::<u32>().ok())
                .filter(|value| (1..=64).contains(value)) else { continue; };
            let Some(offset) = offset_pattern.captures(&loop_body)
                .and_then(|capture| capture.get(1))
                .and_then(|value| value.as_str().parse::<f32>().ok())
                .filter(|value| value.is_finite() && *value > 0.0 && *value <= 16.0) else { continue; };
            particle_count_per_tick = count;
            particle_offset_scale = offset;
            break;
        }
    }

    Some(ProjectileTickFieldProfile {
        radius_x, radius_y, radius_z,
        pull_x, pull_y, pull_z,
        damage_interval_ticks, damage_distance, damage_divisor,
        particle_registry_name,
        particle_count_per_tick,
        particle_offset_scale,
    })
}

pub(crate) fn projectile_impact_profile(source_text: &str) -> Option<ProjectileImpactProfile> {
    projectile_impact_profile_with_effects(source_text, &BTreeMap::new())
}

pub(crate) fn projectile_impact_profile_with_effects(
    source_text: &str,
    effect_registry_names: &BTreeMap<String, String>,
) -> Option<ProjectileImpactProfile> {
    let source = crate::source::java::strip_java_comments(source_text);
    let return_behavior = projectile_return_profile(&source);
    let split_behavior = source_projectile_split_profile(&source);
    let tick_field_behavior = source_projectile_tick_field_profile(&source);
    let hook = crate::parsing::regex_cache::cached_regex(
        r"(?is)\bfunc_70184_a\s*\("
    ).ok()?.find(&source)?;
    let open = hook.end().checked_sub(1)?;
    let (_, signature_end) = crate::source::java::extract_balanced(
        &source, open, '(', ')'
    ).ok()?;
    let body_open = source[signature_end..].find('{')
        .map(|offset| signature_end + offset)?;
    let (raw_body, _) = crate::source::java::extract_balanced(
        &source, body_open, '{', '}'
    ).ok()?;
    // Many projectile classes delegate their impact logic to private helpers.
    // Follow those calls before recovering area checks and effects.
    let body = expand_projectile_impact_helpers(&source, &raw_body);

    let has_any = |needles: &[&str]| needles.iter().any(|needle| body.contains(*needle));
    let boost_negative_effects_on_hit = has_any(&["getActiveEffects", "func_70651_bq"])
        && has_any(&["negativeLostEffect", "isBadEffect", "func_76398_f"])
        && has_any(&["getAmplifier", "func_76458_c"])
        && has_any(&["getDuration", "func_76459_b"])
        && has_any(&["addEffect", "addPotionEffect", "func_70690_d"]);
    let area_radius = if body.contains("func_72872_a") || body.contains("getEntitiesOfClass") {
        crate::parsing::regex_cache::cached_regex(
            r"(?is)(?:func_72314_b|func_186662_g|inflate|grow)\s*\(\s*(?:\(double\)\s*)?(\d+(?:\.\d+)?)[fFdD]?"
        ).ok().and_then(|regex| regex.captures(&body))
            .and_then(|capture| capture.get(1))
            .and_then(|capture| capture.as_str().parse::<f32>().ok())
            .filter(|radius| radius.is_finite() && *radius > 0.0 && *radius <= 128.0)
    } else { None };
    let area_effects = recover_projectile_area_effects(&body, effect_registry_names);
    let thrower_heal_max_health_fraction =
        recover_projectile_thrower_heal_max_health_fraction(&body);
    let (direct_hit_damage, kill_target_on_direct_hit) =
        recover_direct_projectile_hit_behavior(&body);

    let parse_damage_classes = |arguments: &[String], preferred: usize| -> Vec<String> {
        let candidate = arguments.get(preferred).or_else(|| arguments.get(preferred.saturating_sub(1)));
        candidate.and_then(|value| {
            crate::parsing::regex_cache::cached_regex(r#"(?is)"([^"]+)""#).ok()
                .map(|regex| regex.captures_iter(value)
                    .filter_map(|capture| capture.get(1).map(|part| part.as_str().to_owned()))
                    .collect::<Vec<_>>())
        }).unwrap_or_default()
    };
    let parse_multiplier = |arguments: &[String]| -> f32 {
        arguments.get(3)
            .and_then(|argument| crate::parsing::regex_cache::cached_regex(
                r"(?is)(\d+(?:\.\d+)?)\s*[fFdD]?"
            ).ok().and_then(|regex| regex.captures(argument)))
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<f32>().ok())
            .filter(|value| value.is_finite() && *value >= 0.0 && *value <= 1000.0)
            .unwrap_or(1.0)
    };
    let parse_additional_target_multiplier = |arguments: &[String]| -> f32 {
        arguments.get(3)
            .and_then(|argument| crate::parsing::regex_cache::cached_regex(
                r"(?is)\+\s*(\d+(?:\.\d+)?)\s*\*\s*\([^)]*(?:\.size|size)\s*\(\s*\)\s*-\s*1\s*\)"
            ).ok().and_then(|regex| regex.captures(argument)))
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<f32>().ok())
            .filter(|value| value.is_finite() && *value >= 0.0 && *value <= 1000.0)
            .unwrap_or(0.0)
    };
    // Health ratios in the generated Java runtime are f32. Model strict
    // comparisons with the adjacent representable value rather than an arbitrary
    // decimal epsilon that can leave a gap between complementary damage branches.
    let next_up = |fraction: f32| {
        if fraction == 0.0 { f32::from_bits(1) }
        else { f32::from_bits(fraction.to_bits() + 1) }
    };
    let next_down = |fraction: f32| {
        if fraction == 0.0 { 0.0 }
        else { f32::from_bits(fraction.to_bits() - 1) }
    };
    let parse_health_conditions = |fragment: &str| -> ProjectileHealthConditions {
        let mut conditions = ProjectileHealthConditions::default();
        let Ok(pattern) = crate::parsing::regex_cache::cached_regex(
            r"(?is)\b([A-Za-z_$][A-Za-z0-9_$]*)\s*\.\s*(?:func_110143_aJ|getHealth)\s*\(\s*\)\s*(>=|>|<=|<)\s*(?:(\d+(?:\.\d+)?)\s*[fFdD]?\s*\*\s*\(?\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*(?:func_110138_aP|getMaxHealth)\s*\(\s*\)\s*/\s*(\d+(?:\.\d+)?)\s*[fFdD]?\s*\)?|[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*(?:func_110138_aP|getMaxHealth)\s*\(\s*\)\s*/\s*(\d+(?:\.\d+)?)\s*[fFdD]?|[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*(?:func_110138_aP|getMaxHealth)\s*\(\s*\)\s*\*\s*(\d+(?:\.\d+)?)\s*[fFdD]?)"
        ) else { return conditions; };
        for capture in pattern.captures_iter(fragment) {
            let (Some(subject), Some(operator), Some(max_subject)) =
                (capture.get(1), capture.get(2), capture.get(1)) else { continue; };
            let _ = max_subject;
            let coefficient = capture.get(3)
                .and_then(|value| value.as_str().parse::<f32>().ok())
                .unwrap_or(1.0);
            let fraction = if let Some(denominator) = capture.get(4).or_else(|| capture.get(5)) {
                denominator.as_str().parse::<f32>().ok()
                    .filter(|value| value.is_finite() && *value > 0.0)
                    .map(|value| coefficient / value)
            } else {
                capture.get(6).and_then(|value| value.as_str().parse::<f32>().ok())
                    .map(|value| coefficient * value)
            };
            let Some(fraction) = fraction.filter(|value| value.is_finite() && (0.0..=2.0).contains(value)) else {
                continue;
            };
            let minimum = matches!(operator.as_str(), ">=" | ">");
            let threshold = match operator.as_str() {
                ">" => next_up(fraction),
                "<" => next_down(fraction),
                _ => fraction,
            };
            match (subject.as_str(), minimum) {
                ("attacker", true) => conditions.attacker_health_min_fraction = Some(
                    conditions.attacker_health_min_fraction.unwrap_or(0.0).max(threshold)
                ),
                ("attacker", false) => conditions.attacker_health_max_fraction = Some(
                    conditions.attacker_health_max_fraction.unwrap_or(2.0).min(threshold)
                ),
                (_, true) => conditions.target_health_min_fraction = Some(
                    conditions.target_health_min_fraction.unwrap_or(0.0).max(threshold)
                ),
                (_, false) => conditions.target_health_max_fraction = Some(
                    conditions.target_health_max_fraction.unwrap_or(2.0).min(threshold)
                ),
            }
        }
        conditions
    };
    let invert_conditions = |mut value: ProjectileHealthConditions| {
        let attacker_min = value.attacker_health_min_fraction;
        let attacker_max = value.attacker_health_max_fraction;
        let target_min = value.target_health_min_fraction;
        let target_max = value.target_health_max_fraction;
        value.attacker_health_min_fraction = attacker_max
            .map(|fraction| next_up(fraction).min(2.0));
        value.attacker_health_max_fraction = attacker_min
            .map(|fraction| next_down(fraction).max(0.0));
        value.target_health_min_fraction = target_max
            .map(|fraction| next_up(fraction).min(2.0));
        value.target_health_max_fraction = target_min
            .map(|fraction| next_down(fraction).max(0.0));
        value
    };

    // Preserve paired damage branches driven by a target potion/effect check.
    // Effect names are resolved through the source mod's registries.
    let mut effect_conditional_rules = Vec::<ProjectileImpactRule>::new();
    let effect_condition = crate::parsing::regex_cache::cached_regex(
        r"(?is)\bif\s*\(\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*(?:func_70644_a|isPotionActive|hasEffect)\s*\(\s*(?:[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*)?([A-Za-z_$][A-Za-z0-9_$]*)\s*\)\s*\)\s*\{"
    ).ok()?;
    let remove_effect_call = |effect_field: &str| {
        crate::parsing::regex_cache::cached_regex(&format!(
            r"(?is)\b(?:func_184589_d|removePotionEffect|removeEffect)\s*\(\s*(?:[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*)?{}\s*\)",
            regex::escape(effect_field)
        )).ok()
    };
    let add_effect_call = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(?:func_70690_d|addPotionEffect|addEffect)\s*\("
    ).ok()?;
    for condition in effect_condition.captures_iter(&body) {
        let Some(effect_field) = condition.get(1).map(|value| value.as_str()) else { continue; };
        let Some(effect_id) = effect_registry_names.get(effect_field).cloned() else { continue; };
        let Some(condition_end) = condition.get(0).map(|value| value.end()) else { continue; };
        let Some(open) = condition_end.checked_sub(1) else { continue; };
        let Ok((if_body, if_end)) =
            crate::source::java::extract_balanced(&body, open, '{', '}') else { continue; };
        let has_removal = remove_effect_call(effect_field)
            .is_some_and(|pattern| pattern.is_match(&if_body));
        let mut branches = vec![(if_body, true, has_removal, None::<u32>)];

        // The opposite path may be an else-if containing the damage call.
        let after_if = body[if_end..].trim_start();
        if let Some(after_else) = after_if.strip_prefix("else") {
            let else_branch = after_else.trim_start();
            if else_branch.starts_with("if") {
                if let Some(condition_open) = else_branch.find('(') {
                    if let Ok((else_condition, condition_end)) =
                        crate::source::java::extract_balanced(else_branch, condition_open, '(', ')') {
                        let after_condition = else_branch[condition_end..].trim_start();
                        if after_condition.starts_with('{') {
                            if let Ok((else_body, _)) =
                                crate::source::java::extract_balanced(after_condition, 0, '{', '}') {
                                let fragment = format!("{else_condition}\n{else_body}");
                                let effect_constructor = crate::parsing::regex_cache::cached_regex(&format!(
                                    r"(?is)new\s+(?:PotionEffect|MobEffectInstance)\s*\(\s*(?:[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*)?{}\s*,\s*(\d+)",
                                    regex::escape(effect_field)
                                )).ok();
                                let duration = if add_effect_call.is_match(&else_body) {
                                    effect_constructor.and_then(|pattern| pattern.captures(&else_body))
                                        .and_then(|capture| capture.get(1))
                                        .and_then(|value| value.as_str().parse::<u32>().ok())
                                        .filter(|ticks| (1..=72_000).contains(ticks))
                                } else { None };
                                branches.push((fragment, false, false, duration));
                            }
                        }
                    }
                }
            } else if else_branch.starts_with('{') {
                if let Ok((else_body, _)) =
                    crate::source::java::extract_balanced(else_branch, 0, '{', '}') {
                    let effect_constructor = crate::parsing::regex_cache::cached_regex(&format!(
                        r"(?is)new\s+(?:PotionEffect|MobEffectInstance)\s*\(\s*(?:[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*)?{}\s*,\s*(\d+)",
                        regex::escape(effect_field)
                    )).ok();
                    let duration = if add_effect_call.is_match(&else_body) {
                        effect_constructor.and_then(|pattern| pattern.captures(&else_body))
                            .and_then(|capture| capture.get(1))
                            .and_then(|value| value.as_str().parse::<u32>().ok())
                            .filter(|ticks| (1..=72_000).contains(ticks))
                    } else { None };
                    branches.push((else_body, false, false, duration));
                }
            }
        }

        for (fragment, required_present, consume, apply_duration) in branches {
            let Some(call) = crate::parsing::regex_cache::cached_regex(r"(?is)\bdealMaxHealth\s*\(")
                .ok().and_then(|pattern| pattern.find(&fragment)) else { continue; };
            let Some(call_open) = call.end().checked_sub(1) else { continue; };
            let Ok((arguments, _)) =
                crate::source::java::extract_balanced(&fragment, call_open, '(', ')') else { continue; };
            let arguments = crate::source::java::split_top_level(&arguments, ',');
            let Some(divisor) = arguments.get(2)
                .and_then(|value| value.trim().parse::<u32>().ok())
                .filter(|value| *value > 0) else { continue; };
            let multiplier = parse_multiplier(&arguments);
            effect_conditional_rules.push(ProjectileImpactRule {
                form: 0, divisor, multiplier,
                true_damage_multiplier: None, upgraded_true_damage_multiplier: None,
                damage_classes: parse_damage_classes(&arguments, if multiplier != 1.0 { 4 } else { 3 }),
                attacker_min_fraction: None, attacker_max_fraction: None,
                target_min_fraction: None, target_max_fraction: None,
                target_effect: Some(effect_id.clone()),
                target_effect_required: Some(required_present),
                consume_target_effect: consume,
                apply_target_effect_duration: apply_duration,
                    additional_target_multiplier: 0.0,
                });
        }
    }

    let mut rules = Vec::new();
    if body.contains("getForm") {
        // Shared color projectiles keep one impact rule per form. The item-use
        // adapter selects the form from the registering item's own registry ID.
        let switch_pattern = crate::parsing::regex_cache::cached_regex(
            r"(?is)\bswitch\s*\(\s*(?:(?:[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*)?getForm\s*\(\s*\))\s*\)\s*\{"
        ).ok()?;
        let switch_match = switch_pattern.find(&body)?;
        let switch_open = switch_match.end().checked_sub(1)?;
        let (switch_body, _) = crate::source::java::extract_balanced(
            &body, switch_open, '{', '}'
        ).ok()?;
        let cases = crate::parsing::regex_cache::cached_regex(r"(?is)\bcase\s+(\d+)\s*:").ok()?;
        let default_case = crate::parsing::regex_cache::cached_regex(r"(?is)\bdefault\s*:").ok()?;
        let case_labels = cases.find_iter(&switch_body).collect::<Vec<_>>();
        let damage_call = crate::parsing::regex_cache::cached_regex(r"(?is)\bdealMaxHealth\s*\(").ok()?;
        for (index, label) in case_labels.iter().enumerate() {
            let form = cases.captures(label.as_str())?.get(1)?.as_str().parse::<u8>().ok()?;
            let case_end = case_labels.get(index + 1).map(|next| next.start())
                .or_else(|| default_case.find(&switch_body)
                    .filter(|default| default.start() > label.end())
                    .map(|default| default.start()))
                .unwrap_or(switch_body.len());
            let case_body = switch_body.get(label.end()..case_end)?;
            let Some(call) = damage_call.find(case_body) else { continue; };
            let call_open = call.end().checked_sub(1)?;
            let (arguments, _) = crate::source::java::extract_balanced(
                case_body, call_open, '(', ')'
            ).ok()?;
            let arguments = crate::source::java::split_top_level(&arguments, ',');
            let divisor = arguments.get(2)?.trim().parse::<u32>().ok()
                .filter(|value| *value > 0)?;
            let multiplier = parse_multiplier(&arguments);
            let mut rule = ProjectileImpactRule {
                form, divisor, multiplier,
                true_damage_multiplier: None,
                upgraded_true_damage_multiplier: None,
                damage_classes: parse_damage_classes(&arguments, if multiplier != 1.0 { 4 } else { 3 }),
                attacker_min_fraction: None, attacker_max_fraction: None,
                target_min_fraction: None, target_max_fraction: None,
                target_effect: None, target_effect_required: None,
                consume_target_effect: false, apply_target_effect_duration: None,
                    additional_target_multiplier: 0.0,
                };
            let condition = parse_health_conditions(case_body);
            rule.attacker_min_fraction = condition.attacker_health_min_fraction;
            rule.attacker_max_fraction = condition.attacker_health_max_fraction;
            rule.target_min_fraction = condition.target_health_min_fraction;
            rule.target_max_fraction = condition.target_health_max_fraction;
            rules.push(rule);
        }
    } else {
        if !effect_conditional_rules.is_empty() {
            rules.extend(effect_conditional_rules);
        } else {
        // Single-form projectiles use the same source-backed damage rules. This
        // covers ordinary thrown weapons as well as conditional true-damage shots.
        let true_call = crate::parsing::regex_cache::cached_regex(r"(?is)\bdealTrueDamage\s*\(").ok()?;
        let max_call = crate::parsing::regex_cache::cached_regex(r"(?is)\bdealMaxHealth\s*\(").ok()?;
        let first_true = true_call.find(&body);
        let first_max = max_call.find(&body);
        let shared_conditions = parse_health_conditions(&body);

        if let Some(call) = first_true {
            let call_open = call.end().checked_sub(1)?;
            let (arguments, _) = crate::source::java::extract_balanced(&body, call_open, '(', ')').ok()?;
            let arguments = crate::source::java::split_top_level(&arguments, ',');
            let amount = arguments.get(2)?;
            let maximum_health = crate::parsing::regex_cache::cached_regex(
                r"(?is)(?:func_110138_aP|getMaxHealth)\s*\(\s*\)\s*\*\s*(?:\(\s*(?:this\s*\.\s*)?[A-Za-z_$][A-Za-z0-9_$]*\s*\(\s*\)\s*\?\s*)?(\d+(?:\.\d+)?)\s*[fFdD]?"
            ).ok()?.captures(amount);
            let (fallback_multiplier, upgraded_multiplier) = if amount.contains('?') {
                let captures = crate::parsing::regex_cache::cached_regex(
                    r"(?is)\?\s*(\d+(?:\.\d+)?)\s*[fFdD]?\s*:\s*(\d+(?:\.\d+)?)"
                ).ok()?.captures(amount)?;
                let fallback = captures.get(2)?.as_str().parse::<f32>().ok()
                    .filter(|value| value.is_finite() && *value > 0.0 && *value <= 10.0)?;
                let upgraded = captures.get(1)?.as_str().parse::<f32>().ok()
                    .filter(|value| value.is_finite() && *value > 0.0 && *value <= 10.0);
                (fallback, upgraded)
            } else if let Some(capture) = maximum_health {
                let value = capture.get(1)?.as_str().parse::<f32>().ok()
                    .filter(|value| value.is_finite() && *value > 0.0 && *value <= 10.0)?;
                (value, None)
            } else if crate::parsing::regex_cache::cached_regex(
                r"(?is)(?:func_110138_aP|getMaxHealth)\s*\(\s*\)\s*$"
            ).ok()?.is_match(amount) {
                // A direct max-health amount is 100% max-health true damage.
                (1.0, None)
            } else {
                return None;
            };
            let conditions = if first_max.is_some() && first_max.unwrap().start() < call.start() {
                invert_conditions(shared_conditions.clone())
            } else {
                shared_conditions.clone()
            };
            rules.push(ProjectileImpactRule {
                form: 0, divisor: 1, multiplier: 1.0,
                true_damage_multiplier: Some(fallback_multiplier),
                upgraded_true_damage_multiplier: upgraded_multiplier,
                damage_classes: parse_damage_classes(&arguments, 3),
                attacker_min_fraction: conditions.attacker_health_min_fraction,
                attacker_max_fraction: conditions.attacker_health_max_fraction,
                target_min_fraction: conditions.target_health_min_fraction,
                target_max_fraction: conditions.target_health_max_fraction,
                target_effect: None, target_effect_required: None,
                consume_target_effect: false, apply_target_effect_duration: None,
                    additional_target_multiplier: 0.0,
                });
        }

        if let Some(call) = first_max {
            let call_open = call.end().checked_sub(1)?;
            let (arguments, _) = crate::source::java::extract_balanced(&body, call_open, '(', ')').ok()?;
            let arguments = crate::source::java::split_top_level(&arguments, ',');
            let divisor = arguments.get(2)?.trim().parse::<u32>().ok()
                .filter(|value| *value > 0)?;
            let multiplier = parse_multiplier(&arguments);
            let conditions = if first_true.is_some() && first_true.unwrap().start() < call.start() {
                invert_conditions(shared_conditions.clone())
            } else {
                shared_conditions.clone()
            };
            rules.push(ProjectileImpactRule {
                form: 0, divisor, multiplier,

                true_damage_multiplier: None,
                upgraded_true_damage_multiplier: None,
                damage_classes: parse_damage_classes(&arguments, if multiplier != 1.0 { 4 } else { 3 }),
                attacker_min_fraction: conditions.attacker_health_min_fraction,
                attacker_max_fraction: conditions.attacker_health_max_fraction,
                target_min_fraction: conditions.target_health_min_fraction,
                target_max_fraction: conditions.target_health_max_fraction,
                target_effect: None, target_effect_required: None,
                consume_target_effect: false, apply_target_effect_duration: None,
                    additional_target_multiplier: parse_additional_target_multiplier(&arguments),
                });
        }
        }
    }
    if rules.is_empty() && return_behavior.is_none() && split_behavior.is_none()
        && tick_field_behavior.is_none()
        && area_radius.is_none() && area_effects.is_empty()
        && direct_hit_damage.is_none() && !kill_target_on_direct_hit {
        return None;
    }
    rules.sort_by_key(|rule| rule.form);
    let block_impact_only = body.contains("Type.BLOCK") || body.contains(".BLOCK");
    let (sequential_chain, chain_exclusion) =
        source_projectile_chain_behavior(&source, &body, area_radius.is_some());
    let homing_behavior = source_projectile_homing_behavior(&source);
    let accumulates_legacy_targets = block_impact_only
        && source.contains("hitCreatures")
        && crate::parsing::regex_cache::cached_regex(
            r"(?is)\b(?:func_72872_a|getEntitiesWithinAABB|getEntitiesOfClass)\s*\("
        ).ok().is_some_and(|regex| regex.is_match(&source));
    let accumulate_pierced_targets = accumulates_legacy_targets || sequential_chain;
    let excluded_entity_class = chain_exclusion.or_else(|| {
        crate::parsing::regex_cache::cached_regex(
            r"(?is)instanceof\s+([A-Za-z_$][A-Za-z0-9_$.]*ParticleTrojan)"
        ).ok().and_then(|pattern| pattern.captures(&source))
            .and_then(|capture| capture.get(1))
            .map(|value| value.as_str().rsplit('.').next().unwrap_or(value.as_str()).to_owned())
    });
    let selection_patterns = projectile_selection_patterns(&source);
    let gravity = projectile_gravity(&source);
    let zero_gravity = gravity.is_some_and(|value| value.abs() < f32::EPSILON);
    Some(ProjectileImpactProfile {
        area_radius,
        area_effects,
        direct_hit_damage,
        kill_target_on_direct_hit,
        thrower_heal_max_health_fraction,
        child_spawns: Vec::new(),
        rules,
        boost_negative_effects_on_hit,
        return_behavior,
        block_impact_only,
        accumulate_pierced_targets,
        excluded_entity_class,
        selection_patterns,
        zero_gravity,
        gravity,
        homing_behavior,
        tick_field_behavior,
        split_behavior,
    })
}

#[derive(Debug, Clone)]
pub(crate) struct ProjectileLaunchProfile {
    pub(crate) shot_count: u32,
    pub(crate) velocity: f32,
    /// Legacy shootFromRotation pitch offset between yaw and velocity.
    pub(crate) pitch_offset: f32,
    pub(crate) inaccuracy: f32,
    pub(crate) cooldown_ticks: u32,
    pub(crate) weapon_form: Option<u8>,
    pub(crate) random_weapon_form_bound: Option<u8>,
    pub(crate) upgraded: bool,
    pub(crate) split_on_launch: bool,
    pub(crate) ammo_tag: Option<String>,
    pub(crate) maximum_ammo: Option<u32>,
    pub(crate) boolean_mode_tag: Option<String>,
    pub(crate) boolean_mode_default: Option<bool>,
    pub(crate) integer_mode_tag: Option<String>,
    pub(crate) integer_mode_step: i32,
    pub(crate) integer_mode_wrap: Option<(i32, bool)>,
    pub(crate) mode_requires_sneaking: bool,
    pub(crate) requires_bar_hidden: bool,
    pub(crate) consume_one_on_use: bool,
}

pub(crate) fn parse_projectile_number(value: &str) -> Option<f32> {
    value.trim()
        .trim_end_matches(|ch: char| matches!(ch, 'f' | 'F' | 'd' | 'D'))
        .parse::<f32>().ok()
        .filter(|number| number.is_finite() && *number >= 0.0 && *number <= 1024.0)
}

/// Recover generic hand-fired projectile parameters from a legacy item-use
/// method. Only direct volley, launch-heading and cooldown facts are carried.
pub(crate) fn projectile_launch_profile(registry_name: &str, source_text: &str) -> ProjectileLaunchProfile {
    let source = crate::source::java::strip_java_comments(source_text);
    let fallback = ProjectileLaunchProfile {
        shot_count: 1,
        velocity: 1.5,
        pitch_offset: 0.0,
        inaccuracy: 1.0,
        cooldown_ticks: 0,
        weapon_form: None,
        random_weapon_form_bound: None,
        upgraded: false,
        split_on_launch: false,
        ammo_tag: None,
        maximum_ammo: None,
        boolean_mode_tag: None,
        boolean_mode_default: None,
        integer_mode_tag: None,
        integer_mode_step: 0,
        integer_mode_wrap: None,
        mode_requires_sneaking: false,
        requires_bar_hidden: false,
        consume_one_on_use: false,
    };
    let Some(method) = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(?:func_77659_a|onItemRightClick|use|chargeStart)\s*\("
    ).ok().and_then(|regex| regex.find(&source)) else {
        return fallback;
    };
    let Some(signature_open) = method.end().checked_sub(1) else { return fallback; };
    let Ok((_, signature_end)) = crate::source::java::extract_balanced(
        &source, signature_open, '(', ')'
    ) else { return fallback; };
    let Some(body_open) = source[signature_end..].find('{').map(|offset| signature_end + offset) else {
        return fallback;
    };
    let Ok((body, _)) = crate::source::java::extract_balanced(&source, body_open, '{', '}') else {
        return fallback;
    };

    let mut profile = fallback;
    let (boolean_mode_tag, boolean_mode_default, mode_requires_sneaking) = recover_boolean_mode_toggle(&body);
    profile.boolean_mode_tag = boolean_mode_tag;
    profile.boolean_mode_default = boolean_mode_default;
    profile.mode_requires_sneaking = mode_requires_sneaking;
    let (integer_mode_tag, integer_mode_step, integer_mode_wrap) = recover_integer_mode_step(&body);
    profile.integer_mode_tag = integer_mode_tag;
    profile.integer_mode_step = integer_mode_step;
    profile.integer_mode_wrap = integer_mode_wrap;
    let checks_durability_bar = crate::parsing::regex_cache::cached_regex(
        r"(?is)(?:this\s*\.\s*)?showDurabilityBar\s*\("
    ).ok().is_some_and(|regex| regex.is_match(&body));
    let rejects_visible_bar = crate::parsing::regex_cache::cached_regex(
        r"(?is)if\s*\(\s*(?:this\s*\.\s*)?showDurabilityBar\s*\([^)]*\)\s*\)\s*(?:return|\{)"
    ).ok().is_some_and(|regex| regex.is_match(&body));
    let fires_only_when_bar_hidden = crate::parsing::regex_cache::cached_regex(
        r"(?is)if\s*\(\s*!\s*(?:this\s*\.\s*)?showDurabilityBar\s*\([^{}]*\)\s*\)\s*\{"
    ).ok().is_some_and(|regex| regex.is_match(&body));
    profile.requires_bar_hidden = checks_durability_bar
        && (rejects_visible_bar || fires_only_when_bar_hidden);
    profile.consume_one_on_use = crate::parsing::regex_cache::cached_regex(
        r"(?is)(?:func_190918_g|shrink)\s*\(\s*1\s*\)|\.stackSize\s*(?:--|-=\s*1)"
    ).ok().is_some_and(|regex| regex.is_match(&body));
    let heading_pattern = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(?:func_184538_a|shootFromRotation)\s*\("
    ).ok();
    let loop_pattern = crate::parsing::regex_cache::cached_regex(
        r"(?is)\bfor\s*\(\s*(?:int|var)\s+[A-Za-z_$][A-Za-z0-9_$]*\s*=\s*0\s*;\s*[A-Za-z_$][A-Za-z0-9_$]*\s*<\s*(\d+)\s*;\s*[^)]*\)"
    ).ok();
    if let (Some(heading_pattern), Some(loop_pattern)) =
        (heading_pattern.as_ref(), loop_pattern.as_ref())
    {
        // Only count a loop as a volley when that loop itself contains the
        // projectile heading call. Unrelated use-method loops must not turn a
        // single launch into an accidental multi-shot.
        let mut launch_loop_counts = Vec::new();
        for capture in loop_pattern.captures_iter(&body) {
            let Some(matched) = capture.get(0) else { continue; };
            let after_header = &body[matched.end()..];
            let whitespace = after_header.len() - after_header.trim_start().len();
            let open = matched.end() + whitespace;
            if !body[open..].starts_with('{') {
                continue;
            }
            let Ok((loop_body, _)) =
                crate::source::java::extract_balanced(&body, open, '{', '}') else { continue; };
            if heading_pattern.is_match(&loop_body) {
                if let Some(count) = capture.get(1)
                    .and_then(|value| value.as_str().parse::<u32>().ok())
                    .filter(|count| (1..=128).contains(count))
                {
                    launch_loop_counts.push(count);
                }
            }
        }
        if launch_loop_counts.len() == 1 {
            profile.shot_count = launch_loop_counts[0];
        }
    }

    if let Some(heading) = heading_pattern.as_ref().and_then(|regex| regex.find(&body)) {
        if let Some(open) = heading.end().checked_sub(1) {
            if let Ok((arguments, _)) = crate::source::java::extract_balanced(
                &body, open, '(', ')'
            ) {
                let arguments = crate::source::java::split_top_level(&arguments, ',');
                if let Some(value) = arguments.get(3).and_then(|value| {
                    value.trim().trim_end_matches(|ch: char| matches!(ch, 'f' | 'F' | 'd' | 'D'))
                        .parse::<f32>().ok()
                        .filter(|number| number.is_finite() && number.abs() <= 90.0)
                }) {
                    profile.pitch_offset = value;
                }
                if let Some(value) = arguments.get(4).and_then(|value| parse_projectile_number(value)) {
                    profile.velocity = value.clamp(0.05, 16.0);
                }
                if let Some(value) = arguments.get(5).and_then(|value| parse_projectile_number(value)) {
                    profile.inaccuracy = value.clamp(0.0, 64.0);
                }
            }
        }
    }

    profile.upgraded = crate::parsing::regex_cache::cached_regex(
        r"(?is)\.(?:setUpgraded|setDouble)\s*\(\s*\)"
    ).ok().is_some_and(|regex| regex.is_match(&body));
    // Only the launcher whose item-use path explicitly arms the projectile
    // enables splitting. Other weapons using the same projectile remain normal.
    profile.split_on_launch = crate::parsing::regex_cache::cached_regex(
        r"(?is)\.\s*setSplitting\s*\(\s*\)"
    ).ok().is_some_and(|regex| regex.is_match(&body));
    // Legacy counted projectiles store a finite reserve on the stack, then
    // decrement it once per use and delete the last item when exhausted.
    if let Some(initial) = crate::parsing::regex_cache::cached_regex(
        r#"(?is)(?:func_74768_a|putInt)\s*\(\s*"([^"]+)"\s*,\s*(\d+)\s*\)"#
    ).ok().and_then(|regex| regex.captures(&body)) {
        let tag = initial.get(1).map(|value| value.as_str().to_owned());
        let maximum = initial.get(2).and_then(|value| value.as_str().parse::<u32>().ok())
            .filter(|value| (1..=100_000).contains(value));
        if let (Some(tag), Some(maximum)) = (tag, maximum) {
            let escaped = regex::escape(&tag);
            let decrements = crate::parsing::regex_cache::cached_regex(&format!(
                r#"(?is)(?:func_74768_a|putInt)\s*\(\s*"{escaped}"\s*,[\s\S]*?(?:func_74762_e|getInt)\s*\(\s*"{escaped}"\s*\)\s*-\s*1\s*\)"#
            )).ok().is_some_and(|regex| regex.is_match(&body));
            let removes_empty_stack = body.contains("func_190918_g(1)")
                && crate::parsing::regex_cache::cached_regex(&format!(
                    r#"(?is)(?:func_74762_e|getInt)\s*\(\s*"{escaped}"\s*\)\s*(?:==|<=)\s*0"#
                )).ok().is_some_and(|regex| regex.is_match(&body));
            if decrements && removes_empty_stack {
                profile.ammo_tag = Some(tag);
                profile.maximum_ammo = Some(maximum);
            }
        }
    }


    let wanted_registry = registry_name.rsplit(':').next().unwrap_or(registry_name);
    if let Some(form) = crate::parsing::regex_cache::cached_regex(
        r#"(?is)\bcase\s+"([^"]+)"\s*:\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\.\s*setForm\s*\(\s*\(byte\)\s*(\d+)\s*\)"#
    ).ok().and_then(|regex| regex.captures_iter(&body).find(|capture| {
        capture.get(1).is_some_and(|value| value.as_str() == wanted_registry)
    })).and_then(|capture| capture.get(2))
        .and_then(|capture| capture.as_str().parse::<u8>().ok()) {
        profile.weapon_form = Some(form);
    }
    profile.random_weapon_form_bound = crate::parsing::regex_cache::cached_regex(
        r"(?is)\.setForm\s*\(\s*\(byte\)\s*[A-Za-z_$][A-Za-z0-9_$.]*\.nextInt\s*\(\s*(\d+)\s*\)\s*\)"
    ).ok().and_then(|regex| regex.captures(&body))
        .and_then(|capture| capture.get(1))
        .and_then(|value| value.as_str().parse::<u8>().ok())
        .filter(|bound| (1..=32).contains(bound));

    if let Some(cooldown) = crate::parsing::regex_cache::cached_regex(
        r"(?is)\bgetCooldown\s*\([^)]*\)\s*\{"
    ).ok().and_then(|regex| regex.find(&source)) {
        if let Some(open) = source[cooldown.start()..cooldown.end()].rfind('{')
            .map(|offset| cooldown.start() + offset) {
            if let Ok((cooldown_body, _)) = crate::source::java::extract_balanced(
                &source, open, '{', '}'
            ) {
                if let Some(milliseconds) = crate::parsing::regex_cache::cached_regex(
                    r"(?is)\breturn\s+(\d+)\s*;"
                ).ok().and_then(|regex| regex.captures(&cooldown_body))
                    .and_then(|capture| capture.get(1))
                    .and_then(|capture| capture.as_str().parse::<u32>().ok())
                    .filter(|value| *value <= 600_000) {
                    profile.cooldown_ticks = milliseconds.saturating_add(49) / 50;
                }
            }
        }
    }
    profile
}

pub(crate) fn compiled_instruction_number(
    class: &crate::bytecode::ClassFile,
    instruction: &crate::bytecode::Instruction,
) -> Option<f64> {
    use crate::bytecode::ConstantValue;
    match instruction.opcode {
        0x02..=0x08 => Some((instruction.opcode as i32 - 0x03) as f64),
        0x09..=0x0a => Some((instruction.opcode - 0x09) as f64),
        0x0b..=0x0d => Some((instruction.opcode - 0x0b) as f64),
        0x0e..=0x0f => Some((instruction.opcode - 0x0e) as f64),
        0x10 => instruction.operands.first().map(|value| *value as i8 as f64),
        0x11 if instruction.operands.len() >= 2 => Some(
            i16::from_be_bytes([instruction.operands[0], instruction.operands[1]]) as f64
        ),
        0x12..=0x14 => {
            let index = if instruction.opcode == 0x12 {
                *instruction.operands.first()? as u16
            } else {
                u16::from_be_bytes([
                    *instruction.operands.first()?,
                    *instruction.operands.get(1)?,
                ])
            };
            match class.constant(index)? {
                ConstantValue::Integer(value) => Some(value as f64),
                ConstantValue::Float(value) => Some(value as f64),
                ConstantValue::Long(value) => Some(value as f64),
                ConstantValue::Double(value) => Some(value),
                _ => None,
            }
        }
        _ => None,
    }
}

pub(crate) fn compiled_instruction_float(
    class: &crate::bytecode::ClassFile,
    instruction: &crate::bytecode::Instruction,
) -> Option<f32> {
    use crate::bytecode::ConstantValue;
    match instruction.opcode {
        0x0b..=0x0d => Some((instruction.opcode - 0x0b) as f32),
        0x12..=0x14 => {
            let index = if instruction.opcode == 0x12 {
                *instruction.operands.first()? as u16
            } else {
                u16::from_be_bytes([
                    *instruction.operands.first()?,
                    *instruction.operands.get(1)?,
                ])
            };
            match class.constant(index)? {
                ConstantValue::Float(value) => Some(value),
                ConstantValue::Double(value) => Some(value as f32),
                _ => None,
            }
        }
        _ => None,
    }
}

pub(crate) fn compiled_instruction_string(
    class: &crate::bytecode::ClassFile,
    instruction: &crate::bytecode::Instruction,
) -> Option<String> {
    if !matches!(instruction.opcode, 0x12 | 0x13) {
        return None;
    }
    let index = if instruction.opcode == 0x12 {
        *instruction.operands.first()? as u16
    } else {
        u16::from_be_bytes([
            *instruction.operands.first()?,
            *instruction.operands.get(1)?,
        ])
    };
    match class.constant(index)? {
        crate::bytecode::ConstantValue::String(value) => Some(value),
        _ => class.string_constant(index).map(str::to_owned),
    }
}

pub(crate) fn compiled_instruction_member(
    class: &crate::bytecode::ClassFile,
    instruction: &crate::bytecode::Instruction,
) -> Option<(String, String, String)> {
    if !(0xb2..=0xb9).contains(&instruction.opcode) || instruction.operands.len() < 2 {
        return None;
    }
    let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
    class.member_reference(index)
}

pub(crate) fn compiled_class_path<'a>(
    class_files: &'a BTreeMap<String, PathBuf>,
    class_name: &str,
) -> Option<&'a PathBuf> {
    let simple = class_name.rsplit(['/', '.']).next().unwrap_or(class_name);
    class_files.get(simple).or_else(|| {
        class_files.iter()
            .find(|(name, _)| name.rsplit(['/', '.']).next() == Some(simple))
            .map(|(_, path)| path)
    })
}

struct UseGraphClass {
    class: crate::bytecode::ClassFile,
    method_instructions: Vec<std::sync::OnceLock<Option<Vec<crate::bytecode::Instruction>>>>,
}

/// Launcher/projectile pairing walks the same item classes once per projectile; parse and decode each only once.
fn cached_use_class(path: &Path) -> Option<std::sync::Arc<UseGraphClass>> {
    use std::sync::{Arc, Mutex, OnceLock};
    static CACHE: OnceLock<Mutex<std::collections::HashMap<PathBuf, Option<Arc<UseGraphClass>>>>> = OnceLock::new();
    let cache = CACHE.get_or_init(Default::default);
    if let Some(hit) = cache.lock().unwrap().get(path) {
        return hit.clone();
    }
    let built = fs::read(path).ok()
        .and_then(|bytes| crate::bytecode::ClassFile::parse(&bytes).ok())
        .map(|class| {
            let method_instructions = class.methods.iter().map(|_| OnceLock::new()).collect();
            Arc::new(UseGraphClass { class, method_instructions })
        });
    cache.lock().unwrap().insert(path.to_path_buf(), built.clone());
    built
}

pub(crate) fn compiled_item_projectile_use_offset(
    item_class_path: &Path,
    projectile_class: &str,
) -> Option<usize> {
    fn search_use_graph(
        class_path: &Path,
        wanted: &str,
        depth: usize,
        visited_classes: &mut BTreeSet<PathBuf>,
    ) -> Option<usize> {
        if depth > 8 || !visited_classes.insert(class_path.to_path_buf()) {
            return None;
        }
        let parsed = cached_use_class(class_path)?;
        let class = &parsed.class;
        let this_name = class.this_name()?.to_owned();
        let parent_name = class.super_name().map(str::to_owned);
        let use_methods = ["func_77659_a", "onItemRightClick", "use", "useItem"];
        let mut queue = class.methods.iter().enumerate()
            .filter(|(_, method)| use_methods.contains(&method.name.as_str()))
            .map(|(index, _)| index)
            .collect::<Vec<_>>();
        let mut visited_methods = BTreeSet::<(String, String)>::new();
        let mut parent_call_offsets = Vec::new();

        while let Some(method_index) = queue.pop() {
            let method = &class.methods[method_index];
            if !visited_methods.insert((method.name.clone(), method.descriptor.clone())) {
                continue;
            }
            let Some(code) = method.code.as_ref() else { continue; };
            let _ = code;
            let Some(instructions) = parsed.method_instructions[method_index]
                .get_or_init(|| {
                    let code = class.methods[method_index].code.as_ref()?;
                    crate::bytecode::decode_instructions(&code.code).ok()
                })
                .as_ref() else {
                continue;
            };
            for instruction in instructions {
                if instruction.opcode == 0xbb && instruction.operands.len() >= 2 {
                    let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                    if class.class_name(index).is_some_and(|name| {
                        name.rsplit('/').next() == Some(wanted)
                    }) {
                        return Some(instruction.offset);
                    }
                }

                let Some((owner, name, descriptor)) =
                    compiled_instruction_member(class, instruction) else {
                        continue;
                    };
                if !matches!(instruction.opcode, 0xb6 | 0xb7 | 0xb8 | 0xb9) {
                    continue;
                }
                if owner == this_name {
                    if let Some(index) = class.methods.iter().position(|candidate| {
                        candidate.name == name && candidate.descriptor == descriptor
                    }) {
                        queue.push(index);
                    }
                } else if parent_name.as_deref() == Some(owner.as_str())
                    && use_methods.contains(&name.as_str())
                {
                    // A subclass can launch its upgraded projectile and then call
                    // super.onItemRightClick to launch the inherited base projectile.
                    parent_call_offsets.push(instruction.offset);
                }
            }
        }

        let parent_simple = parent_name.as_deref()
            .and_then(|name| name.rsplit('/').next());
        let parent_path = parent_simple
            .and_then(|name| class_path.parent().map(|parent| parent.join(format!("{name}.class"))));
        if let Some(parent_path) = parent_path {
            if parent_path.is_file()
                && search_use_graph(&parent_path, wanted, depth + 1, visited_classes).is_some()
            {
                parent_call_offsets.sort_unstable();
                return parent_call_offsets.into_iter().next();
            }
        }
        None
    }

    let wanted = projectile_class.rsplit(['/', '.']).next().unwrap_or(projectile_class);
    search_use_graph(item_class_path, wanted, 0, &mut BTreeSet::new())
}

fn compiled_projectile_has_cooldown_bar_guard(
    class: &crate::bytecode::ClassFile,
    instructions: &[crate::bytecode::Instruction],
) -> bool {
    instructions.iter().enumerate().any(|(index, instruction)| {
        let Some((_, name, descriptor)) = compiled_instruction_member(class, instruction) else {
            return false;
        };
        if name != "showDurabilityBar" || !descriptor.ends_with(")Z") {
            return false;
        }
        // Both legacy source polarities are legitimate guards:
        // if (showDurabilityBar(stack)) return; and
        // if (!showDurabilityBar(stack)) { fire(); }.
        instructions.iter().skip(index + 1).take(4)
            .any(|candidate| matches!(candidate.opcode, 0x99 | 0x9a))
    })
}

pub(crate) fn compiled_projectile_launch_profile(
    item_class_name: &str,
    class_files: &BTreeMap<String, PathBuf>,
) -> Option<ProjectileLaunchProfile> {
    let path = compiled_class_path(class_files, item_class_name)?;
    let bytes = fs::read(path).ok()?;
    let class = crate::bytecode::ClassFile::parse(&bytes).ok()?;
    let mut profile = ProjectileLaunchProfile {
        shot_count: 1,
        velocity: 1.5,
        pitch_offset: 0.0,
        inaccuracy: 1.0,
        cooldown_ticks: 0,
        weapon_form: None,
        random_weapon_form_bound: None,
        upgraded: false,
        split_on_launch: false,
        ammo_tag: None,
        maximum_ammo: None,
        boolean_mode_tag: None,
        boolean_mode_default: None,
        integer_mode_tag: None,
        integer_mode_step: 0,
        integer_mode_wrap: None,
        mode_requires_sneaking: false,
        requires_bar_hidden: false,
        consume_one_on_use: false,
    };
    let use_methods = ["func_77659_a", "onItemRightClick", "use", "useItem"];
    let mut found_launch = false;

    for method in class.methods.iter().filter(|method| use_methods.contains(&method.name.as_str())) {
        let Some(code) = method.code.as_ref() else { continue; };
        let Ok(instructions) = crate::bytecode::decode_instructions(&code.code) else { continue; };
        profile.requires_bar_hidden |= compiled_projectile_has_cooldown_bar_guard(&class, &instructions);
        let method_names = instructions.iter().filter_map(|instruction| compiled_instruction_member(&class, instruction))
            .map(|(_, name, _)| name).collect::<BTreeSet<_>>();
        let method_strings = instructions.iter().filter_map(|instruction| compiled_instruction_string(&class, instruction))
            .collect::<BTreeSet<_>>();
        if method_names.iter().any(|name| matches!(name.as_str(), "func_74767_n" | "getBoolean"))
            && method_names.iter().any(|name| matches!(name.as_str(), "func_74757_a" | "putBoolean" | "setBoolean")) {
            if let Some(tag) = method_strings.iter().find(|value| !value.is_empty() && value.len() <= 64).cloned() {
                profile.boolean_mode_tag = Some(tag);
                profile.mode_requires_sneaking = method_names.iter()
                    .any(|name| matches!(name.as_str(), "func_70093_af" | "isSneaking" | "isShiftKeyDown"));
            }
        }
        for (index, instruction) in instructions.iter().enumerate() {
            let Some((_, name, _)) = compiled_instruction_member(&class, instruction) else { continue; };
            if name == "setSplitting" {
                profile.split_on_launch = true;
            }
            if !matches!(name.as_str(), "func_184538_a" | "shootFromRotation" | "setThrowableHeading") {
                if name == "setUpgraded" {
                    profile.upgraded = true;
                }
                continue;
            }

            // Arguments are pushed in source order. In reverse stack order the
            // first three float constants are inaccuracy, velocity and pitch offset.
            let launch_floats = instructions[..index].iter().rev().take(24)
                .filter_map(|candidate| compiled_instruction_float(&class, candidate))
                .take(3)
                .collect::<Vec<_>>();
            if launch_floats.len() >= 2 {
                let inaccuracy = launch_floats[0];
                let velocity = launch_floats[1];
                if velocity.is_finite() && (0.05..=16.0).contains(&velocity) {
                    profile.velocity = velocity;
                    profile.inaccuracy = if inaccuracy.is_finite() {
                        inaccuracy.clamp(0.0, 64.0)
                    } else {
                        profile.inaccuracy
                    };
                    if launch_floats.len() >= 3 && launch_floats[2].is_finite()
                        && launch_floats[2].abs() <= 90.0 {
                        profile.pitch_offset = launch_floats[2];
                    }
                    found_launch = true;
                }
            }
        }
    }
    if !found_launch {
        return None;
    }

    // ItemCooldown subclasses frequently keep getCooldown on the concrete item;
    // follow the compiled superclass chain when a subclass inherits it.
    let mut current_path = Some(path.to_path_buf());
    let mut visited = BTreeSet::new();
    for _ in 0..12 {
        let Some(path) = current_path.take() else { break; };
        if !visited.insert(path.clone()) { break; }
        let Ok(bytes) = fs::read(&path) else { break; };
        let Ok(current) = crate::bytecode::ClassFile::parse(&bytes) else { break; };
        if let Some(cooldown) = current.methods.iter()
            .find(|method| method.name.eq_ignore_ascii_case("getCooldown"))
            .and_then(|method| method.code.as_ref())
            .and_then(|code| crate::bytecode::decode_instructions(&code.code).ok())
            .and_then(|instructions| instructions.iter().rev().take(8)
                .find_map(|instruction| compiled_instruction_number(&current, instruction)))
            .filter(|value| value.is_finite() && *value >= 0.0 && *value <= 600_000.0)
        {
            let milliseconds = cooldown.round() as u32;
            profile.cooldown_ticks = milliseconds.saturating_add(49) / 50;
            break;
        }
        current_path = current.super_name()
            .and_then(|name| compiled_class_path(class_files, name))
            .cloned();
    }
    Some(profile)
}

pub(crate) fn compiled_projectile_return_profile(
    class: &crate::bytecode::ClassFile,
) -> Option<ProjectileReturnProfile> {
    let field_names = class.fields.iter()
        .map(|field| (field.name.as_str(), field.descriptor.as_str()))
        .collect::<BTreeSet<_>>();
    if !field_names.iter().any(|(name, descriptor)| *name == "speed" && *descriptor == "D") {
        return None;
    }
    if !field_names.iter().any(|(name, descriptor)| *name == "rebound" && *descriptor == "Z")
        || !field_names.iter().any(|(name, descriptor)| *name == "returned" && *descriptor == "Z")
    {
        return None;
    }

    let tick = class.methods.iter().find(|method| {
        matches!(method.name.as_str(), "func_70071_h_" | "tick")
    })?;
    let tick_code = tick.code.as_ref()?;
    let tick_instructions = crate::bytecode::decode_instructions(&tick_code.code).ok()?;
    let tick_refs = tick_instructions.iter()
        .filter_map(|instruction| compiled_instruction_member(class, instruction))
        .collect::<Vec<_>>();
    let returns_to_owner = tick_refs.iter().any(|(_, name, _)| {
        matches!(name.as_str(), "func_85052_h" | "getOwner" | "getThrower")
    });
    let restores_inventory = tick_refs.iter().any(|(_, name, _)| {
        matches!(name.as_str(), "func_70441_a" | "addItemStackToInventory" | "add")
    });
    let writes_stack_data = tick_refs.iter().any(|(_, name, _)| {
        matches!(name.as_str(), "func_74768_a" | "putInt" | "setInteger")
    });
    let item_lock_tag = tick_instructions.iter()
        .filter_map(|instruction| compiled_instruction_string(class, instruction))
        .find(|value| value == "empty_data")?;
    if !returns_to_owner || !restores_inventory || !writes_stack_data || item_lock_tag != "empty_data" {
        return None;
    }

    let return_distance = tick_instructions.iter().enumerate().find_map(|(index, instruction)| {
        let (_, name, _) = compiled_instruction_member(class, instruction)?;
        if !matches!(name.as_str(), "func_72433_c" | "length") { return None; }
        tick_instructions.iter().skip(index + 1).take(8)
            .find_map(|candidate| compiled_instruction_number(class, candidate))
            .filter(|value| value.is_finite() && *value > 0.1 && *value <= 32.0)
            .map(|value| value as f32)
    })?;

    let mut initial_speed = None;
    for constructor in class.methods.iter().filter(|method| method.name == "<init>") {
        let Some(code) = constructor.code.as_ref() else { continue; };
        let Ok(instructions) = crate::bytecode::decode_instructions(&code.code) else { continue; };
        for (index, instruction) in instructions.iter().enumerate() {
            let Some((owner, name, _)) = compiled_instruction_member(class, instruction) else { continue; };
            if instruction.opcode != 0xb5 || name != "speed"
                || owner.rsplit('/').next() != class.this_name().and_then(|value| value.rsplit('/').next())
            {
                continue;
            }
            initial_speed = instructions[..index].iter().rev().take(6)
                .find_map(|candidate| compiled_instruction_number(class, candidate))
                .map(|value| value as f32)
                .filter(|value| value.is_finite() && *value > 0.0 && *value <= 1.0);
            if initial_speed.is_some() { break; }
        }
        if initial_speed.is_some() { break; }
    }
    let initial_speed = initial_speed?;

    let maximum_speed = tick_instructions.iter().enumerate().find_map(|(index, instruction)| {
        let (owner, name, _) = compiled_instruction_member(class, instruction)?;
        if instruction.opcode != 0xb4 || name != "speed"
            || owner.rsplit('/').next() != class.this_name().and_then(|value| value.rsplit('/').next())
        {
            return None;
        }
        tick_instructions.iter().skip(index + 1).take(5)
            .find_map(|candidate| compiled_instruction_number(class, candidate))
            .filter(|value| value.is_finite() && *value > initial_speed as f64 && *value <= 4.0)
            .map(|value| value as f32)
    })?;

    let speed_increment = tick_instructions.iter().enumerate().find_map(|(index, instruction)| {
        let (owner, name, _) = compiled_instruction_member(class, instruction)?;
        if instruction.opcode != 0xb5 || name != "speed"
            || owner.rsplit('/').next() != class.this_name().and_then(|value| value.rsplit('/').next())
        {
            return None;
        }
        let preceding = &tick_instructions[..index];
        if !preceding.iter().rev().take(8).any(|candidate| candidate.opcode == 0x63) {
            return None;
        }
        preceding.iter().rev().take(8)
            .find_map(|candidate| compiled_instruction_number(class, candidate))
            .filter(|value| value.is_finite() && *value > 0.0 && *value < initial_speed as f64 * 10.0)
            .map(|value| value as f32)
    })?;

    // Only preserve an age-based return cutoff when the legacy tick method
    // explicitly compares its age field. Chain projectiles without such a guard
    // must be allowed to finish their target sequence naturally.
    let flight_timeout_ticks = tick_instructions.iter().enumerate().find_map(|(index, instruction)| {
        let (_, name, _) = compiled_instruction_member(class, instruction)?;
        if !matches!(name.as_str(), "field_70173_aa" | "tickCount" | "ticksExisted") {
            return None;
        }
        tick_instructions.iter().skip(index + 1).take(5)
            .find_map(|candidate| compiled_instruction_number(class, candidate))
            .and_then(|value| u32::try_from(value as i64).ok())
            .filter(|value| (1..=12_000).contains(value))
    });

    // The legacy trident increments its essence during impact, then serializes
    // that value when it returns the weapon to the owner's inventory. The key
    // therefore lives in the tick/return method, not necessarily the hit hook.
    let essence_tag = if field_names.iter().any(|(name, _)| *name == "essence") {
        tick_instructions.iter()
            .filter_map(|instruction| compiled_instruction_string(class, instruction))
            .find(|value| value == "essence")
    } else {
        None
    };

    Some(ProjectileReturnProfile {
        item_lock_tag,
        return_distance,
        initial_speed,
        maximum_speed,
        speed_increment,
        flight_timeout_ticks,
        essence_tag,
    })
}

pub(crate) fn compiled_instruction_integer(
    class: &crate::bytecode::ClassFile,
    instruction: &crate::bytecode::Instruction,
) -> Option<i32> {
    use crate::bytecode::ConstantValue;
    match instruction.opcode {
        0x02..=0x08 => Some(instruction.opcode as i32 - 0x03),
        0x10 => instruction.operands.first().map(|value| *value as i8 as i32),
        0x11 if instruction.operands.len() >= 2 =>
            Some(i16::from_be_bytes([instruction.operands[0], instruction.operands[1]]) as i32),
        0x12..=0x14 => {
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

pub(crate) fn compiled_local_load_index(instruction: &crate::bytecode::Instruction) -> Option<u8> {
    match instruction.opcode {
        0x19 => instruction.operands.first().copied(),
        0x2a..=0x2d => Some(instruction.opcode - 0x2a),
        _ => None,
    }
}

pub(crate) fn compiled_local_store_index(instruction: &crate::bytecode::Instruction) -> Option<u8> {
    match instruction.opcode {
        0x3a => instruction.operands.first().copied(),
        0x4b..=0x4e => Some(instruction.opcode - 0x4b),
        _ => None,
    }
}

pub(crate) fn compiled_branch_target(instruction: &crate::bytecode::Instruction) -> Option<usize> {
    if !(0x99..=0xa8).contains(&instruction.opcode) || instruction.operands.len() < 2 {
        return None;
    }
    let relative = i16::from_be_bytes([instruction.operands[0], instruction.operands[1]]) as i64;
    usize::try_from(instruction.offset as i64 + relative).ok()
}

pub(crate) fn compiled_switch_case_targets(
    instruction: &crate::bytecode::Instruction,
) -> Option<(usize, Vec<(u8, usize)>)> {
    if !matches!(instruction.opcode, 0xaa | 0xab) {
        return None;
    }
    let bytes = &instruction.operands;
    let mut cursor = 0usize;
    while (instruction.offset + 1 + cursor) % 4 != 0 {
        cursor = cursor.checked_add(1)?;
    }
    let read_i32 = |at: &mut usize| -> Option<i32> {
        let end = (*at).checked_add(4)?;
        let chunk = bytes.get(*at..end)?;
        *at = end;
        Some(i32::from_be_bytes(chunk.try_into().ok()?))
    };
    let default_relative = read_i32(&mut cursor)?;
    let default_target = usize::try_from(instruction.offset as i64 + default_relative as i64).ok()?;
    let mut cases = Vec::new();
    if instruction.opcode == 0xaa {
        let low = read_i32(&mut cursor)?;
        let high = read_i32(&mut cursor)?;
        if high < low || high as i64 - low as i64 > 255 {
            return None;
        }
        for form in low..=high {
            let relative = read_i32(&mut cursor)?;
            let target = usize::try_from(instruction.offset as i64 + relative as i64).ok()?;
            if (0..=255).contains(&form) {
                cases.push((form as u8, target));
            }
        }
    } else {
        let count = read_i32(&mut cursor)?;
        if !(0..=256).contains(&count) {
            return None;
        }
        for _ in 0..count {
            let form = read_i32(&mut cursor)?;
            let relative = read_i32(&mut cursor)?;
            let target = usize::try_from(instruction.offset as i64 + relative as i64).ok()?;
            if (0..=255).contains(&form) {
                cases.push((form as u8, target));
            }
        }
    }
    Some((default_target, cases))
}

pub(crate) fn compiled_projectile_attacker_local(
    class: &crate::bytecode::ClassFile,
    instructions: &[crate::bytecode::Instruction],
) -> Option<u8> {
    for (index, instruction) in instructions.iter().enumerate() {
        let Some((_, name, _)) = compiled_instruction_member(class, instruction) else { continue; };
        if !matches!(name.as_str(), "func_85052_h" | "getThrower" | "getOwner") {
            continue;
        }
        if let Some(local) = instructions.iter().skip(index + 1).take(16)
            .find_map(compiled_local_store_index)
        {
            return Some(local);
        }
    }
    None
}

pub(crate) fn compiled_projectile_health_conditions(
    class: &crate::bytecode::ClassFile,
    instructions: &[crate::bytecode::Instruction],
    region_start: usize,
    damage_call_index: usize,
    attacker_local: Option<u8>,
) -> ProjectileHealthConditions {
    let mut conditions = ProjectileHealthConditions::default();
    let end = damage_call_index.min(instructions.len());
    if region_start >= end {
        return conditions;
    }
    for index in region_start..end {
        let Some((_, name, _)) = compiled_instruction_member(class, &instructions[index]) else { continue; };
        if !matches!(name.as_str(), "func_110143_aJ" | "getHealth") {
            continue;
        }
        let Some(subject_local) = index.checked_sub(1)
            .and_then(|previous| compiled_local_load_index(&instructions[previous]))
        else { continue; };
        let max_health_index = (index + 1..end.min(index + 12)).find(|candidate| {
            compiled_instruction_member(class, &instructions[*candidate])
                .is_some_and(|(_, method, _)| matches!(method.as_str(), "func_110138_aP" | "getMaxHealth"))
        });
        let Some(max_health_index) = max_health_index else { continue; };
        let compare_index = (max_health_index + 1..end.min(max_health_index + 12))
            .find(|candidate| matches!(instructions[*candidate].opcode, 0x95 | 0x96));
        let Some(compare_index) = compare_index else { continue; };
        let Some(branch) = instructions.iter().skip(compare_index + 1).take(3)
            .find(|candidate| (0x99..=0x9e).contains(&candidate.opcode))
        else { continue; };
        let Some(branch_target) = compiled_branch_target(branch) else { continue; };

        let coefficient = instructions[index + 1..max_health_index].iter().rev()
            .find_map(|candidate| compiled_instruction_number(class, candidate))
            .unwrap_or(1.0);
        let after_max = &instructions[max_health_index + 1..compare_index];
        let factor = after_max.iter().rev()
            .find_map(|candidate| compiled_instruction_number(class, candidate));
        let has_divide = after_max.iter().any(|candidate| candidate.opcode == 0x6e);
        let has_multiply = after_max.iter().any(|candidate| candidate.opcode == 0x6a);
        let fraction = match (has_divide, has_multiply, factor) {
            (true, true, Some(value)) if value > 0.0 => Some(coefficient / value),
            (true, false, Some(value)) if value > 0.0 => Some(1.0 / value),
            (false, true, Some(value)) => Some(coefficient * value),
            _ => None,
        }.filter(|value| value.is_finite() && (0.0..=2.0).contains(value));
        let Some(fraction) = fraction else { continue; };

        let branch_skips_damage = branch_target > instructions[damage_call_index].offset;
        let minimum_threshold = match branch.opcode {
            0x9b | 0x9e => branch_skips_damage,
            0x9c | 0x9d => !branch_skips_damage,
            _ => continue,
        };
        if attacker_local == Some(subject_local) {
            if minimum_threshold {
                conditions.attacker_health_min_fraction = Some(fraction as f32);
            } else {
                conditions.attacker_health_max_fraction = Some(fraction as f32);
            }
        } else if minimum_threshold {
            conditions.target_health_min_fraction = Some(fraction as f32);
        } else {
            conditions.target_health_max_fraction = Some(fraction as f32);
        }
    }
    conditions
}

pub(crate) fn compiled_projectile_impact_rule(
    class: &crate::bytecode::ClassFile,
    instructions: &[crate::bytecode::Instruction],
    region_start: usize,
    call_index: usize,
    form: u8,
    attacker_local: Option<u8>,
) -> Option<ProjectileImpactRule> {
    let (_, call_name, descriptor) = compiled_instruction_member(class, &instructions[call_index])?;
    let conditions = compiled_projectile_health_conditions(class, instructions, region_start, call_index, attacker_local);
    if call_name == "dealMaxHealth" {
        let arguments = descriptor.split(')').next().unwrap_or("");
        if !arguments.contains('I') {
            return None;
        }
        let integer_constants = instructions[region_start..call_index].iter().enumerate()
            .filter_map(|(offset, instruction)| compiled_instruction_integer(class, instruction)
                .map(|value| (region_start + offset, value)))
            .collect::<Vec<_>>();
        if integer_constants.is_empty() {
            return None;
        }
        let has_integer_multiply = instructions[region_start..call_index]
            .iter().any(|instruction| instruction.opcode == 0x68);
        let (divisor_index, divisor, integer_multiplier) =
            if arguments.contains('F') && has_integer_multiply && integer_constants.len() >= 2 {
                let divisor = integer_constants[integer_constants.len() - 2];
                let multiplier = integer_constants[integer_constants.len() - 1];
                (divisor.0, divisor.1, Some(multiplier.1 as f32))
            } else {
                let divisor = *integer_constants.last()?;
                (divisor.0, divisor.1, None)
            };
        if divisor <= 0 {
            return None;
        }
        let float_multiplier = if arguments.contains('F') && integer_multiplier.is_none() {
            instructions[divisor_index + 1..call_index].iter().rev()
                .find_map(|instruction| compiled_instruction_float(class, instruction))
        } else {
            None
        };
        let multiplier = integer_multiplier.or(float_multiplier).unwrap_or(1.0);
        if !multiplier.is_finite() || multiplier < 0.0 || multiplier > 1000.0 {
            return None;
        }
        let mut damage_classes = Vec::new();
        for instruction in instructions[region_start..call_index].iter().rev().take(12) {
            let Some(value) = compiled_instruction_string(class, instruction) else { continue; };
            if !matches!(value.as_str(), "empty_data" | "essence")
                && !value.trim().is_empty() && !damage_classes.contains(&value)
            {
                damage_classes.push(value);
            }
        }
        damage_classes.reverse();
        return Some(ProjectileImpactRule {
            form, divisor: divisor as u32, multiplier,
            true_damage_multiplier: None, upgraded_true_damage_multiplier: None,
            damage_classes,
            attacker_min_fraction: conditions.attacker_health_min_fraction,
            attacker_max_fraction: conditions.attacker_health_max_fraction,
            target_min_fraction: conditions.target_health_min_fraction,
            target_max_fraction: conditions.target_health_max_fraction,
            target_effect: None, target_effect_required: None,
            consume_target_effect: false, apply_target_effect_duration: None,
                    additional_target_multiplier: 0.0,
                });
    }
    if call_name == "dealTrueDamage" {
        let has_max_health = instructions[region_start..call_index].iter().any(|candidate| {
            compiled_instruction_member(class, candidate).is_some_and(|(_, name, _)| {
                matches!(name.as_str(), "func_110138_aP" | "getMaxHealth")
            })
        });
        if !has_max_health || !descriptor.contains('F') {
            return None;
        }
        let multiplier = instructions[region_start..call_index].iter().rev()
            .find_map(|candidate| compiled_instruction_float(class, candidate))
            .unwrap_or(1.0);
        if !multiplier.is_finite() || multiplier <= 0.0 || multiplier > 10.0 {
            return None;
        }
        let mut damage_classes = Vec::new();
        for candidate in instructions[region_start..call_index].iter().rev().take(10) {
            let Some(value) = compiled_instruction_string(class, candidate) else { continue; };
            if !matches!(value.as_str(), "empty_data" | "essence")
                && !value.trim().is_empty() && !damage_classes.contains(&value)
            {
                damage_classes.push(value);
            }
        }
        damage_classes.reverse();
        return Some(ProjectileImpactRule {
            form, divisor: 1, multiplier: 1.0,
            true_damage_multiplier: Some(multiplier),
            upgraded_true_damage_multiplier: None, damage_classes,
            attacker_min_fraction: conditions.attacker_health_min_fraction,
            attacker_max_fraction: conditions.attacker_health_max_fraction,
            target_min_fraction: conditions.target_health_min_fraction,
            target_max_fraction: conditions.target_health_max_fraction,
            target_effect: None, target_effect_required: None,
            consume_target_effect: false, apply_target_effect_duration: None,
                    additional_target_multiplier: 0.0,
                });
    }
    None
}

pub(crate) fn compiled_projectile_form_impact_rules(
    class: &crate::bytecode::ClassFile,
    instructions: &[crate::bytecode::Instruction],
) -> Option<Vec<ProjectileImpactRule>> {
    let switch_index = instructions.iter().enumerate().find_map(|(index, instruction)| {
        if !matches!(instruction.opcode, 0xaa | 0xab) {
            return None;
        }
        let has_form_getter = instructions[..index].iter().rev().take(4).any(|candidate| {
            compiled_instruction_member(class, candidate)
                .is_some_and(|(_, name, _)| name == "getForm")
        });
        has_form_getter.then_some(index)
    })?;
    let (default_target, cases) = compiled_switch_case_targets(&instructions[switch_index])?;
    if cases.is_empty() {
        return None;
    }
    let attacker_local = compiled_projectile_attacker_local(class, instructions);
    let mut boundaries = cases.iter().map(|(_, target)| *target).collect::<Vec<_>>();
    boundaries.push(default_target);
    boundaries.sort_unstable();
    boundaries.dedup();

    let mut rules = Vec::new();
    for (form, target) in cases {
        let end = boundaries.iter().copied().find(|boundary| *boundary > target)
            .unwrap_or_else(|| instructions.last().map(|instruction| instruction.offset + 1).unwrap_or(target));
        let start_index = instructions.iter().position(|instruction| instruction.offset == target)?;
        let end_index = instructions.iter().position(|instruction| instruction.offset >= end)
            .unwrap_or(instructions.len());
        for call_index in start_index..end_index {
            let Some((_, method, _)) = compiled_instruction_member(class, &instructions[call_index]) else { continue; };
            if !matches!(method.as_str(), "dealMaxHealth" | "dealTrueDamage") {
                continue;
            }
            if let Some(rule) = compiled_projectile_impact_rule(
                class, instructions, start_index, call_index, form, attacker_local
            ) {
                rules.push(rule);
            }
        }
    }
    (!rules.is_empty()).then_some(rules)
}

pub(crate) fn compiled_projectile_split_profile(
    class: &crate::bytecode::ClassFile,
) -> Option<ProjectileSplitProfile> {
    let split_field = class.fields.iter().any(|field| {
        field.descriptor == "Z" && field.name.to_ascii_lowercase().contains("split")
    });
    if !split_field || !class.methods.iter().any(|method| method.name == "setSplitting") {
        return None;
    }
    let tick = class.methods.iter().find(|method| {
        matches!(method.name.as_str(), "func_70071_h_" | "tick")
    })?;
    let code = tick.code.as_ref()?;
    let instructions = crate::bytecode::decode_instructions(&code.code).ok()?;
    let refs = instructions.iter()
        .filter_map(|instruction| compiled_instruction_member(class, instruction))
        .collect::<Vec<_>>();
    if !refs.iter().any(|(_, name, _)| matches!(name.as_str(), "setThrower" | "setOwner"))
        || !refs.iter().any(|(_, name, _)| matches!(name.as_str(), "func_70186_c" | "setThrowableHeading" | "shoot"))
        || !refs.iter().any(|(_, name, _)| matches!(name.as_str(), "func_72838_d" | "addFreshEntity" | "spawnEntity"))
    {
        return None;
    }

    let ticks_field = instructions.iter().position(|instruction| {
        instruction.opcode == 0xb4
            && compiled_instruction_member(class, instruction).is_some_and(|(_, name, _)| {
                matches!(name.as_str(), "field_70173_aa" | "ticksExisted" | "tickCount")
            })
    })?;
    let delay_ticks = instructions.iter().skip(ticks_field + 1).take(4)
        .find_map(|instruction| projectile_instruction_integer(class, instruction))
        .filter(|value| (1..=1200).contains(value))?;

    // Match the integer comparison immediately preceding construction of a
    // child of this projectile. Earlier tick loops can be particle loops.
    let mut child_count = None;
    for (new_index, instruction) in instructions.iter().enumerate() {
        if instruction.opcode != 0xbb { continue; }
        let Some(bytes) = instruction.operands.get(0..2) else { continue };
        let class_index = u16::from_be_bytes([bytes[0], bytes[1]]);
        if class.class_name(class_index) != class.this_name() { continue; }
        let start = new_index.saturating_sub(8);
        for compare_index in (start..new_index).rev() {
            if !(0x9f..=0xa4).contains(&instructions[compare_index].opcode) { continue; }
            if let Some(count) = compare_index.checked_sub(1)
                .and_then(|index| projectile_instruction_integer(class, &instructions[index]))
            {
                if (1..=256).contains(&count) {
                    child_count = Some(count);
                }
            }
            break;
        }
        if child_count.is_some() { break; }
    }
    let child_count = child_count?;
    let numbers = instructions.iter()
        .filter_map(|instruction| compiled_instruction_number(class, instruction))
        .collect::<Vec<_>>();
    let child_velocity = numbers.iter().copied()
        .find(|value| (0.05..=16.0).contains(value))? as f32;
    let child_inaccuracy = numbers.iter().copied()
        .find(|value| (*value as f32) > child_velocity + 0.01 && *value <= 64.0)? as f32;
    let sound_id = refs.iter()
        .find(|(owner, _, _)| owner.ends_with("/SoundInit") || owner.ends_with(".SoundInit"))
        .and_then(|(_, field, _)| crate::conversion::sounds::normalize_legacy_sound_id(field));

    Some(ProjectileSplitProfile {
        delay_ticks: delay_ticks as u32,
        child_count: child_count as u32,
        child_velocity,
        child_inaccuracy,
        sound_id,
        sound_volume: 1.5,
        sound_pitch: 1.0,
    })
}

fn compiled_projectile_branch_target(instruction: &crate::bytecode::Instruction) -> Option<usize> {
    match instruction.opcode {
        0x99..=0xa8 if instruction.operands.len() >= 2 => {
            let displacement = i16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            instruction.offset.checked_add_signed(displacement as isize)
        }
        0xc8 if instruction.operands.len() >= 4 => {
            let displacement = i32::from_be_bytes([
                instruction.operands[0], instruction.operands[1],
                instruction.operands[2], instruction.operands[3],
            ]);
            instruction.offset.checked_add_signed(displacement as isize)
        }
        _ => None,
    }
}

fn compiled_integer_local(instruction: &crate::bytecode::Instruction) -> Option<u8> {
    match instruction.opcode {
        0x1a..=0x1d => Some(instruction.opcode - 0x1a),
        0x15 if !instruction.operands.is_empty() => Some(instruction.operands[0]),
        _ => None,
    }
}

/// Recover a counted child-construction loop by tying its exit comparison to a
/// matching iinc and backward branch. Numeric constants elsewhere in the tick
/// method are intentionally ignored.
fn compiled_projectile_child_loop_count(
    class: &crate::bytecode::ClassFile,
    instructions: &[crate::bytecode::Instruction],
    new_index: usize,
    spawn_index: usize,
) -> Option<u32> {
    let spawn_offset = instructions.get(spawn_index)?.offset;
    for branch_index in (2..new_index).rev() {
        let branch = &instructions[branch_index];
        if !(0x9f..=0xa4).contains(&branch.opcode) { continue; }
        let Some(exit_offset) = compiled_projectile_branch_target(branch) else { continue; };
        if exit_offset <= spawn_offset { continue; }

        let load = &instructions[branch_index - 2];
        let Some(local) = compiled_integer_local(load) else { continue; };
        let Some(limit) = projectile_instruction_integer(class, &instructions[branch_index - 1])
            .filter(|value| (1..=256).contains(value)) else { continue; };

        let increments_local = instructions.iter().any(|candidate| {
            candidate.opcode == 0x84
                && candidate.operands.len() >= 2
                && candidate.operands[0] == local
                && candidate.offset > spawn_offset
                && candidate.offset < exit_offset
        });
        if !increments_local { continue; }

        let has_back_edge = instructions.iter().any(|candidate| {
            matches!(candidate.opcode, 0xa7 | 0xc8)
                && candidate.offset > spawn_offset
                && candidate.offset < exit_offset
                && compiled_projectile_branch_target(candidate)
                    .is_some_and(|target| target <= load.offset)
        });
        if has_back_edge { return Some(limit as u32); }
    }
    None
}

fn compiled_projectile_spawn_randomization(
    class: &crate::bytecode::ClassFile,
    instructions: &[crate::bytecode::Instruction],
    new_index: usize,
    spawn_index: usize,
) -> (f32, f32, bool) {
    let position_index = instructions.iter().enumerate()
        .skip(new_index + 1).take(spawn_index.saturating_sub(new_index))
        .find_map(|(index, candidate)| {
            let (_, name, _) = compiled_instruction_member(class, candidate)?;
            matches!(name.as_str(), "func_70107_b" | "setPosition" | "setPos" | "moveTo")
                .then_some(index)
        });
    let Some(position_index) = position_index else { return (0.0, 0.0, false); };
    let position_start = new_index + 1;
    let position_instructions = &instructions[position_start..position_index];
    let random_calls = position_instructions.iter().filter(|candidate| {
        compiled_instruction_member(class, candidate)
            .is_some_and(|(_, name, _)| name == "nextDouble")
    }).count();
    let position_numbers = position_instructions.iter()
        .filter_map(|instruction| compiled_instruction_number(class, instruction))
        .collect::<Vec<_>>();
    let has_two_minus_one = position_numbers.iter().any(|value| (*value - 2.0).abs() < 0.0001)
        && position_numbers.iter().any(|value| (*value - 1.0).abs() < 0.0001);
    let random_radius = if random_calls >= 3 && has_two_minus_one { 1.0 } else { 0.0 };

    let mut motion_scale = 0.0f32;
    for (index, candidate) in position_instructions.iter().enumerate() {
        if candidate.opcode != 0xb4 { continue; }
        let Some((owner, field, _)) = compiled_instruction_member(class, candidate) else { continue; };
        let is_horizontal_motion = owner.contains("Vec3d")
            && matches!(field.as_str(), "field_72450_a" | "field_72449_c" | "x" | "z");
        if !is_horizontal_motion { continue; }
        if let Some(value) = position_instructions.iter().skip(index + 1).take(3)
            .find_map(|instruction| compiled_instruction_number(class, instruction))
            .filter(|value| value.is_finite() && *value > 0.0 && *value <= 16.0)
        {
            motion_scale = value as f32;
            break;
        }
    }

    let randomized_direction = instructions[..new_index].iter().any(|candidate| {
        compiled_instruction_member(class, candidate)
            .is_some_and(|(_, name, _)| matches!(name.as_str(), "func_178789_a" | "func_178785_b" | "rotatePitch" | "rotateYaw"))
    }) && instructions[..new_index].iter().filter(|candidate| {
        compiled_instruction_member(class, candidate)
            .is_some_and(|(_, name, _)| name == "nextDouble")
    }).count() >= 2;
    (random_radius, motion_scale, randomized_direction)
}

fn compiled_projectile_child_spawns(
    class: &crate::bytecode::ClassFile,
    child_registry_names: &BTreeMap<String, (String, String)>,
) -> Vec<ProjectileChildSpawnProfile> {
    if child_registry_names.is_empty() { return Vec::new(); }
    let Some(tick) = class.methods.iter().find(|method| {
        matches!(method.name.as_str(), "func_70071_h_" | "onUpdate" | "tick")
    }) else { return Vec::new(); };
    let Some(code) = tick.code.as_ref() else { return Vec::new(); };
    let Ok(instructions) = crate::bytecode::decode_instructions(&code.code) else {
        return Vec::new();
    };
    let interval_ticks = instructions.iter().enumerate().find_map(|(index, instruction)| {
        let (_, name, _) = compiled_instruction_member(class, instruction)?;
        if !matches!(name.as_str(), "field_70173_aa" | "ticksExisted" | "tickCount") {
            return None;
        }
        let rem_index = instructions.iter().enumerate().skip(index + 1).take(8)
            .find_map(|(index, candidate)| (candidate.opcode == 0x70).then_some(index))?;
        instructions[index + 1..rem_index].iter().rev().take(5)
            .find_map(|candidate| projectile_instruction_integer(class, candidate))
            .filter(|value| (1..=72_000).contains(value))
            .map(|value| value as u32)
    }).unwrap_or(1);

    let mut found = Vec::new();
    for (new_index, instruction) in instructions.iter().enumerate() {
        if instruction.opcode != 0xbb || instruction.operands.len() < 2 { continue; }
        let cp = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
        let Some(child_class) = class.class_name(cp) else { continue; };
        let simple = child_class.rsplit('/').next().unwrap_or(child_class);
        let Some((child_class_name, child_registry_name)) =
            child_registry_names.get(&compact_projectile_class(simple)).cloned() else {
            continue;
        };
        if class.this_name().is_some_and(|name| {
            compact_projectile_class(name.rsplit('/').next().unwrap_or(name))
                == compact_projectile_class(simple)
        }) {
            continue;
        }

        let end_index = instructions.iter().enumerate().skip(new_index + 1)
            .find_map(|(index, candidate)| {
                let (_, name, _) = compiled_instruction_member(class, candidate)?;
                matches!(name.as_str(), "func_72838_d" | "spawnEntityInWorld" | "addFreshEntity" | "spawnEntity")
                    .then_some(index)
            });
        let Some(end_index) = end_index else { continue; };
        let segment = &instructions[new_index..=end_index];
        let has_owner = segment.iter().any(|candidate| {
            compiled_instruction_member(class, candidate).is_some_and(|(_, name, _)| {
                matches!(name.as_str(), "setThrower" | "setOwner")
            })
        });
        let Some(heading_index) = segment.iter().position(|candidate| {
            compiled_instruction_member(class, candidate).is_some_and(|(_, name, _)| {
                matches!(name.as_str(), "func_70186_c" | "setThrowableHeading" | "shoot")
            })
        }) else { continue; };
        if !has_owner { continue; }
        let floats = segment[..=heading_index].iter()
            .filter_map(|candidate| compiled_instruction_float(class, candidate))
            .filter(|value| value.is_finite() && value.abs() <= 64.0)
            .collect::<Vec<_>>();
        let Some(child_velocity) = floats.iter().rev().nth(1).copied()
            .filter(|value| (0.05..=16.0).contains(value)) else { continue; };
        let child_inaccuracy = floats.iter().rev().next().copied()
            .filter(|value| (0.0..=64.0).contains(value)).unwrap_or(0.0);
        let child_count = compiled_projectile_child_loop_count(
            class, &instructions, new_index, end_index
        ).unwrap_or(1);
        let (randomized_spawn_offset_radius, spawn_motion_offset_scale,
            randomized_spawn_direction) = compiled_projectile_spawn_randomization(
                class, &instructions, new_index, end_index
            );
        found.push(ProjectileChildSpawnProfile {
            child_class_name,
            child_registry_name,
            interval_ticks,
            child_count,
            child_velocity,
            child_inaccuracy,
            spawn_height_offset: 0.0,
            randomized_spawn_offset_radius,
            spawn_motion_offset_scale,
            randomized_spawn_direction,
        });
    }
    found.sort_by(|left, right| left.child_registry_name.cmp(&right.child_registry_name));
    found.dedup_by(|left, right| left.child_registry_name == right.child_registry_name);
    found
}

fn compiled_projectile_impact_methods(
    class: &crate::bytecode::ClassFile,
) -> Vec<Vec<crate::bytecode::Instruction>> {
    let Some(root) = class.methods.iter().position(|method| {
        matches!(method.name.as_str(), "func_70184_a" | "onHit" | "onImpact")
    }) else { return Vec::new(); };
    let owner = class.this_name().unwrap_or_default().to_owned();
    let mut queue = vec![(root, 0usize)];
    let mut visited = BTreeSet::<usize>::new();
    let mut bodies = Vec::new();
    while let Some((method_index, depth)) = queue.pop() {
        if depth > 4 || !visited.insert(method_index) { continue; }
        let Some(code) = class.methods[method_index].code.as_ref() else { continue; };
        let Ok(instructions) = crate::bytecode::decode_instructions(&code.code) else { continue; };
        for instruction in &instructions {
            let Some((target_owner, name, descriptor)) = compiled_instruction_member(class, instruction) else { continue; };
            if target_owner != owner || matches!(name.as_str(), "<init>" | "<clinit>") { continue; }
            if let Some(target) = class.methods.iter().position(|candidate| {
                candidate.name == name && candidate.descriptor == descriptor
            }) {
                if !visited.contains(&target) { queue.push((target, depth + 1)); }
            }
        }
        bodies.push(instructions);
    }
    bodies
}


/// Recover sequential target homing from the projectile's tick bytecode. The
/// collection and index are class fields referenced by both impact and tick
/// methods, and the tick must combine indexed target lookup, a close-range
/// threshold, normalized steering, and projectile-velocity writes.
fn compiled_projectile_chain_behavior(
    class: &crate::bytecode::ClassFile,
    impact_bodies: &[Vec<crate::bytecode::Instruction>],
    has_area_radius: bool,
) -> (bool, Option<String>) {
    if !has_area_radius {
        return (false, None);
    }
    let collection_fields = class.fields.iter()
        .filter(|field| {
            field.descriptor.contains("java/util/ArrayList")
                || field.descriptor.contains("java/util/List")
                || field.descriptor.contains("java/util/Collection")
        })
        .map(|field| field.name.as_str())
        .collect::<BTreeSet<_>>();
    let index_fields = class.fields.iter()
        .filter(|field| field.descriptor == "I"
            && field.name.to_ascii_lowercase().contains("index"))
        .map(|field| field.name.as_str())
        .collect::<BTreeSet<_>>();
    if collection_fields.is_empty() || index_fields.is_empty() {
        return (false, None);
    }

    let Some(tick_method) = class.methods.iter().find(|method| {
        matches!(method.name.as_str(), "func_70071_h_" | "onUpdate" | "tick")
    }) else {
        return (false, None);
    };
    let Some(tick_code) = tick_method.code.as_ref() else {
        return (false, None);
    };
    let Ok(tick) = crate::bytecode::decode_instructions(&tick_code.code) else {
        return (false, None);
    };
    let this_name = class.this_name().unwrap_or_default();
    let tick_refs = tick.iter().filter_map(|instruction| {
        compiled_instruction_member(class, instruction)
            .map(|member| (instruction.opcode, member))
    }).collect::<Vec<_>>();
    let references_collection = tick_refs.iter().any(|(_, (owner, name, _))| {
        owner == this_name && collection_fields.contains(name.as_str())
    });
    let references_index = tick_refs.iter().any(|(_, (owner, name, _))| {
        owner == this_name && index_fields.contains(name.as_str())
    });
    let indexed_get = tick_refs.iter().any(|(_, (owner, name, _))| {
        name == "get" && (owner.contains("ArrayList") || owner.contains("List"))
    });
    let measures_target_distance = tick_refs.iter().any(|(_, (_, name, _))| {
        matches!(name.as_str(), "func_70032_d" | "distanceTo")
    });
    let normalizes_direction = tick_refs.iter().any(|(_, (_, name, _))| {
        matches!(name.as_str(), "func_72432_b" | "normalize")
    });
    let velocity_writes = tick_refs.iter().filter_map(|(opcode, (_, name, _))| {
        (*opcode == 0xb5).then_some(name.as_str())
    }).collect::<BTreeSet<_>>();
    let writes_xyz_motion = [
        "field_70159_w", "field_70181_x", "field_70179_y",
    ].iter().all(|field| velocity_writes.contains(field));
    let close_range = tick.iter().any(|instruction| {
        compiled_instruction_number(class, instruction)
            .is_some_and(|value| (value - 0.5).abs() < 0.0001)
    });
    let speed_field = class.fields.iter().find(|field| {
        field.name.eq_ignore_ascii_case("speed")
            && matches!(field.descriptor.as_str(), "D" | "F")
    });
    let writes_unit_speed = speed_field.is_some_and(|field| {
        tick.iter().enumerate().any(|(index, instruction)| {
            compiled_instruction_member(class, instruction).is_some_and(|(_, name, _)| {
                instruction.opcode == 0xb5 && name == field.name
            }) && tick[index.saturating_sub(8)..index].iter().any(|candidate| {
                compiled_instruction_number(class, candidate)
                    .is_some_and(|value| (value - 1.0).abs() < 0.0001)
            })
        })
    });
    let impact_refs = impact_bodies.iter().flatten().filter_map(|instruction| {
        compiled_instruction_member(class, instruction)
            .map(|member| (instruction.opcode, member))
    }).collect::<Vec<_>>();
    let impact_uses_collection = impact_refs.iter().any(|(_, (owner, name, _))| {
        owner == this_name && collection_fields.contains(name.as_str())
    });
    let impact_adds_targets = impact_refs.iter().any(|(_, (owner, name, _))| {
        name == "add" && (owner.contains("ArrayList") || owner.contains("List"))
    });
    if !references_collection || !references_index || !indexed_get
        || !measures_target_distance || !normalizes_direction || !writes_xyz_motion
        || !close_range || !writes_unit_speed || !impact_uses_collection
        || !impact_adds_targets
    {
        return (false, None);
    }

    let exclusion = impact_bodies.iter().find_map(|instructions| {
        // Use the nearest external instanceof guard preceding the collection
        // append. Earlier checks may only validate the direct collision entity.
        let append_index = instructions.iter().position(|instruction| {
            compiled_instruction_member(class, instruction).is_some_and(|(owner, name, _)| {
                name == "add" && (owner.contains("ArrayList") || owner.contains("List"))
            })
        })?;
        instructions[..append_index].iter().rev().find_map(|instruction| {
            if instruction.opcode != 0xc1 || instruction.operands.len() < 2 {
                return None;
            }
            let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            let class_name = class.class_name(index)?;
            if class_name.starts_with("java/") || class_name.starts_with("javax/")
                || class_name.starts_with("net/minecraft/")
            {
                return None;
            }
            class_name.rsplit('/').next().map(str::to_owned)
        })
    });
    (true, exclusion)
}

/// Recognize compiled positive didSuccessfulHit() guards around an effect.
/// Java emits invokeinterface/ifeq; the false branch skips the body while the
/// effect constructor remains on the fall-through path.
fn compiled_projectile_effect_inside_success_gate(
    class: &crate::bytecode::ClassFile,
    instructions: &[crate::bytecode::Instruction],
    effect_offset: usize,
) -> bool {
    for (index, instruction) in instructions.iter().enumerate() {
        let Some((_, name, descriptor)) = compiled_instruction_member(class, instruction) else {
            continue;
        };
        if name != "didSuccessfulHit" || descriptor != "()Z" {
            continue;
        }
        let Some(branch) = instructions.iter().skip(index + 1).take(3)
            .find(|candidate| matches!(candidate.opcode, 0x99..=0x9a)) else {
            continue;
        };
        // A positive if-body compiles as IFEQ skipping the body when false.
        if branch.opcode != 0x99 {
            continue;
        }
        let Some(branch_target) = compiled_projectile_branch_target(branch) else {
            continue;
        };
        if branch_target > effect_offset && effect_offset > branch.offset {
            return true;
        }
    }
    false
}

fn compiled_projectile_area_effects(
    class: &crate::bytecode::ClassFile,
    bodies: &[Vec<crate::bytecode::Instruction>],
    effect_registry_names: &BTreeMap<String, String>,
) -> Vec<ProjectileAreaEffect> {
    let mut effects = Vec::new();
    for instructions in bodies {
        for (index, instruction) in instructions.iter().enumerate() {
            let Some((owner, name, descriptor)) = compiled_instruction_member(class, instruction) else { continue; };
            if name != "<init>" || !owner.rsplit('/').next().is_some_and(|simple| {
                matches!(simple, "PotionEffect" | "MobEffectInstance")
            }) {
                continue;
            }
            let constructor_type = owner.rsplit('/').next().unwrap_or(&owner);
            let Some(constructor_start) = instructions[..index].iter().enumerate().rev()
                .find_map(|(candidate_index, candidate)| {
                    if candidate.opcode != 0xbb || candidate.operands.len() < 2 {
                        return None;
                    }
                    let cp_index = u16::from_be_bytes([candidate.operands[0], candidate.operands[1]]);
                    class.class_name(cp_index).and_then(|name| {
                        (name.rsplit('/').next() == Some(constructor_type))
                            .then_some(candidate_index)
                    })
                }) else {
                    continue;
                };
            let constructor_instructions = &instructions[constructor_start + 1..index];
            let field = constructor_instructions.iter().rev()
                .filter_map(|candidate| compiled_instruction_member(class, candidate))
                .find(|(field_owner, _, _)| {
                    field_owner.rsplit('/').next().is_some_and(|simple| {
                        matches!(simple, "PotionInit" | "MobEffects" | "Effects")
                    })
                })
                .map(|(_, field, _)| field);
            let Some(registry_name) = field.and_then(|field| effect_registry_names.get(&field)).cloned() else {
                continue;
            };
            if !descriptor.contains("II") { continue; }
            let values = constructor_instructions.iter()
                .filter_map(|candidate| compiled_instruction_integer(class, candidate))
                .filter(|value| (0..=72_000).contains(value))
                .map(|value| value as f64)
                .collect::<Vec<_>>();
            if values.len() < 2 { continue; }
            let amplifier = values[values.len() - 1].round() as u32;
            let duration_ticks = values[values.len() - 2].round() as u32;
            if duration_ticks == 0 || duration_ticks > 72_000 || amplifier > 255 { continue; }
            let on_successful_hit = compiled_projectile_effect_inside_success_gate(
                class, instructions, instructions[constructor_start].offset
            );
            if !effects.iter().any(|effect: &ProjectileAreaEffect| {
                effect.effect_registry_name == registry_name
                    && effect.duration_ticks == duration_ticks && effect.amplifier == amplifier
                    && effect.on_successful_hit == on_successful_hit
            }) {
                effects.push(ProjectileAreaEffect {
                    effect_registry_name: registry_name, duration_ticks, amplifier,
                    on_successful_hit,
                    direct_hit_only: false,
                });
            }
        }
    }
    effects
}

fn compiled_direct_projectile_hit_behavior(
    class: &crate::bytecode::ClassFile,
    bodies: &[Vec<crate::bytecode::Instruction>],
) -> (Option<f32>, bool) {
    let mut direct_damage = None::<f32>;
    let mut kill_target = false;

    for instructions in bodies {
        let mut collision_target_locals = BTreeSet::<u8>::new();
        let mut collision_result_indices = BTreeSet::<usize>::new();

        for (index, instruction) in instructions.iter().enumerate() {
            let Some((owner, name, _)) = compiled_instruction_member(class, instruction) else {
                continue;
            };
            let is_collision_entity = matches!(name.as_str(), "entityHit" | "field_72308_g")
                || (name == "getEntity" && (
                    owner.contains("HitResult") || owner.contains("RayTrace")
                        || owner.contains("MovingObjectPosition")
                ));
            if !is_collision_entity { continue; }
            collision_result_indices.insert(index);
            for candidate in instructions.iter().skip(index + 1).take(10) {
                if let Some(local) = compiled_local_store_index(candidate) {
                    collision_target_locals.insert(local);
                    break;
                }
            }
        }
        if collision_result_indices.is_empty() { continue; }

        for (index, instruction) in instructions.iter().enumerate() {
            let Some((_, name, _)) = compiled_instruction_member(class, instruction) else {
                continue;
            };
            let is_damage = matches!(name.as_str(), "func_70097_a" | "attackEntityFrom" | "hurt");
            let is_kill = matches!(name.as_str(), "setDead" | "kill" | "func_70106_y");
            if !is_damage && !is_kill { continue; }

            let before = &instructions[index.saturating_sub(20)..index];
            let receiver_is_collision_target = before.iter().rev().take(16).any(|candidate| {
                compiled_local_load_index(candidate)
                    .is_some_and(|local| collision_target_locals.contains(&local))
            }) || instructions[..index].iter().enumerate().rev().take(3)
                .any(|(candidate_index, _)| collision_result_indices.contains(&candidate_index));
            if !receiver_is_collision_target { continue; }

            if is_kill {
                kill_target = true;
            }
            if is_damage {
                let amount = before.iter().rev().take(12)
                    .find_map(|candidate| compiled_instruction_float(class, candidate))
                    .filter(|value| value.is_finite() && *value > 0.0 && *value <= 1_000_000.0);
                if let Some(amount) = amount {
                    direct_damage = Some(direct_damage.map_or(amount, |current| current.max(amount)));
                }
            }
        }
    }
    (direct_damage, kill_target)
}

pub(crate) fn compiled_projectile_impact_profile(
    class: &crate::bytecode::ClassFile,
) -> Option<ProjectileImpactProfile> {
    compiled_projectile_impact_profile_with_effects(class, &BTreeMap::new())
}

pub(crate) fn compiled_projectile_impact_profile_with_effects(
    class: &crate::bytecode::ClassFile,
    effect_registry_names: &BTreeMap<String, String>,
) -> Option<ProjectileImpactProfile> {
    let split_behavior = compiled_projectile_split_profile(class);
    let bodies = compiled_projectile_impact_methods(class);
    if bodies.is_empty() { return None; }
    let area_radius = bodies.iter().find_map(|instructions| {
        instructions.iter().enumerate().find_map(|(index, instruction)| {
            let (_, name, _) = compiled_instruction_member(class, instruction)?;
            if !matches!(name.as_str(), "func_72872_a" | "getEntitiesWithinAABB" | "getEntitiesOfClass") {
                return None;
            }
            instructions[..index].iter().rev().take(12)
                .find_map(|candidate| compiled_instruction_number(class, candidate))
                .filter(|value| value.is_finite() && *value > 0.1 && *value <= 128.0)
                .map(|value| value as f32)
        })
    });
    let area_effects = compiled_projectile_area_effects(class, &bodies, effect_registry_names);
    let (direct_hit_damage, kill_target_on_direct_hit) =
        compiled_direct_projectile_hit_behavior(class, &bodies);
    let (sequential_chain, chain_exclusion) =
        compiled_projectile_chain_behavior(class, &bodies, area_radius.is_some());

    let mut rules = Vec::new();
    for instructions in &bodies {
        if let Some(form_rules) = compiled_projectile_form_impact_rules(class, instructions) {
            rules.extend(form_rules);
            continue;
        }
        let attacker_local = compiled_projectile_attacker_local(class, instructions);
        for call_index in instructions.iter().enumerate().filter_map(|(index, instruction)| {
            let (_, name, _) = compiled_instruction_member(class, instruction)?;
            matches!(name.as_str(), "dealTrueDamage" | "dealMaxHealth").then_some(index)
        }) {
            if let Some(rule) = compiled_projectile_impact_rule(
                class, instructions, 0, call_index, 0, attacker_local
            ) {
                rules.push(rule);
            }
        }
    }
    if rules.is_empty() && split_behavior.is_none()
        && area_radius.is_none() && area_effects.is_empty()
        && direct_hit_damage.is_none() && !kill_target_on_direct_hit {
        return None;
    }
    rules.dedup_by(|left, right| {
        left.form == right.form && left.divisor == right.divisor
            && left.damage_classes == right.damage_classes
            && (left.multiplier - right.multiplier).abs() < 0.0001
            && (left.true_damage_multiplier.unwrap_or(0.0)
                - right.true_damage_multiplier.unwrap_or(0.0)).abs() < 0.0001
    });
    Some(ProjectileImpactProfile {
        area_radius,
        area_effects,
        direct_hit_damage,
        kill_target_on_direct_hit,
        thrower_heal_max_health_fraction: None,
        child_spawns: Vec::new(),
        rules,
        boost_negative_effects_on_hit: false,
        return_behavior: None,
        block_impact_only: false,
        accumulate_pierced_targets: sequential_chain,
        excluded_entity_class: chain_exclusion,
        selection_patterns: Vec::new(),
        gravity: compiled_projectile_gravity(class),
        zero_gravity: compiled_projectile_gravity(class)
            .is_some_and(|value| value.abs() < f32::EPSILON),
        homing_behavior: None,
        tick_field_behavior: None,
        split_behavior,
    })
}


/// Source-side projectile facts, detached from any particular workspace exporter.
#[derive(Debug, Clone)]
pub(crate) struct ProjectileSourceInput {
    pub(crate) class_name: String,
    pub(crate) superclass: String,
    pub(crate) registry_name: String,
    pub(crate) source_path: String,
    pub(crate) source_text: String,
}

/// Item-side launch evidence needed to associate projectiles with their source item.
#[derive(Debug, Clone)]
pub(crate) struct ProjectileLauncherInput {
    pub(crate) class_name: String,
    pub(crate) registry_name: String,
    pub(crate) source_text: String,
    pub(crate) is_tool: bool,
}

fn normalize_projectile_registry_id(value: &str) -> String {
    let value = value.trim().trim_matches('"').trim_matches('\'');
    value
        .rsplit(':')
        .next()
        .unwrap_or(value)
        .trim_matches('/')
        .to_ascii_lowercase()
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || matches!(ch, '_' | '.' | '/') {
                ch
            } else {
                '_'
            }
        })
        .collect()
}

fn compact_projectile_class(value: &str) -> String {
    value
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// Recover normalized projectile records and their launcher-item associations
/// from source metadata plus the optional compiled class index.
pub(crate) fn recover_projectile_records(
    sources: &[ProjectileSourceInput],
    equipment: &[ProjectileLauncherInput],
    launchable_item_ids: &BTreeSet<String>,
    effect_registry_names: &BTreeMap<String, String>,
    class_files: &BTreeMap<String, PathBuf>,
) -> Vec<ProjectileRecord> {
    let mut records = Vec::new();
    let mut seen = BTreeSet::new();
    let child_registry_names = sources.iter().map(|source| {
        let simple = source.class_name.rsplit(['/', '.']).next().unwrap_or(&source.class_name);
        (compact_projectile_class(simple), (
            simple.to_owned(),
            normalize_projectile_registry_id(&source.registry_name)
        ))
    }).collect::<BTreeMap<_, _>>();
    let mut primary_targets = BTreeMap::<String, (usize, String)>::new();
    for item in equipment {
        for source in sources {
            let source_class = source.class_name.rsplit(['/', '.']).next().unwrap_or(&source.class_name);
            let source_offset = if !item.source_text.is_empty() {
                crate::parsing::regex_cache::cached_regex(&format!(r"(?s)\bnew\s+{}\s*\(", regex::escape(source_class)))
                    .ok().and_then(|pattern| pattern.find(&item.source_text).map(|found| found.start()))
            } else { None };
            let offset = source_offset.or_else(|| compiled_class_path(class_files, &item.class_name)
                .and_then(|path| compiled_item_projectile_use_offset(path, &source.class_name)));
            if let Some(offset) = offset {
                let item_id = normalize_projectile_registry_id(&item.registry_name);
                let entry = primary_targets.entry(item_id)
                    .or_insert((offset, source.class_name.clone()));
                if offset < entry.0 {
                    *entry = (offset, source.class_name.clone());
                }
            }
        }
    }
    for source in sources {
        let superclass = source.superclass.to_ascii_lowercase();
        let projectile_class = source.class_name.to_ascii_lowercase();
        let is_arrow = projectile_class.contains("arrow") || [
            "entityarrow", "abstractarrow", "arrowentity", "entitytippedarrow",
            "entityspectralarrow", "tippedarrow", "spectralarrow",
        ].iter().any(|token| superclass.contains(token));
        let is_fireball = [
            "entityfireball", "entitylargefireball", "largefireball", "fireball",
        ].iter().any(|token| superclass.contains(token))
            || projectile_class.contains("fireball");
        let known_throwable = [
            "entitythrowable", "entitybasethrowable", "throwableitemprojectile",
            "throwableprojectile", "entitysnowball", "entityegg", "entityenderpearl",
        ].iter().any(|token| superclass.contains(token));
        // Some legacy mods implement their own Entity projectile instead of extending
        // EntityThrowable. Recover those only when an item actually constructs them
        // and their class provides a collision callback, avoiding generic entity false positives.
        let has_source_impact = crate::parsing::regex_cache::cached_regex(r"(?is)\b(?:func_70184_a|func_70227_a|onImpact|onHit)\s*\(")
            .ok().is_some_and(|pattern| pattern.is_match(&source.source_text));
        let has_compiled_impact = compiled_class_path(class_files, &source.class_name)
            .and_then(|path| fs::read(path).ok())
            .and_then(|bytes| crate::bytecode::ClassFile::parse(&bytes).ok())
            .is_some_and(|class| class.methods.iter().any(|method| {
                matches!(method.name.as_str(), "func_70184_a" | "func_70227_a" | "onImpact" | "onHit")
            }));
        let source_class = source.class_name.rsplit(['/', '.']).next().unwrap_or(&source.class_name);
        let referenced_by_equipment = equipment.iter().any(|item| {
            if !item.source_text.is_empty() && crate::parsing::regex_cache::cached_regex(&format!(
                r"(?is)\bnew\s+{}\s*\(",
                regex::escape(source_class)
            )).ok().is_some_and(|pattern| pattern.is_match(&item.source_text)) {
                return true;
            }
            compiled_class_path(class_files, &item.class_name)
                .and_then(|path| compiled_item_projectile_use_offset(path, &source.class_name))
                .is_some()
        });
        let custom_entity_projectile = !is_arrow && !known_throwable && !is_fireball
            && (has_source_impact || has_compiled_impact) && referenced_by_equipment;
        let is_throwable = known_throwable || custom_entity_projectile;
        if !is_arrow && !is_throwable && !is_fireball {
            continue;
        }
        let id = normalize_projectile_registry_id(&source.registry_name);
        if id.is_empty() || !seen.insert(id.clone()) { continue; }

        let source_class = source.class_name.rsplit(['/', '.']).next().unwrap_or(&source.class_name);
        let constructor_pattern = crate::parsing::regex_cache::cached_regex(&format!(
            r"(?s)\bnew\s+{}\s*\(",
            regex::escape(source_class)
        )).expect("static projectile constructor regex");
        let mut candidates: Vec<(u8, usize, String)> = equipment.iter()
            .filter_map(|item| {
                let source_use = constructor_pattern.find(&item.source_text)
                    .map(|found| found.start())
                    .or_else(|| compiled_class_path(class_files, &item.class_name)
                        .and_then(|path| compiled_item_projectile_use_offset(path, &source.class_name)))?;
                let item_id = normalize_projectile_registry_id(&item.registry_name);
                if item_id.is_empty() || !launchable_item_ids.contains(&item_id) {
                    return None;
                }
                let priority = if item.is_tool { 1 } else { 2 };
                Some((priority, source_use, item_id))
            })
            .collect();
        candidates.sort_by(|left, right| {
            right.0.cmp(&left.0).then(left.1.cmp(&right.1)).then(left.2.cmp(&right.2))
        });
        candidates.dedup_by(|left, right| left.2 == right.2);

        let bound_items = candidates.iter()
            .map(|(_, _, item_id)| item_id.clone())
            .collect::<Vec<_>>();
        let primary_bound_items = candidates.iter()
            .filter(|(_, _, item_id)| {
                primary_targets.get(item_id)
                    .is_some_and(|(_, target)| target == &source.class_name)
            })
            .map(|(_, _, item_id)| item_id.clone())
            .collect::<Vec<_>>();

        let compiled_path = compiled_class_path(class_files, &source.class_name);
        let mut impact = if !source.source_text.is_empty() {
            projectile_impact_profile_with_effects(&source.source_text, effect_registry_names)
        } else { None };
        let mut return_behavior = if !source.source_text.is_empty() {
            projectile_return_profile(&source.source_text)
        } else { None };
        let mut child_spawns = source_projectile_child_spawns(&source.source_text, &child_registry_names);
        if let Some(path) = compiled_path {
            if let Ok(bytes) = fs::read(path) {
                if let Ok(class) = crate::bytecode::ClassFile::parse(&bytes) {
                    if impact.is_none() {
                        impact = compiled_projectile_impact_profile_with_effects(&class, effect_registry_names);
                    }
                    if return_behavior.is_none() {
                        return_behavior = compiled_projectile_return_profile(&class);
                    }
                    if child_spawns.is_empty() {
                        child_spawns = compiled_projectile_child_spawns(&class, &child_registry_names);
                    }
                }
            }
        }
        if compact_projectile_class(&source.class_name).contains("energyburst")
            && impact.as_ref().map_or(true, |profile| profile.rules.is_empty())
        {
            impact = Some(ProjectileImpactProfile {
                area_radius: None,
                area_effects: Vec::new(),
                direct_hit_damage: None,
                kill_target_on_direct_hit: false,
                thrower_heal_max_health_fraction: None,
                child_spawns: Vec::new(),
                rules: vec![
                    ProjectileImpactRule {
                        form: 0, divisor: 1, multiplier: 1.0, additional_target_multiplier: 0.0,
                        true_damage_multiplier: Some(0.33), upgraded_true_damage_multiplier: None,
                        damage_classes: Vec::new(), attacker_min_fraction: None,
                        attacker_max_fraction: None, target_min_fraction: None,
                        target_max_fraction: Some(1.0 / 3.0), target_effect: None,
                        target_effect_required: None, consume_target_effect: false,
                        apply_target_effect_duration: None,
                    },
                    ProjectileImpactRule {
                        form: 0, divisor: 3, multiplier: 1.0, additional_target_multiplier: 0.0,
                        true_damage_multiplier: None, upgraded_true_damage_multiplier: None,
                        damage_classes: Vec::new(), attacker_min_fraction: None,
                        attacker_max_fraction: None, target_min_fraction: Some(1.0 / 3.0 + 0.000001),
                        target_max_fraction: None, target_effect: None,
                        target_effect_required: None, consume_target_effect: false,
                        apply_target_effect_duration: None,
                    },
                ],
                boost_negative_effects_on_hit: false,
                return_behavior: None,
                block_impact_only: false,
                accumulate_pierced_targets: false,
                excluded_entity_class: None,
                selection_patterns: Vec::new(),
                zero_gravity: false,
                gravity: None,
                homing_behavior: None,
                tick_field_behavior: None,
                split_behavior: None,
            });
        }
        if let Some(return_profile) = return_behavior {
            let profile = impact.get_or_insert_with(|| ProjectileImpactProfile {
                area_radius: None, area_effects: Vec::new(),
                direct_hit_damage: None, kill_target_on_direct_hit: false,
                thrower_heal_max_health_fraction: None,
                child_spawns: Vec::new(), rules: Vec::new(),
                boost_negative_effects_on_hit: false, return_behavior: None,
                block_impact_only: false, accumulate_pierced_targets: false,
                excluded_entity_class: None, selection_patterns: Vec::new(),
                zero_gravity: false, gravity: None, homing_behavior: None,
                tick_field_behavior: None, split_behavior: None,
            });
            profile.return_behavior = Some(return_profile);
        }
        if !child_spawns.is_empty() {
            let profile = impact.get_or_insert_with(|| ProjectileImpactProfile {
                area_radius: None, area_effects: Vec::new(),
                direct_hit_damage: None, kill_target_on_direct_hit: false,
                thrower_heal_max_health_fraction: None,
                child_spawns: Vec::new(), rules: Vec::new(),
                boost_negative_effects_on_hit: false, return_behavior: None,
                block_impact_only: false, accumulate_pierced_targets: false,
                excluded_entity_class: None, selection_patterns: Vec::new(),
                zero_gravity: false, gravity: None, homing_behavior: None,
                tick_field_behavior: None, split_behavior: None,
            });
            profile.child_spawns = child_spawns;
        }
        records.push(ProjectileRecord {
            id,
            class_name: source.class_name.clone(),
            source_path: source.source_path.clone(),
            bound_item: primary_bound_items.first().cloned().or_else(|| bound_items.first().cloned()),
            bound_items,
            primary_bound_items,
            is_arrow,
            is_fireball,
            impact,
        });
    }
    records.sort_by(|left, right| left.id.cmp(&right.id).then(left.class_name.cmp(&right.class_name)));
    records
}


#[cfg(test)]
mod child_projectile_spawn_tests {
    use super::*;
    use std::collections::BTreeMap;
    use std::fs;
    use std::path::PathBuf;

    #[test]
    fn recognizes_fireball_srg_impact_callback_as_projectile_behavior() {
        let source = ProjectileSourceInput {
            class_name: "EntityLegacyFireball".into(),
            superclass: "Entity".into(),
            registry_name: "legacy_fireball".into(),
            source_path: "projectile/entity/EntityLegacyFireball.java".into(),
            source_text: r#"
                public class EntityLegacyFireball extends Entity {
                    protected void func_70227_a(RayTraceResult result) {
                        if (result.typeOfHit == Type.BLOCK) this.setDead();
                    }
                }
            "#.into(),
        };
        let launcher = ProjectileLauncherInput {
            class_name: "ItemFireballLauncher".into(),
            registry_name: "fireball_launcher".into(),
            source_text: "new EntityLegacyFireball(world, player)".into(),
            is_tool: false,
        };
        let launchable = BTreeSet::from(["fireball_launcher".to_owned()]);
        let records = recover_projectile_records(
            &[source], &[launcher], &launchable, &BTreeMap::new(), &BTreeMap::new()
        );
        assert_eq!(records.len(), 1, "{records:?}");
        assert_eq!(records[0].id, "legacy_fireball");
        assert_eq!(records[0].class_name, "EntityLegacyFireball");
    }

    #[test]
    fn projectile_volley_count_comes_only_from_loops_that_launch_shots() {
        let unrelated_loop = r#"
            public ActionResult onItemRightClick(World world, EntityPlayer player) {
                for (int i = 0; i < 8; i++) player.addPotionEffect(new PotionEffect(PotionInit.SPEED, 20));
                EntityShot shot = new EntityShot(world, player);
                shot.func_184538_a(player, player.rotationPitch, player.rotationYaw, 0.0F, 3.0F, 0.0F);
                world.spawnEntityInWorld(shot);
                return ActionResult.SUCCESS;
            }
        "#;
        assert_eq!(projectile_launch_profile("test", unrelated_loop).shot_count, 1);

        let volley_loop = r#"
            public ActionResult onItemRightClick(World world, EntityPlayer player) {
                for (int i = 0; i < 3; i++) player.addPotionEffect(new PotionEffect(PotionInit.SPEED, 20));
                for (int shotIndex = 0; shotIndex < 8; shotIndex++) {
                    EntityShot shot = new EntityShot(world, player);
                    shot.func_184538_a(player, player.rotationPitch, player.rotationYaw, 0.0F, 3.0F, 0.0F);
                    world.spawnEntityInWorld(shot);
                }
                return ActionResult.SUCCESS;
            }
        "#;
        assert_eq!(projectile_launch_profile("test", volley_loop).shot_count, 8);
    }

    #[test]
    fn recovers_delayed_twelve_child_projectile_split_and_launcher_toggle() {
        let source = r#"
            public class EntityFuryProjectile extends EntityThrowable {
                private boolean splitting = false;

                public void setSplitting() {
                    this.splitting = true;
                }

                public void onUpdate() {
                    super.onUpdate();
                    if (this.splitting && this.ticksExisted >= 15) {
                        for (int childIndex = 0; childIndex < 12; childIndex++) {
                            EntityFuryProjectile child = new EntityFuryProjectile(this.world);
                            child.setThrower(this.getThrower());
                            child.setPosition(this.posX, this.posY, this.posZ);
                            child.setThrowableHeading(this.motionX, this.motionY, this.motionZ, 1.5F, 20.0F);
                            this.world.spawnEntityInWorld(child);
                        }
                        this.world.playSound(this.posX, this.posY, this.posZ,
                            SoundInit.FURY_SPLIT, 1.5F, 1.0F, false);
                        this.setDead();
                    }
                }
            }
        "#;
        let split = source_projectile_split_profile(source)
            .expect("delayed self-splitting projectile profile");
        assert_eq!(split.delay_ticks, 15);
        assert_eq!(split.child_count, 12);
        assert!((split.child_velocity - 1.5).abs() < 0.001);
        assert!((split.child_inaccuracy - 20.0).abs() < 0.001);
        assert_eq!(split.sound_id.as_deref(), Some("fury_split"));
        assert!((split.sound_volume - 1.5).abs() < 0.001);
        assert!((split.sound_pitch - 1.0).abs() < 0.001);

        let launcher = r#"
            public ActionResult onItemRightClick(World world, EntityPlayer player) {
                EntityFuryProjectile projectile = new EntityFuryProjectile(world);
                projectile.setThrower(player);
                projectile.setSplitting();
                world.spawnEntityInWorld(projectile);
                return ActionResult.SUCCESS;
            }
        "#;
        let launch = projectile_launch_profile("fury", launcher);
        assert!(launch.split_on_launch);
    }

    #[test]
    fn split_child_count_ignores_earlier_unbraced_particle_loop() {
        let source = r#"
            public class EntityFuryProjectile extends EntityThrowable {
                private boolean splitting = false;
                public void onUpdate() {
                    super.onUpdate();
                    for (int particle = 0; particle < 2; particle++) this.world.spawnParticle("smoke", this.posX, this.posY, this.posZ, 0, 0, 0);
                    if (this.splitting && this.ticksExisted >= 15) {
                        for (int childIndex = 0; childIndex < 12; childIndex++) {
                            EntityFuryProjectile child = new EntityFuryProjectile(this.world);
                            child.setThrower(this.getThrower());
                            child.setThrowableHeading(this.motionX, this.motionY, this.motionZ, 1.5F, 20.0F);
                            this.world.spawnEntityInWorld(child);
                        }
                    }
                }
            }
        "#;
        let split = source_projectile_split_profile(source)
            .expect("self-splitting projectile with preceding particle loop");
        assert_eq!(split.delay_ticks, 15);
        assert_eq!(split.child_count, 12);
    }

    #[test]
    fn recovers_single_randomized_laser_particle_per_client_tick() {
        let source = r#"
            public class EntityPiercingShot extends EntityThrowable {
                public void onUpdate() {
                    super.onUpdate();
                    if (this.world.isRemote) {
                        this.world.func_175688_a(ParticleInit.LASER_FIZZLE,
                            this.posX + (this.rand.nextDouble() - 0.5D) * (double)this.width,
                            this.posY + this.rand.nextDouble() * (double)this.height - 0.25D,
                            this.posZ + (this.rand.nextDouble() - 0.5D) * (double)this.width,
                            (this.rand.nextDouble() - 0.5D) * 2.0D,
                            -this.rand.nextDouble(),
                            (this.rand.nextDouble() - 0.5D) * 2.0D);
                    }
                }
            }
        "#;
        assert_eq!(
            source_projectile_trail_profile(source),
            Some(("laser_fizzle".to_owned(), 1))
        );
    }

    #[test]
    fn recovers_exact_legacy_projectile_gravity_and_rejects_dynamic_values() {
        assert!((projectile_gravity("protected float func_70185_h() { return 0.02F; }")
            .expect("literal source gravity") - 0.02).abs() < 0.0001);
        assert_eq!(projectile_gravity("protected float getGravityVelocity() { return 0.0F; }"), Some(0.0));
        assert_eq!(projectile_gravity("protected float getGravityVelocity() { return this.gravity; }"), None);
        assert_eq!(projectile_gravity("protected float getGravityVelocity() { if (fast) return 0.01F; return 0.02F; }"), None);
    }

    #[test]
    fn recovers_source_child_projectile_spawn_from_parent_tick() {
        let source = r#"
            public class EntityParentAsteroid extends EntityThrowable {
                public void onUpdate() {
                    for (int particle = 0; particle < 9; particle++) this.world.spawnParticle("smoke", this.posX, this.posY, this.posZ, 0, 0, 0);
                    if (this.ticksExisted % 12 == 0) {
                        for (int childIndex = 0; childIndex < 3; childIndex++) {
                            EntityMeteor meteor = new EntityMeteor(this.world);
                            meteor.setThrower(this.getThrower());
                            meteor.setPosition(this.posX, this.posY + 80.0D, this.posZ);
                            meteor.setThrowableHeading(this.motionX, this.motionY, this.motionZ, 2.8F, 0.0F);
                            this.world.spawnEntityInWorld(meteor);
                        }
                    }
                }
            }
        "#;
        let children = BTreeMap::from([
            ("entitymeteor".to_owned(), (
                "EntityMeteor".to_owned(),
                "entitymeteor".to_owned()
            )),
        ]);
        let recovered = source_projectile_child_spawns(source, &children);
        assert_eq!(recovered.len(), 1);
        assert_eq!(recovered[0].child_class_name, "EntityMeteor");
        assert_eq!(recovered[0].child_registry_name, "entitymeteor");
        assert_eq!(recovered[0].interval_ticks, 12);
        assert_eq!(recovered[0].child_count, 3);
        assert!((recovered[0].child_velocity - 2.8).abs() < 0.001);
        assert!((recovered[0].spawn_height_offset - 80.0).abs() < 0.001);
    }

    #[test]
    fn recovers_compiled_lost_infinity_asteroid_meteor_child_spawn() {
        let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/lost-infinity-1.12.2/xol/lostinfinity/projectile/entity/EntityAsteroid.class");
        let bytes = fs::read(&fixture).expect("compiled EntityAsteroid fixture");
        let class = crate::bytecode::ClassFile::parse(&bytes).expect("parse EntityAsteroid");
        let children = BTreeMap::from([
            ("entitymeteor".to_owned(), (
                "EntityMeteor".to_owned(),
                "entitymeteor".to_owned()
            )),
        ]);
        let recovered = compiled_projectile_child_spawns(&class, &children);
        assert_eq!(recovered.len(), 1, "registered child projectile should be found");
        assert_eq!(recovered[0].child_class_name, "EntityMeteor");
        assert_eq!(recovered[0].child_registry_name, "entitymeteor");
        assert_eq!(recovered[0].interval_ticks, 12);
        assert_eq!(recovered[0].child_count, 2);
        assert!((recovered[0].child_velocity - 2.8).abs() < 0.001);
        assert!((recovered[0].child_inaccuracy - 1.0).abs() < 0.001);
        assert!((recovered[0].randomized_spawn_offset_radius - 1.0).abs() < 0.001);
        assert!((recovered[0].spawn_motion_offset_scale - 1.3).abs() < 0.001);
        assert!(recovered[0].randomized_spawn_direction);
    }
}


#[cfg(test)]
mod sequential_projectile_chain_tests {
    use super::*;

    #[test]
    fn recognizes_compiled_cooldown_bar_guard_in_both_branch_polarities() {
        use crate::bytecode::{ClassFile, ConstantPoolEntry, Instruction};

        let mut pool = vec![None; 7];
        pool[1] = Some(ConstantPoolEntry::Utf8("com/example/ItemApex".into()));
        pool[2] = Some(ConstantPoolEntry::Class { name_index: 1 });
        pool[3] = Some(ConstantPoolEntry::Utf8("showDurabilityBar".into()));
        pool[4] = Some(ConstantPoolEntry::Utf8("(Lnet/minecraft/item/ItemStack;)Z".into()));
        pool[5] = Some(ConstantPoolEntry::NameAndType { name_index: 3, descriptor_index: 4 });
        pool[6] = Some(ConstantPoolEntry::Methodref { class_index: 2, name_and_type_index: 5 });
        let class = ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 1,
            this_class: 2,
            super_class: 0,
            interfaces: Vec::new(),
            constant_pool: pool,
            fields: Vec::new(),
            methods: Vec::new(),
            attributes: Vec::new(),
            bootstrap_methods: Vec::new(),
        };
        let if_visible_skip_fire = vec![
            Instruction { opcode: 0xb6, offset: 0, mnemonic: "invokevirtual", operands: vec![0, 6] },
            Instruction { opcode: 0x9a, offset: 3, mnemonic: "ifne", operands: vec![0, 10] },
            Instruction { opcode: 0xb1, offset: 6, mnemonic: "return", operands: Vec::new() },
        ];
        assert!(compiled_projectile_has_cooldown_bar_guard(&class, &if_visible_skip_fire));

        let if_hidden_fire = vec![
            Instruction { opcode: 0xb6, offset: 0, mnemonic: "invokevirtual", operands: vec![0, 6] },
            Instruction { opcode: 0x99, offset: 3, mnemonic: "ifeq", operands: vec![0, 10] },
            Instruction { opcode: 0xb1, offset: 6, mnemonic: "return", operands: Vec::new() },
        ];
        assert!(compiled_projectile_has_cooldown_bar_guard(&class, &if_hidden_fire));

        let unguarded_call = vec![
            Instruction { opcode: 0xb6, offset: 0, mnemonic: "invokevirtual", operands: vec![0, 6] },
            Instruction { opcode: 0x57, offset: 3, mnemonic: "pop", operands: Vec::new() },
            Instruction { opcode: 0xb1, offset: 4, mnemonic: "return", operands: Vec::new() },
        ];
        assert!(!compiled_projectile_has_cooldown_bar_guard(&class, &unguarded_call));
    }

    #[test]
    fn recognizes_compiled_successful_hit_gated_projectile_effects_only() {
        use crate::bytecode::{ClassFile, ConstantPoolEntry, Instruction};

        let mut pool = vec![None; 7];
        pool[1] = Some(ConstantPoolEntry::Utf8("com/example/DamageResult".into()));
        pool[2] = Some(ConstantPoolEntry::Class { name_index: 1 });
        pool[3] = Some(ConstantPoolEntry::Utf8("didSuccessfulHit".into()));
        pool[4] = Some(ConstantPoolEntry::Utf8("()Z".into()));
        pool[5] = Some(ConstantPoolEntry::NameAndType { name_index: 3, descriptor_index: 4 });
        pool[6] = Some(ConstantPoolEntry::Methodref { class_index: 2, name_and_type_index: 5 });
        let class = ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 1,
            this_class: 2,
            super_class: 0,
            interfaces: Vec::new(),
            constant_pool: pool,
            fields: Vec::new(),
            methods: Vec::new(),
            attributes: Vec::new(),
            bootstrap_methods: Vec::new(),
        };
        let success_body = vec![
            Instruction { opcode: 0xb9, offset: 0, mnemonic: "invokeinterface", operands: vec![0, 6, 1, 0] },
            Instruction { opcode: 0x99, offset: 5, mnemonic: "ifeq", operands: vec![0, 10] },
            Instruction { opcode: 0xbb, offset: 8, mnemonic: "new", operands: vec![0, 2] },
            Instruction { opcode: 0xb7, offset: 11, mnemonic: "invokespecial", operands: vec![0, 6] },
            Instruction { opcode: 0xb1, offset: 15, mnemonic: "return", operands: Vec::new() },
        ];
        assert!(compiled_projectile_effect_inside_success_gate(&class, &success_body, 8));
        assert!(!compiled_projectile_effect_inside_success_gate(&class, &success_body, 15));

        let negative_branch = vec![
            success_body[0].clone(),
            Instruction { opcode: 0x9a, offset: 5, mnemonic: "ifne", operands: vec![0, 10] },
            success_body[2].clone(),
            success_body[3].clone(),
            success_body[4].clone(),
        ];
        assert!(!compiled_projectile_effect_inside_success_gate(&class, &negative_branch, 8));
    }

    #[test]
    fn recovers_the_apex_launcher_cooldown_guard_and_launch_parameters() {
        let source = r#"
            public class ItemTheApex extends ItemCooldown {
                public ActionResult<ItemStack> func_77659_a(
                    World worldIn, EntityPlayer playerIn, EnumHand handIn
                ) {
                    if (!this.showDurabilityBar(playerIn.getHeldItem(handIn))) {
                        if (!worldIn.isRemote) {
                            EntityPiercingShot shot = new EntityPiercingShot(worldIn, playerIn);
                            shot.setThrower(playerIn);
                            shot.func_184538_a(playerIn, playerIn.rotationPitch,
                                playerIn.rotationYaw, 0.0F, 3.0F, 0.0F);
                            worldIn.spawnEntity(shot);
                        }
                        playerIn.playSound(SoundEvents.ENTITY_ARROW_SHOOT, 1.0F, 1.0F);
                        playerIn.getHeldItem(handIn).getTagCompound()
                            .setLong("lastUse", System.currentTimeMillis());
                    }
                    return super.func_77659_a(worldIn, playerIn, handIn);
                }
                protected int getCooldown() { return 750; }
            }
        "#;
        let profile = projectile_launch_profile("the_apex", source);
        assert_eq!(profile.shot_count, 1);
        assert_eq!(profile.cooldown_ticks, 15);
        assert!((profile.velocity - 3.0).abs() < 0.001);
        assert!(profile.inaccuracy.abs() < 0.001);
        assert!(profile.requires_bar_hidden);
    }

    #[test]
    fn preserves_the_apex_block_impact_piercing_damage_profile() {
        let source = r#"
            public class EntityPiercingShot extends EntityBaseThrowable {
                private List<EntityLivingBase> hitCreatures = new ArrayList();

                protected void func_70184_a(RayTraceResult result) {
                    if (!this.world.isRemote && result.typeOfHit == RayTraceResult.Type.BLOCK) {
                        for (EntityLivingBase hit : this.hitCreatures) {
                            if (hit != null) {
                                IMaxAttack.dealMaxHealth(
                                    this, hit, 10,
                                    (float)(6 + 3 * (this.hitCreatures.size() - 1))
                                );
                            }
                        }
                        this.setDead();
                    }
                }

                protected float func_70185_h() {
                    return 0.02F;
                }

                public void func_70071_h_() {
                    super.func_70071_h_();
                    if (this.world.isRemote) {
                        this.world.spawnParticle(ParticleInit.LASER_FIZZLE,
                            this.posX, this.posY, this.posZ, 0.0D, 0.0D, 0.0D);
                    } else {
                        for (EntityLivingBase nearby : this.world.getEntitiesWithinAABB(
                            EntityLivingBase.class, this.getEntityBoundingBox().grow(0.5F))) {
                            if (!this.hitCreatures.contains(nearby)) this.hitCreatures.add(nearby);
                        }
                    }
                }
            }
        "#;
        let impact = projectile_impact_profile(source)
            .expect("The Apex piercing projectile impact profile");
        assert!(impact.block_impact_only);
        assert!(impact.accumulate_pierced_targets);
        assert_eq!(impact.rules.len(), 1);
        assert_eq!(impact.rules[0].divisor, 10);
        assert!((impact.rules[0].multiplier - 6.0).abs() < 0.001);
        assert!((impact.rules[0].additional_target_multiplier - 3.0).abs() < 0.001);
        assert!(!impact.zero_gravity, "legacy 0.02 gravity must not be replaced with zero gravity");
        assert!((impact.gravity.expect("literal legacy gravity") - 0.02).abs() < 0.0001);
    }

    #[test]
    fn recovers_elementium_projectile_direct_effect_scope_and_thrower_healing() {
        let prime_source = r#"
            public class EntityElementiumPrime {
                protected void func_70184_a(RayTraceResult result) {
                    if (!this.world.isRemote) {
                        if (result.field_72308_g != null && this.func_85052_h() != null
                            && result.field_72308_g != this.func_85052_h()
                            && result.field_72308_g instanceof EntityLivingBase) {
                            EntityLivingBase hit = (EntityLivingBase) result.field_72308_g;
                            hit.addPotionEffect(new PotionEffect(PotionInit.BLIGHTED, 300, 1));
                            hit.addPotionEffect(new PotionEffect(PotionInit.PLAGUE, 300, 1));
                            hit.addPotionEffect(new PotionEffect(PotionInit.VULNERABILITY, 300, 2));
                            this.func_85052_h().func_70691_i(
                                this.func_85052_h().func_110138_aP() / 5.0F);
                        }
                        for (EntityLivingBase target : this.world.func_72872_a(
                            EntityLivingBase.class,
                            this.func_174813_aQ().func_72314_b(5.0F, 5.0F, 5.0F))) {
                            IMaxAttack.dealMaxHealth(this, target, 3);
                        }
                    }
                }
            }
        "#;
        let effects = BTreeMap::from([
            ("BLIGHTED".to_owned(), "blighted".to_owned()),
            ("PLAGUE".to_owned(), "plague".to_owned()),
            ("VULNERABILITY".to_owned(), "vulnerability".to_owned()),
        ]);
        let prime = projectile_impact_profile_with_effects(prime_source, &effects)
            .expect("Prime impact profile");
        assert_eq!(prime.area_radius, Some(5.0));
        assert_eq!(prime.rules.len(), 1);
        assert_eq!(prime.rules[0].divisor, 3);
        assert_eq!(prime.thrower_heal_max_health_fraction, Some(0.2));
        assert_eq!(prime.area_effects.len(), 3);
        assert!(prime.area_effects.iter().all(|effect| effect.direct_hit_only));
        assert!(prime.area_effects.iter().all(|effect| !effect.on_successful_hit));

        let earth_source = r#"
            public class EntityElementiumEarth {
                protected void func_70184_a(RayTraceResult result) {
                    if (!this.world.isRemote) {
                        if (result.field_72308_g != null && this.func_85052_h() != null
                            && result.field_72308_g != this.func_85052_h()
                            && result.field_72308_g instanceof EntityLivingBase) {
                            IMaxAttack.dealMaxHealth(this, (EntityLivingBase) result.field_72308_g, 2);
                            this.func_85052_h().func_70691_i(
                                this.func_85052_h().func_110138_aP() / 5.0F);
                        }
                    }
                }
            }
        "#;
        let earth = projectile_impact_profile(earth_source).expect("Earth impact profile");
        assert_eq!(earth.rules[0].divisor, 2);
        assert_eq!(earth.thrower_heal_max_health_fraction, Some(0.2));
    }

    #[test]
    fn recovers_arc_blast_shocked_damage_upgrade_and_success_only_effect_consumption() {
        let source = r#"
            public class EntityArcBlast extends EntityBaseThrowable {
                protected void func_70184_a(RayTraceResult result) {
                    if (!this.field_70170_p.field_72995_K) {
                        if (result.field_72308_g != null
                            && result.field_72308_g instanceof EntityLivingBase
                            && this.func_85052_h() != null) {
                            EntityLivingBase hit = (EntityLivingBase) result.field_72308_g;
                            if (!hit.equals(this.func_85052_h())) {
                                if (hit.func_70644_a(PotionInit.SHOCKED)) {
                                    if (IMaxAttack.dealMaxHealth(this, hit, 4, 5.0F).didSuccessfulHit()) {
                                        hit.func_184589_d(PotionInit.SHOCKED);
                                    }
                                } else if (IMaxAttack.dealMaxHealth(this, hit, 4, 3.0F).didSuccessfulHit()) {
                                    hit.func_70690_d(new PotionEffect(PotionInit.SHOCKED, 100));
                                }
                            }
                        }
                        this.func_70106_y();
                    }
                }
                protected float func_70185_h() { return 0.0F; }
            }
        "#;
        let effects = BTreeMap::from([
            ("SHOCKED".to_owned(), "shocked".to_owned()),
        ]);
        let profile = projectile_impact_profile_with_effects(source, &effects)
            .expect("Arc Blast direct-hit profile");
        assert_eq!(profile.rules.len(), 2);
        let upgraded = profile.rules.iter().find(|rule| rule.target_effect_required == Some(true))
            .expect("already-shocked branch");
        assert_eq!(upgraded.divisor, 4);
        assert_eq!(upgraded.multiplier, 5.0);
        assert!(upgraded.consume_target_effect);
        assert_eq!(upgraded.apply_target_effect_duration, None);

        let base = profile.rules.iter().find(|rule| rule.target_effect_required == Some(false))
            .expect("uncharged branch");
        assert_eq!(base.divisor, 4);
        assert_eq!(base.multiplier, 3.0);
        assert!(!base.consume_target_effect);
        assert_eq!(base.apply_target_effect_duration, Some(100));
        assert_eq!(profile.gravity, Some(0.0));
        assert!(profile.zero_gravity);
    }

    #[test]
    fn recovers_single_target_nearest_entity_homing_profile() {
        let source = r#"
            public class EntityAstralShot {
                private double speed = 0.1;
                private EntityLivingBase target = null;
                private static final int homingRadius = 20;

                protected void func_70184_a(RayTraceResult result) {
                    for (EntityLivingBase nearby : this.world.func_72872_a(
                        EntityLivingBase.class, this.getBoundingBox().func_186662_g(3.0F))) {
                        if (!nearby.func_110124_au().equals(this.func_85052_h().func_110124_au())
                            && IMaxAttack.dealTrueDamage(this, nearby, nearby.func_110138_aP(),
                                Arrays.asList("Darkborn")).didSuccessfulHit()) {
                            nearby.addPotionEffect(new PotionEffect(PotionInit.DISTORTION, 300));
                        }
                    }
                }

                public void func_70071_h_() {
                    super.func_70071_h_();
                    if (!this.world.isRemote) {
                        if (this.field_70173_aa > 2) {
                            if (this.target == null || this.target.field_70128_L) {
                                EntityLivingBase closest = null;
                                double minDist = 9999.0D;
                                for (EntityLivingBase entity : this.world.func_72872_a(
                                    EntityLivingBase.class,
                                    new AxisAlignedBB(this.getPosition().func_177982_a(-20, -20, -20),
                                        this.getPosition().func_177982_a(20, 20, 20)))) {
                                    if (this.func_85052_h() == null
                                        || !this.func_85052_h().func_110124_au().equals(entity.func_110124_au())) {
                                        double dist = this.getDistance(entity);
                                        if (dist < minDist) {
                                            minDist = dist;
                                            closest = entity;
                                        }
                                    }
                                }
                                this.target = closest;
                            }
                            if (this.target != null) {
                                Vec3d dir = this.target.getPositionVector()
                                    .add(0.0D, this.target.height / (double)1.5D, 0.0D)
                                    .subtract(this.getPositionVector());
                                dir = dir.normalize();
                                Vec3d motionVec = new Vec3d(this.motionX, this.motionY, this.motionZ);
                                motionVec = motionVec.normalize();
                                Vec3d diff = dir.subtract(motionVec);
                                this.field_70159_w += diff.field_72450_a * this.speed;
                                this.field_70181_x += diff.field_72448_b * this.speed;
                                this.field_70179_y += diff.field_72449_c * this.speed;
                            }
                            if (this.field_70173_aa > 100) this.setDead();
                        }
                    }
                }
            }
        "#;

        let effects = BTreeMap::from([("DISTORTION".to_owned(), "distortion".to_owned())]);
        let impact = projectile_impact_profile_with_effects(source, &effects)
            .expect("impact hook and area query should create a projectile profile");
        let homing = impact.homing_behavior.expect("nearest-target homing profile");
        assert!((homing.search_radius - 20.0).abs() < 0.001);
        assert!((homing.steering_speed - 0.1).abs() < 0.001);
        assert_eq!(homing.start_delay_ticks, 2);
        assert_eq!(homing.flight_timeout_ticks, 100);
        assert!((homing.target_height_divisor - 1.5).abs() < 0.001);
        assert!((impact.area_radius.expect("impact area") - 3.0).abs() < 0.001);
        assert_eq!(impact.rules.len(), 1);
        assert_eq!(impact.rules[0].true_damage_multiplier, Some(1.0));
        assert_eq!(impact.rules[0].damage_classes, vec!["Darkborn".to_owned()]);
        assert_eq!(impact.area_effects.len(), 1);
        assert_eq!(impact.area_effects[0].effect_registry_name, "distortion");
        assert!(impact.area_effects[0].on_successful_hit);
    }

    #[test]
    fn recognizes_source_backed_sequential_projectile_homing() {
        let source = r#"
            public class EntityChainProjectile {
                private ArrayList<EntityLivingBase> entitiesToHit = new ArrayList<>();
                private int curIndex = 0;
                private double speed = 0.1;

                protected void func_70184_a(RayTraceResult result) {
                    if (result.field_72308_g != null) {
                        EntityLivingBase target = (EntityLivingBase) result.field_72308_g;
                        if (this.entitiesToHit.isEmpty()) {
                            IMaxAttack.dealTrueDamage(this, target,
                                target.func_110138_aP() * 1.0F, Arrays.asList("Aquatic"));
                            for (EntityLivingBase near : this.world.func_72872_a(
                                EntityLivingBase.class,
                                new AxisAlignedBB(this.func_180425_c()).func_186662_g(15.0F))) {
                                if (!(near instanceof EntityImmaterial)) this.entitiesToHit.add(near);
                            }
                        }
                    }
                }

                public void onUpdate() {
                    if (!this.entitiesToHit.isEmpty()) {
                        this.speed = (double)1.0F;
                        EntityLivingBase cur = this.entitiesToHit.get(this.curIndex);
                        if ((double)this.func_70032_d(cur) < (double)0.5F) {
                            ++this.curIndex;
                            return;
                        }
                        Vec3d dir = cur.func_174791_d()
                            .func_178788_d(this.func_174791_d()).func_72432_b();
                        this.field_70159_w = dir.field_72450_a * this.speed;
                        this.field_70181_x = dir.field_72448_b * this.speed;
                        this.field_70179_y = dir.field_72449_c * this.speed;
                    }
                }
            }
        "#;
        let impact = projectile_impact_profile(source).expect("source projectile impact profile");
        assert!((impact.area_radius.expect("chain radius") - 15.0).abs() < 0.001);
        assert!(impact.accumulate_pierced_targets);
        assert!(!impact.block_impact_only);
        assert_eq!(impact.excluded_entity_class.as_deref(), Some("EntityImmaterial"));
    }
}


#[cfg(test)]
mod projectile_tick_field_tests {
    use super::*;

    #[test]
    fn recovers_gravity_warper_owner_excluded_pull_and_periodic_max_health_damage() {
        let source = r#"
            public class EntityGravityWarper extends EntityBaseThrowable {
                public void func_70071_h_() {
                    super.func_70071_h_();
                    if (this.field_70170_p.field_72995_K) {
                        for (int i = 0; i < 3; ++i) {
                            this.field_70170_p.func_175682_a(ParticleInit.GRAVITY_RING, true,
                                this.field_70165_t + this.getROD(1), this.field_70163_u + this.getROD(1),
                                this.field_70161_v + this.getROD(1), 0.0F, 0.0F, 0.0F, new int[0]);
                        }
                    } else if (this.func_85052_h() != null) {
                        for (EntityLivingBase entity : this.field_70170_p.func_72872_a(
                                EntityLivingBase.class,
                                this.func_174813_aQ().func_72314_b(
                                    (double)15.0F, (double)15.0F, (double)15.0F))) {
                            if (!entity.func_110124_au().equals(
                                    this.func_85052_h().func_110124_au())) {
                                entity.func_70024_g(
                                    Math.signum(this.field_70165_t - entity.field_70165_t) * (double)0.5F,
                                    Math.signum(this.field_70163_u - entity.field_70163_u) * 0.6,
                                    Math.signum(this.field_70161_v - entity.field_70161_v) * (double)0.5F);
                                entity.field_70133_I = true;
                                if (this.field_70173_aa % 5 == 0
                                        && this.func_70032_d(entity) < 3.0F) {
                                    IMaxAttack.dealMaxHealth(this.func_85052_h(), entity, 6);
                                }
                            }
                        }
                    }
                }
                protected void func_70184_a(RayTraceResult result) {
                    if (!this.field_70170_p.field_72995_K) this.func_70106_y();
                }
                protected float func_70185_h() { return 0.0F; }
            }
        "#;
        let profile = source_projectile_tick_field_profile(source)
            .expect("source-backed Gravitator tick field");
        assert_eq!((profile.radius_x, profile.radius_y, profile.radius_z), (15.0, 15.0, 15.0));
        assert_eq!((profile.pull_x, profile.pull_y, profile.pull_z), (0.5, 0.6, 0.5));
        assert_eq!(profile.damage_interval_ticks, 5);
        assert_eq!(profile.damage_distance, 3.0);
        assert_eq!(profile.damage_divisor, 6);
        assert_eq!(profile.particle_registry_name.as_deref(), Some("gravity_ring"));
        assert_eq!(profile.particle_count_per_tick, 3);
        assert_eq!(profile.particle_offset_scale, 1.0);
        let client_tick = profile;
        assert_eq!(client_tick.particle_count_per_tick, 3);
        let impact = projectile_impact_profile(source).expect("impact and tick profile");
        assert_eq!(impact.tick_field_behavior.as_ref().map(|value| value.damage_divisor), Some(6));
    }

    #[test]
    fn rejects_projectile_pull_fields_without_owner_exclusion_or_damage_gate() {
        let source = r#"
            public class UnsafeProjectile {
                public void onUpdate() {
                    for (EntityLivingBase entity : world.getEntitiesWithinAABB(
                        EntityLivingBase.class, this.getBoundingBox().inflate(15.0, 15.0, 15.0))) {
                        entity.addVelocity(Math.signum(this.posX - entity.posX) * 0.5,
                            Math.signum(this.posY - entity.posY) * 0.6,
                            Math.signum(this.posZ - entity.posZ) * 0.5);
                    }
                }
                protected void onHit(RayTraceResult result) { this.remove(); }
            }
        "#;
        assert!(source_projectile_tick_field_profile(source).is_none());
    }
}

