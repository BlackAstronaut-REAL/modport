//! NeoForge 1.21.1 registry and registration-file emitters.
//!
//! The port orchestrator supplies normalized feature plans; this module owns
//! generation of the target registry classes and registration wiring.

use super::*;
use crate::conversion::items::stack_size::recover_stack_limit_override;

/// Parse one mode switch whose direct branches each launch exactly one linked projectile
/// class. Loops with literal bounds preserve multi-shot variants such as Elementium Water.
fn source_mode_projectile_variants(
    item_id: &str,
    item_source: &str,
    linked: &[&ProjectileRecord],
) -> Option<(String, Vec<crate::source::forge::common::items::held_items::LegacyHeldProjectileVariant>)> {
    use crate::source::forge::common::items::held_items::LegacyHeldProjectileVariant;

    let source = crate::source::java::strip_java_comments(item_source);
    let switch_pattern = crate::parsing::regex_cache::cached_regex(r"(?is)\bswitch\s*\(").ok()?;
    let mode_pattern = crate::parsing::regex_cache::cached_regex(
        r#"(?is)(?:func_74762_e|getInteger|getInt)\s*\(\s*"([^"]+)"\s*\)"#
    ).ok()?;
    let case_pattern = crate::parsing::regex_cache::cached_regex(r"(?is)\bcase\s+(-?\d+)\s*:").ok()?;
    let mut selected = None;

    for switch_match in switch_pattern.find_iter(&source) {
        let expression_open = switch_match.end().checked_sub(1)?;
        let (expression, expression_end) =
            crate::source::java::extract_balanced(&source, expression_open, '(', ')').ok()?;
        let Some(mode_tag) = mode_pattern.captures(&expression)
            .and_then(|capture| capture.get(1)).map(|capture| capture.as_str().to_owned())
        else { continue; };
        let body_open = expression_end
            + source[expression_end..].find('{')?;
        let (switch_body, _) =
            crate::source::java::extract_balanced(&source, body_open, '{', '}').ok()?;
        let labels = case_pattern.captures_iter(&switch_body)
            .filter_map(|capture| {
                Some((
                    capture.get(0)?.start(),
                    capture.get(0)?.end(),
                    capture.get(1)?.as_str().parse::<i32>().ok()?,
                ))
            }).collect::<Vec<_>>();
        if labels.is_empty() { continue; }

        let mut variants = Vec::new();
        let mut used_ids = BTreeSet::new();
        let mut seen_modes = BTreeSet::new();
        let mut unsupported_branch = false;
        for (index, (_, label_end, mode_value)) in labels.iter().enumerate() {
            if !seen_modes.insert(*mode_value) {
                unsupported_branch = true;
                break;
            }
            let branch_end = labels.get(index + 1).map(|label| label.0)
                .unwrap_or(switch_body.len());
            let branch = &switch_body[*label_end..branch_end];
            let matched = linked.iter().filter(|projectile| {
                let simple = projectile.class_name.rsplit(['/', '.']).next()
                    .unwrap_or(&projectile.class_name);
                crate::parsing::regex_cache::cached_regex(&format!(
                    r"(?is)\bnew\s+{}\s*\(",
                    regex::escape(simple)
                )).is_ok_and(|pattern| pattern.is_match(branch))
            }).copied().collect::<Vec<_>>();
            if matched.is_empty() { continue; }
            if matched.len() != 1 || matched[0].is_fireball {
                unsupported_branch = true;
                break;
            }
            let projectile = matched[0];
            let simple = projectile.class_name.rsplit(['/', '.']).next()
                .unwrap_or(&projectile.class_name);
            let constructor = crate::parsing::regex_cache::cached_regex(&format!(
                r"(?is)\bnew\s+{}\s*\(",
                regex::escape(simple)
            )).ok()?;
            let constructor_count = constructor.find_iter(branch).count();
            if constructor_count == 0 { continue; }
            let variable = crate::parsing::regex_cache::cached_regex(&format!(
                r"(?is)\b([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*new\s+{}\s*\(",
                regex::escape(simple)
            )).ok()?.captures(branch)
                .and_then(|capture| capture.get(1)).map(|capture| capture.as_str().to_owned());
            let Some(variable) = variable else {
                unsupported_branch = true;
                break;
            };
            let shoot_pattern = crate::parsing::regex_cache::cached_regex(&format!(
                r"(?is)\b{}\s*\.\s*(?:func_184538_a|shootFromRotation)\s*\(",
                regex::escape(&variable)
            )).ok()?;
            let shoot_matches = shoot_pattern.find_iter(branch).collect::<Vec<_>>();
            if shoot_matches.len() != 1 {
                unsupported_branch = true;
                break;
            }
            let shoot_open = shoot_matches[0].end().checked_sub(1)?;
            let (arguments, _) =
                crate::source::java::extract_balanced(branch, shoot_open, '(', ')').ok()?;
            let args = crate::source::java::split_top_level(&arguments, ',');
            if args.len() < 6 {
                unsupported_branch = true;
                break;
            }
            let parse_float = |value: &str| {
                value.trim().trim_end_matches(|ch: char| {
                    matches!(ch, 'f' | 'F' | 'd' | 'D')
                }).parse::<f32>().ok()
                    .filter(|number| number.is_finite() && number.abs() <= 1024.0)
            };
            let Some(pitch_offset) = parse_float(&args[3]) else {
                unsupported_branch = true;
                break;
            };
            let Some(velocity) = parse_float(&args[4]) else {
                unsupported_branch = true;
                break;
            };
            let Some(inaccuracy) = parse_float(&args[5]) else {
                unsupported_branch = true;
                break;
            };

            let loop_pattern = crate::parsing::regex_cache::cached_regex(
                r"(?is)\bfor\s*\(\s*(?:int|var)\s+[A-Za-z_$][A-Za-z0-9_$]*\s*=\s*0\s*;\s*[A-Za-z_$][A-Za-z0-9_$]*\s*<\s*(\d+)"
            ).ok()?;
            let loops = loop_pattern.captures_iter(branch).collect::<Vec<_>>();
            let shot_count = if loops.len() == 1 {
                if constructor_count != 1 {
                    unsupported_branch = true;
                    break;
                }
                loops[0].get(1).and_then(|value| value.as_str().parse::<u32>().ok())
                    .filter(|count| (1..=128).contains(count))
            } else if loops.is_empty() {
                u32::try_from(constructor_count).ok().filter(|count| (1..=128).contains(count))
            } else {
                None
            };
            let Some(shot_count) = shot_count else {
                unsupported_branch = true;
                break;
            };

            if !used_ids.insert(projectile.id.clone()) {
                unsupported_branch = true;
                break;
            }
            let upgraded_pattern = crate::parsing::regex_cache::cached_regex(&format!(
                r"(?is)\b{}\s*\.\s*setUpgraded\s*\(",
                regex::escape(&variable)
            )).ok()?;
            let upgraded = upgraded_pattern.is_match(branch);
            variants.push(LegacyHeldProjectileVariant {
                mode_value: *mode_value,
                mode_operator: "==".to_owned(),
                upgraded,
                stack_integer_updates: source_stack_integer_updates(branch),
                projectile_registry_name: projectile.id.clone(),
                generated_projectile_class: super::projectile_emit::generated_projectile_class(projectile),
                shot_count,
                pitch_offset,
                velocity,
                inaccuracy,
                return_behavior: projectile.impact.as_ref()
                    .and_then(|impact| impact.return_behavior.as_ref())
                    .map(|returning| crate::source::forge::common::items::held_items::LegacyHeldProjectileReturn {
                        item_lock_tag: returning.item_lock_tag.clone(),
                        return_item_id: item_id.to_owned(),
                        return_distance: returning.return_distance,
                        initial_speed: returning.initial_speed,
                        maximum_speed: returning.maximum_speed,
                        speed_increment: returning.speed_increment,
                        flight_timeout_ticks: returning.flight_timeout_ticks,
                        essence_tag: returning.essence_tag.clone(),
                    }),
            });
        }
        if unsupported_branch || variants.is_empty() {
            continue;
        }
        let all_linked = linked.iter().map(|projectile| projectile.id.clone())
            .collect::<BTreeSet<_>>();
        if used_ids != all_linked {
            continue;
        }
        variants.sort_by_key(|variant| variant.mode_value);
        if selected.is_some() {
            return None;
        }
        selected = Some((mode_tag, variants));
    }
    selected
}

/// Preserve uniquely linked single launches, or recover an explicit integer-mode switch
/// when every linked projectile appears in exactly one literal case branch.
fn source_stack_integer_updates(source: &str) -> Vec<(String, i32)> {
    let Ok(pattern) = crate::parsing::regex_cache::cached_regex(
        r#"(?is)\b([A-Za-z_$][A-Za-z0-9_$]*)\s*(?:\.\s*(?:func_77978_p|getTagCompound|getOrCreateTag)\s*\(\s*\))?\s*\.\s*(?:func_74768_a|setInteger|putInt)\s*\(\s*"([^"]+)"\s*,\s*(-?\d+)\s*\)"#
    ) else { return Vec::new(); };
    let mut updates = Vec::new();
    for capture in pattern.captures_iter(source) {
        let owner = capture.get(1).map(|value| value.as_str()).unwrap_or("");
        if !owner.to_ascii_lowercase().contains("stack") { continue; }
        let Some(tag) = capture.get(2).map(|value| value.as_str().to_owned()) else { continue; };
        let Some(value) = capture.get(3).and_then(|value| value.as_str().parse::<i32>().ok()) else { continue; };
        if let Some(index) = updates.iter().position(|(existing, _)| existing == &tag) {
            updates[index].1 = value;
        } else {
            updates.push((tag, value));
        }
    }
    updates
}

fn source_projectile_variant(
    item_id: &str,
    projectile: &ProjectileRecord,
    source: &str,
    branch_source: &str,
    mode_value: i32,
    mode_operator: &str,
) -> Option<crate::source::forge::common::items::held_items::LegacyHeldProjectileVariant> {
    use crate::source::forge::common::items::held_items::{
        LegacyHeldProjectileReturn, LegacyHeldProjectileVariant,
    };
    let simple = projectile.class_name.rsplit(['/', '.']).next()
        .unwrap_or(&projectile.class_name);
    let constructor = crate::parsing::regex_cache::cached_regex(&format!(
        r"(?is)\bnew\s+{}\s*\(",
        regex::escape(simple)
    )).ok()?;
    let constructor_matches = constructor.find_iter(source).collect::<Vec<_>>();
    if constructor_matches.len() != 1 { return None; }
    // Each source branch can reuse a local name such as shot. Start the launch
    // slice at the assignment so the local variable remains inside the segment.
    let assignment_pattern = crate::parsing::regex_cache::cached_regex(&format!(
        r"(?is)\b([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*new\s+{}\s*\(",
        regex::escape(simple)
    )).ok()?;
    let assignment_matches = assignment_pattern.captures_iter(source).collect::<Vec<_>>();
    if assignment_matches.len() != 1 { return None; }
    let assignment = assignment_matches[0].get(0)?;
    let variable = assignment_matches[0].get(1)?.as_str().to_owned();
    let launch_tail = &source[assignment.start()..];
    let launch_end = ["func_72838_d", "spawnEntity", "addFreshEntity"]
        .iter().filter_map(|marker| launch_tail.find(marker)).min()
        .unwrap_or(launch_tail.len());
    let launch_source = &launch_tail[..launch_end];
    let shoot_pattern = crate::parsing::regex_cache::cached_regex(&format!(
        r"(?is)\b{}\s*\.\s*(?:func_184538_a|shootFromRotation)\s*\(",
        regex::escape(&variable)
    )).ok()?;
    let shoot_matches = shoot_pattern.find_iter(launch_source).collect::<Vec<_>>();
    if shoot_matches.len() != 1 { return None; }
    let upgraded_pattern = crate::parsing::regex_cache::cached_regex(&format!(
        r"(?is)\b{}\s*\.\s*setUpgraded\s*\(",
        regex::escape(&variable)
    )).ok()?;
    let upgraded = upgraded_pattern.is_match(launch_source);
    let stack_integer_updates = source_stack_integer_updates(branch_source);
    let shoot_open = shoot_matches[0].end().checked_sub(1)?;
    let (arguments, _) =
        crate::source::java::extract_balanced(launch_source, shoot_open, '(', ')').ok()?;
    let args = crate::source::java::split_top_level(&arguments, ',');
    if args.len() < 6 { return None; }
    let parse_float = |value: &str| {
        value.trim().trim_end_matches(|ch: char| {
            matches!(ch, 'f' | 'F' | 'd' | 'D')
        }).parse::<f32>().ok()
            .filter(|number| number.is_finite() && number.abs() <= 1024.0)
    };
    let pitch_offset = parse_float(&args[3])?;
    let velocity = parse_float(&args[4])?;
    let inaccuracy = parse_float(&args[5])?;
    let loop_pattern = crate::parsing::regex_cache::cached_regex(
        r"(?is)\bfor\s*\(\s*(?:int|var)\s+[A-Za-z_$][A-Za-z0-9_$]*\s*=\s*0\s*;\s*[A-Za-z_$][A-Za-z0-9_$]*\s*<\s*(\d+)"
    ).ok()?;
    let loops = loop_pattern.captures_iter(launch_source).collect::<Vec<_>>();
    let shot_count = if loops.len() == 1 {
        loops[0].get(1)?.as_str().parse::<u32>().ok()
            .filter(|count| (1..=128).contains(count))?
    } else if loops.is_empty() {
        u32::try_from(assignment_matches.len()).ok().filter(|count| (1..=128).contains(count))?
    } else {
        return None;
    };
    Some(LegacyHeldProjectileVariant {
        mode_value,
        mode_operator: mode_operator.to_owned(),
        upgraded,
        stack_integer_updates,
        projectile_registry_name: projectile.id.clone(),
        generated_projectile_class: super::projectile_emit::generated_projectile_class(projectile),
        shot_count,
        pitch_offset,
        velocity,
        inaccuracy,
        return_behavior: projectile.impact.as_ref()
            .and_then(|impact| impact.return_behavior.as_ref())
            .map(|returning| LegacyHeldProjectileReturn {
                item_lock_tag: returning.item_lock_tag.clone(),
                return_item_id: item_id.to_owned(),
                return_distance: returning.return_distance,
                initial_speed: returning.initial_speed,
                maximum_speed: returning.maximum_speed,
                speed_increment: returning.speed_increment,
                flight_timeout_ticks: returning.flight_timeout_ticks,
                essence_tag: returning.essence_tag.clone(),
            }),
    })
}

/// Recover two-way numeric NBT branches using a conditional instead of a switch.
fn source_conditional_projectile_variants(
    item_id: &str,
    item_source: &str,
    linked: &[&ProjectileRecord],
) -> Option<(String, Vec<crate::source::forge::common::items::held_items::LegacyHeldProjectileVariant>)> {
    if linked.len() != 2 { return None; }
    let source = crate::source::java::strip_java_comments(item_source);
    let declaration_pattern = crate::parsing::regex_cache::cached_regex(
        r#"(?is)\b(?:int|long|short|byte|var)\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*[^;]*(?:func_74762_e|getInteger|getInt)\s*\(\s*"([^"]+)"\s*\)[^;]*;"#
    ).ok()?;
    let mut variable_tags = BTreeMap::<String, String>::new();
    for capture in declaration_pattern.captures_iter(&source) {
        variable_tags.insert(capture.get(1)?.as_str().to_owned(), capture.get(2)?.as_str().to_owned());
    }
    if variable_tags.is_empty() { return None; }
    let if_pattern = crate::parsing::regex_cache::cached_regex(r"(?is)\bif\s*\(").ok()?;
    let comparison_pattern = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b([A-Za-z_$][A-Za-z0-9_$]*)\s*(>=|<=|==|!=|>|<)\s*(\d+)\b"
    ).ok()?;
    let mut recovered = BTreeMap::<String, (String, String, i32, String)>::new();
    for matched_if in if_pattern.find_iter(&source) {
        let condition_open = matched_if.end().checked_sub(1)?;
        let (condition, condition_end) =
            crate::source::java::extract_balanced(&source, condition_open, '(', ')').ok()?;
        let Some(comparison) = comparison_pattern.captures(&condition) else { continue; };
        let variable = comparison.get(1)?.as_str();
        let Some(tag) = variable_tags.get(variable) else { continue; };
        let operator = comparison.get(2)?.as_str().to_owned();
        let threshold = comparison.get(3)?.as_str().parse::<i32>().ok()?;
        let Some(relative_brace) = source[condition_end..].find('{') else { continue; };
        let body_open = condition_end + relative_brace;
        let Ok((body, _)) =
            crate::source::java::extract_balanced(&source, body_open, '{', '}')
        else { continue; };
        let matches = linked.iter().filter(|projectile| {
            let simple = projectile.class_name.rsplit(['/', '.']).next()
                .unwrap_or(&projectile.class_name);
            let constructor = crate::parsing::regex_cache::cached_regex(&format!(
                r"(?is)\bnew\s+{}\s*\(",
                regex::escape(simple)
            ));
            constructor.is_ok_and(|pattern| pattern.is_match(&body))
        }).collect::<Vec<_>>();
        if matches.len() != 1 { continue; }
        let projectile_id = matches[0].id.clone();
        recovered.insert(projectile_id, (tag.clone(), operator, threshold, body));
    }
    if recovered.len() != 1 { return None; }
    let (matched_projectile_id, (mode_tag, operator, threshold, matched_branch)) =
        recovered.into_iter().next()?;
    let inverse = match operator.as_str() {
        ">=" => "<",
        ">" => "<=",
        "<=" => ">",
        "<" => ">=",
        "==" => "!=",
        "!=" => "==",
        _ => return None,
    };
    let mut variants = Vec::with_capacity(2);
    for projectile in linked {
        let condition = if projectile.id == matched_projectile_id {
            operator.as_str()
        } else {
            inverse
        };
        let branch_source = if projectile.id == matched_projectile_id {
            matched_branch.as_str()
        } else {
            ""
        };
        variants.push(source_projectile_variant(
            item_id, projectile, &source, branch_source, threshold, condition
        )?);
    }
    Some((mode_tag, variants))
}

fn held_projectile_use_for_item(
    item_id: &str,
    item_source: &str,
    item_class_name: &str,
    linked_projectile_id: Option<&str>,
    projectiles: &[ProjectileRecord],
    class_files: &BTreeMap<String, PathBuf>,
) -> Option<crate::source::forge::common::items::held_items::LegacyHeldProjectileUse> {
    use crate::source::forge::common::items::held_items::LegacyHeldProjectileUse;

    let linked = projectiles.iter().filter(|projectile| {
        projectile.bound_items.iter().any(|bound| bound == item_id)
            || projectile.bound_item.as_deref() == Some(item_id)
    }).collect::<Vec<_>>();
    let primary = linked.iter().find(|projectile| {
        linked_projectile_id == Some(projectile.id.as_str())
    }).copied()?;
    if linked.is_empty() || linked.iter().any(|projectile| projectile.is_fireball) {
        return None;
    }

    if linked.len() > 1 {
        let (mode_tag, variants) =
            source_mode_projectile_variants(item_id, item_source, &linked)
                .or_else(|| source_conditional_projectile_variants(item_id, item_source, &linked))?;
        let (projectile_registry_name, generated_projectile_class,
            shot_count, pitch_offset, velocity, inaccuracy) = {
            let first = variants.first()?;
            (
                first.projectile_registry_name.clone(),
                first.generated_projectile_class.clone(),
                first.shot_count,
                first.pitch_offset,
                first.velocity,
                first.inaccuracy,
            )
        };
        return Some(LegacyHeldProjectileUse {
            mode_tag: Some(mode_tag),
            variants,
            projectile_registry_name,
            generated_projectile_class,
            shot_count,
            pitch_offset,
            velocity,
            inaccuracy,
            return_behavior: None,
        });
    }

    let source_profile =
        crate::conversion::projectiles::projectile_launch_profile(item_id, item_source);
    let profile = if item_source.trim().is_empty() {
        crate::conversion::projectiles::compiled_projectile_launch_profile(
            item_class_name, class_files
        ).unwrap_or(source_profile)
    } else {
        source_profile
    };
    Some(LegacyHeldProjectileUse {
        mode_tag: None,
        variants: Vec::new(),
        projectile_registry_name: primary.id.clone(),
        generated_projectile_class: super::projectile_emit::generated_projectile_class(primary),
        shot_count: profile.shot_count.max(1),
        pitch_offset: profile.pitch_offset,
        velocity: profile.velocity,
        inaccuracy: profile.inaccuracy,
        return_behavior: primary.impact.as_ref()
            .and_then(|impact| impact.return_behavior.as_ref())
            .map(|returning| crate::source::forge::common::items::held_items::LegacyHeldProjectileReturn {
                item_lock_tag: returning.item_lock_tag.clone(),
                return_item_id: item_id.to_owned(),
                return_distance: returning.return_distance,
                initial_speed: returning.initial_speed,
                maximum_speed: returning.maximum_speed,
                speed_increment: returning.speed_increment,
                flight_timeout_ticks: returning.flight_timeout_ticks,
                essence_tag: returning.essence_tag.clone(),
            }),
    })
}

fn rewrite_held_item_registration(
    generated: &mut String,
    field: &str,
    package: &str,
    class_name: &str,
    item_id: &str,
    properties: &str,
    preserve_anonymous_gui_body: bool,
) -> bool {
    let Some(previous) = generated.lines()
        .find(|line| line.contains(&format!(" {field} = ")))
        .map(str::to_owned) else { return false; };

    let replacement = if preserve_anonymous_gui_body {
        // The GUI generator emits an anonymous Item subclass after the registration
        // header. Rebase it onto the recovered held-item class without discarding
        // its use/tooltip overrides or the anonymous-class closing delimiter.
        let constructor = format!("new {package}.item.{class_name}(");
        let adapted = previous.replacen("new Item(", &constructor, 1);
        if adapted == previous { return false; }
        adapted
    } else {
        format!(
            r#"    public static final DeferredItem<{package}.item.{class_name}> {field} = ITEMS.register("{item_id}", () -> new {package}.item.{class_name}({properties}));"#
        )
    };

    *generated = generated.replacen(&previous, &replacement, 1);
    true
}

pub(super) fn write_native_registries(
    output_root: &Path,
    resources_root: &Path,
    package: &str,
    mod_id: &str,
    source_mod_id: &str,
    items: &[ItemRecord],
    tools: &[ToolRecord],
    blocks: &[BlockRecord],
    fluids: &[NativeFluidSource],
    armors: &[ArmorSetRecord],
    entities: &[EntityMetadata],
    raw_cube_pickups: &[NativeRawCubePickupPlan],
    block_entities: &[NativeBlockEntityPlan],
    machine_recipes: &[NativeMachineRecipePlan],
    brewing_recipes: &[NativeBrewingRecipe],
    projectiles: &[ProjectileRecord],
    creative_tabs: &BTreeMap<String, BTreeSet<String>>,
    custom_creative_tabs: &BTreeMap<String, CustomCreativeTab>,
    guis: &[NativeGuiPlan],
    health_overlay: Option<&NativeHealthOverlayPlan>,
    multi_life: Option<&NativeMultiLifePlan>,
    native_combat: Option<&NativeCombatPlan>,
    tool_charge_systems: &[crate::conversion::items::tool_charges::NativeToolChargePlan],
    entity_models: &[NativeEntityModelSource],
    projectile_models: &[NativeProjectileModelSource],
    armor_models: &[NativeArmorModelSource],
    item_actions: &[LegacyItemActionPlan],
    block_actions: &[LegacyBlockActionPlan],
    mob_interactions: &LegacyMobInteractionReport,
    class_files: &BTreeMap<String, PathBuf>,
    renderer_registrations: &[crate::discovery::mod_graph::RendererRegistration],
    held_items: &[LegacyHeldItemPlan],
    effect_ticks: &[LegacyEffectTickPlan],
) -> Result<Vec<String>> {
    let java_base = output_root.join("src/main/java").join(package.replace('.', "/"));
    let registry_root = java_base.join("registry");
    fs::create_dir_all(&registry_root)?;

    fs::write(
        registry_root.join("ModBlocks.java"),
        generate_blocks_java(package, mod_id, blocks, block_entities, tool_charge_systems)
    )?;

    let flammability_java = generate_block_flammability_java(package, blocks);
    if let Some(source) = flammability_java.as_deref() {
        fs::write(registry_root.join("ModBlockFlammability.java"), source)?;
    }
    if blocks.iter().any(|block| block.shape == "torch") {
        let block_dir = java_base.join("block");
        fs::create_dir_all(&block_dir)?;
        fs::write(block_dir.join("LegacyTorchBlock.java"), super::torch_block::legacy_torch_block_java(package))?;
    }
    if let Some(java) = super::tint_block::legacy_tints_java(package, mod_id, blocks, |block| java_field_name(&block.id, "BLOCK")) {
        let client_dir = java_base.join("client");
        fs::create_dir_all(&client_dir)?;
        fs::write(client_dir.join("LegacyTints.java"), java)?;
    }
    if blocks.iter().any(|block| block.shape == "duplicator_log") {
        let block_dir = java_base.join("block");
        fs::create_dir_all(&block_dir)?;
        fs::write(block_dir.join("DuplicatorLogBlock.java"), super::duplicator_log::java(package))?;
    }
    if blocks.iter().any(|block| block.shape == "cake") {
        let block_dir = java_base.join("block");
        fs::create_dir_all(&block_dir)?;
        fs::write(block_dir.join("LegacyCakeBlock.java"), super::cake_block::legacy_cake_block_java(package))?;
    }
    let mut mod_items_java = generate_items_java(
        package, mod_id, items, tools, blocks, armors, projectiles, item_actions, raw_cube_pickups,
        native_combat.map(|combat| combat.max_health_attack_items.as_slice()).unwrap_or(&[]),
        guis
    );
    for plan in held_items {
        let Some(item) = items.iter().find(|item| item.id == plan.registry_name) else { continue };
        let field = java_field_name(&item.id, "ITEM");
        let held_class = crate::source::forge::common::items::held_items::held_item_class_name(&item.id);
        let dynamic_stack_limit = recover_stack_limit_override(&item.source_text).is_some();
        let class_name = if dynamic_stack_limit {
            super::item_emit::stack_limit_item_class_name(&item.id)
        } else {
            held_class.clone()
        };
        let has_item_gui = guis.iter()
            .any(|gui| gui.associated_items.iter().any(|item_id| item_id == &item.id));
        rewrite_held_item_registration(
            &mut mod_items_java,
            &field,
            package,
            &class_name,
            &item.id,
            &item_properties_java(item),
            has_item_gui,
        );
    }
    fs::write(registry_root.join("ModItems.java"), mod_items_java)?;

    let mut generated = vec![
        format!("src/main/java/{}/registry/ModBlocks.java", package.replace('.', "/")),
        format!("src/main/java/{}/registry/ModItems.java", package.replace('.', "/")),
    ];
    if flammability_java.is_some() {
        generated.push(format!("src/main/java/{}/registry/ModBlockFlammability.java", package.replace('.', "/")));
    }
    if !fluids.is_empty() {
        fs::write(registry_root.join("ModFluids.java"), generate_mod_fluids_java(package, mod_id, fluids))?;
        generated.push(format!("src/main/java/{}/registry/ModFluids.java", package.replace('.', "/")));
        let client_root = java_base.join("client");
        fs::create_dir_all(&client_root)?;
        fs::write(client_root.join("ModFluidClient.java"), generate_mod_fluid_client_java(package, fluids))?;
        generated.push(format!("src/main/java/{}/client/ModFluidClient.java", package.replace('.', "/")));
    }

    if !creative_tabs.is_empty() || !custom_creative_tabs.is_empty() || !fluids.is_empty() {
        fs::write(
            registry_root.join("ModCreativeTabs.java"),
            generate_creative_tabs_java(package, mod_id, creative_tabs, fluids, custom_creative_tabs),
        )?;
        generated.push(format!(
            "src/main/java/{}/registry/ModCreativeTabs.java",
            package.replace('.', "/")
        ));
    }

    if !brewing_recipes.is_empty() {
        fs::write(
            registry_root.join("ModBrewingRecipes.java"),
            generate_native_brewing_recipes_java(package, mod_id, brewing_recipes),
        )?;
        generated.push(format!("src/main/java/{}/registry/ModBrewingRecipes.java", package.replace('.', "/")));
    }

    if !guis.is_empty() {
        {
            let sequence_root = java_base.join("blockentity");
            fs::create_dir_all(&sequence_root)?;
            fs::write(sequence_root.join("ModSequenceMenuTarget.java"), generate_sequence_menu_target_java(package))?;
            generated.push(format!("src/main/java/{}/blockentity/ModSequenceMenuTarget.java", package.replace('.', "/")));
        }
        fs::write(
            registry_root.join("ModMachineRecipes.java"),
            crate::targets::neoforge::v1_21_1::runtime::machine_recipes::generate_machine_recipe_runtime_java(package, machine_recipes),
        )?;
        generated.push(format!("src/main/java/{}/registry/ModMachineRecipes.java", package.replace('.', "/")));
        fs::write(registry_root.join("ModMenus.java"), generate_menu_registry_java_with_grid_sync(package, mod_id, guis, tool_charge_systems, machine_recipes, block_entities))?;
        generated.push(format!("src/main/java/{}/registry/ModMenus.java", package.replace('.', "/")));
        let client_root = java_base.join("client");
        fs::create_dir_all(&client_root)?;
        fs::write(client_root.join("ModScreens.java"), generate_screens_java_with_grid_sync(package, mod_id, guis, block_entities))?;
        generated.push(format!("src/main/java/{}/client/ModScreens.java", package.replace('.', "/")));
    }

    let cthulhu_entity_registry_name = multi_life
        .and_then(|plan| plan.cthulhu_boss.as_ref())
        .map(|boss| boss.entity_registry_name.as_str());
    let has_unbound_guis = guis.iter()
        .any(|gui| gui.associated_blocks.is_empty() && gui.associated_items.is_empty());
    if has_unbound_guis || cthulhu_entity_registry_name.is_some() {
        fs::write(
            registry_root.join("ModGuiCommands.java"),
            generate_gui_recovery_commands_java(
                package, mod_id, guis, cthulhu_entity_registry_name
            ),
        )?;
        generated.push(format!(
            "src/main/java/{}/registry/ModGuiCommands.java",
            package.replace('.', "/")
        ));
    }

    if let Some(overlay) = health_overlay {
        let client_root = java_base.join("client");
        fs::create_dir_all(&client_root)?;
        fs::write(
            client_root.join("HealthValueOverlay.java"),
            crate::targets::neoforge::v1_21_1::runtime::health_overlay::generate_health_overlay_java(package, mod_id, overlay),
        )?;
        generated.push(format!("src/main/java/{}/client/HealthValueOverlay.java", package.replace('.', "/")));
    }

    if tools.iter().any(|tool| matches!(tool.kind.as_str(), "Sword" | "Axe" | "Pickaxe" | "Shovel" | "Hoe")) {
        fs::write(registry_root.join("ModToolTiers.java"), generate_tool_tiers_java(package, tools))?;
        generated.push(format!("src/main/java/{}/registry/ModToolTiers.java", package.replace('.', "/")));
    }

    let active_block_entities: Vec<&NativeBlockEntityPlan> = block_entities.iter()
        .filter(|record| !record.associated_blocks.is_empty())
        .collect();
    if !active_block_entities.is_empty() {
        fs::write(registry_root.join("ModBlockEntities.java"), generate_block_entities_java(package, &active_block_entities))?;
        generated.push(format!("src/main/java/{}/registry/ModBlockEntities.java", package.replace('.', "/")));
        let block_entity_root = java_base.join("blockentity");
        fs::create_dir_all(&block_entity_root)?;
        for record in &active_block_entities {
            fs::write(
                block_entity_root.join(format!("{}.java", record.generated_class)),
                generate_block_entity_java(package, mod_id, record)
            )?;
            generated.push(format!("src/main/java/{}/blockentity/{}.java", package.replace('.', "/"), record.generated_class));
        }
    }

    if !armors.is_empty() {
        fs::write(registry_root.join("ModArmorMaterials.java"), generate_armor_materials_java(package, armors))?;
        generated.push(format!("src/main/java/{}/registry/ModArmorMaterials.java", package.replace('.', "/")));
    }

    if armors.iter().any(|armor| armor.pieces.iter().any(|piece| piece.generated_model_class.is_some())) {
        let item_root = java_base.join("item");
        fs::create_dir_all(&item_root)?;
        for armor in armors {
            for piece in &armor.pieces {
                let Some(model_class) = piece.generated_model_class.as_deref() else { continue; };
                let class_name = custom_armor_item_class_name(&piece.id);
                let path = item_root.join(format!("{class_name}.java"));
                fs::write(&path, generate_custom_armor_item_java(
                    package, &class_name, model_class, &armor.material_id,
                    &piece.part, piece.durability, mod_id,
                    armor.armor_texture_path.as_deref(), &piece.lore
                ))?;
                generated.push(format!("src/main/java/{}/item/{class_name}.java", package.replace('.', "/")));
            }
        }
    }

    if !armor_models.is_empty() {
        let client_root = java_base.join("client");
        let model_root = client_root.join("model");
        fs::create_dir_all(&model_root)?;
        let animation_root = model_root.join("animation");
        for model in armor_models {
            fs::write(model_root.join(format!("{}.java", model.generated_class)), &model.model_java)?;
            generated.push(format!(
                "src/main/java/{}/client/model/{}.java",
                package.replace('.', "/"), model.generated_class
            ));
            if let Some(animation) = model.animation_java.as_ref() {
                fs::create_dir_all(&animation_root)?;
                let animation_class = format!("{}Animation", model.generated_class);
                fs::write(animation_root.join(format!("{animation_class}.java")), animation)?;
                generated.push(format!(
                    "src/main/java/{}/client/model/animation/{animation_class}.java",
                    package.replace('.', "/")
                ));
            }
        }
        fs::write(client_root.join("ModArmorModels.java"), generate_armor_models_event_java(package, armor_models))?;
        generated.push(format!("src/main/java/{}/client/ModArmorModels.java", package.replace('.', "/")));
    }

    if !projectile_models.is_empty() {
        let model_root = java_base.join("client/model");
        fs::create_dir_all(&model_root)?;
        let animation_root = model_root.join("animation");
        for model in projectile_models {
            fs::write(model_root.join(format!("{}.java", model.generated_class)), &model.model_java)?;
            generated.push(format!(
                "src/main/java/{}/client/model/{}.java",
                package.replace('.', "/"), model.generated_class
            ));
            if let Some(animation) = model.animation_java.as_ref() {
                fs::create_dir_all(&animation_root)?;
                let animation_class = format!("{}Animation", model.generated_class);
                fs::write(animation_root.join(format!("{animation_class}.java")), animation)?;
                generated.push(format!(
                    "src/main/java/{}/client/model/animation/{animation_class}.java",
                    package.replace('.', "/")
                ));
            }
        }
    }

    let mut additional_sound_ids = BTreeSet::<String>::new();
    for plan in held_items {
        additional_sound_ids.extend(plan.held_sound_id.iter().cloned());
        additional_sound_ids.extend(plan.use_sound_id.iter().cloned());
    }
    additional_sound_ids.extend(effect_ticks.iter().map(|plan| plan.burst_sound_id.clone()));
    additional_sound_ids.extend(projectiles.iter().filter_map(|projectile| {
        projectile.impact.as_ref()
            .and_then(|impact| impact.split_behavior.as_ref())
            .and_then(|split| split.sound_id.clone())
    }));

    if multi_life.is_some_and(|plan| plan.ozor_boss.is_some()) {
        additional_sound_ids.extend([
            "laser_weapon_3".to_owned(),
            "laser_weapon_4".to_owned(),
            "laser_weapon_5".to_owned(),
            "ozor_message".to_owned(),
            "ozor_vanish".to_owned(),
            "ozor_reappear".to_owned(),
        ]);
    }

    for behavior in &mob_interactions.supermutation_ai {
        for sound in [
            behavior.ranged_before_shoot_sound.as_deref(),
            behavior.ranged_attack_sound.as_deref(),
        ].into_iter().flatten() {
            if let Some(sound_id) = entity_sound_id(sound) {
                additional_sound_ids.insert(sound_id);
            }
        }
    }

    if !entities.is_empty() || !projectiles.is_empty() || !held_items.is_empty() || !effect_ticks.is_empty() {
        let entity_root = java_base.join("entity");
        let client_root = java_base.join("client");
        fs::create_dir_all(&entity_root)?;
        fs::create_dir_all(&client_root)?;

        fs::write(
            registry_root.join("ModEntities.java"),
            generate_entities_java(package, mod_id, entities, projectiles, raw_cube_pickups, &additional_sound_ids)
        )?;
        fs::write(registry_root.join("LegacySounds.java"), crate::source::forge::v1_12_2::audio::sound_events::legacy_sounds_java(package))?;
        generated.push(format!("src/main/java/{}/registry/LegacySounds.java", package.replace('.', "/")));
        fs::write(
            client_root.join("ModEntityRenderers.java"),
            generate_entity_renderers_java(
                package, mod_id, resources_root, entities, projectiles, entity_models,
                projectile_models, raw_cube_pickups, renderer_registrations
            )
        )?;

        generated.push(format!("src/main/java/{}/registry/ModEntities.java", package.replace('.', "/")));
        generated.push(format!("src/main/java/{}/client/ModEntityRenderers.java", package.replace('.', "/")));

        if !entity_models.is_empty() {
            let model_root = java_base.join("client/model");
            fs::create_dir_all(&model_root)?;
            let animation_root = model_root.join("animation");
            for model in entity_models {
                fs::write(model_root.join(format!("{}.java", model.plan.generated_class)), &model.model_java)?;
                generated.push(format!("src/main/java/{}/client/model/{}.java", package.replace('.', "/"), model.plan.generated_class));
                if let Some(animation) = model.animation_java.as_ref() {
                    fs::create_dir_all(&animation_root)?;
                    let animation_class = format!("{}Animation", model.plan.generated_class);
                    fs::write(animation_root.join(format!("{animation_class}.java")), animation)?;
                    generated.push(format!("src/main/java/{}/client/model/animation/{animation_class}.java", package.replace('.', "/")));
                }
            }
        }

        if !entities.is_empty() {
            fs::write(entity_root.join("ModEntityAttributes.java"), generate_entity_attributes_java(package, entities))?;
            generated.push(format!("src/main/java/{}/entity/ModEntityAttributes.java", package.replace('.', "/")));
            fs::write(
                entity_root.join("ModEntitySpawnPlacements.java"),
                generate_entity_spawn_placements_java(package, entities)
            )?;
            generated.push(format!("src/main/java/{}/entity/ModEntitySpawnPlacements.java", package.replace('.', "/")));

            for entity in entities {
                let class_name = generated_entity_class(entity);
                let raw_pickup = raw_cube_pickups.iter().find(|pickup| pickup.entity_registry_name == normalized_id(&entity.registry_name));
                let has_mutation_state = mob_interactions.deviant_entity_classes
                    .iter().any(|class| class == &entity.class_name)
                    || multi_life.is_some_and(|plan| plan.entities.iter().any(|entry| {
                        entry.mutation_progression.as_ref()
                            .is_some_and(|progression| progression.entity_class == entity.class_name)
                    }));
                let mutation_attack = mob_interactions.mutation_attacks.iter()
                    .find(|attack| attack.entity_class == entity.class_name);
                let entity_loot_tables = mob_interactions.entity_loot_tables.iter()
                    .find(|tables| tables.entity_class == entity.class_name);
                fs::write(
                    entity_root.join(format!("{class_name}.java")),
                    generate_entity_java_with_mutation(
                        package, source_mod_id, mod_id, entity, raw_pickup,
                        mob_interactions.deviant_entity_inputs.iter()
                            .find(|interaction| interaction.entity_class == entity.class_name),
                        has_mutation_state,
                        mob_interactions.imax_attack_immune_entity_classes.iter()
                            .any(|class| class == &entity.class_name),
                        mob_interactions.conditional_damage_immune_entity_classes.iter()
                            .any(|class| class == &entity.class_name),
                        mob_interactions.max_attack_entity_hooks.iter()
                            .find(|hooks| hooks.entity_class == entity.class_name),
                        mutation_attack,
                        mob_interactions.supermutation_ai.iter()
                            .find(|behavior| behavior.entity_class == entity.class_name),
                        mob_interactions.supermutation_ai.iter()
                            .find(|behavior| behavior.entity_class == entity.class_name)
                            .and_then(|behavior| behavior.ranged_projectile_class.as_deref())
                            .and_then(|class_name| projectiles.iter().find(|projectile| {
                                compact(&projectile.class_name) == compact(class_name)
                            })),
                        entity_loot_tables,
                        multi_life.and_then(|plan| plan.entities.iter()
                            .find(|entry| entry.mutation_progression.as_ref()
                                .is_some_and(|progression| progression.entity_class == entity.class_name))
                            .and_then(|entry| entry.mutation_progression.as_ref())
                            .map(|progression| progression.maximum_stage)),
                        entities,
                    )
                )?;
                generated.push(format!("src/main/java/{}/entity/{class_name}.java", package.replace('.', "/")));
            }
        }

        for projectile in projectiles {
            let class_name = generated_projectile_class(projectile);
            fs::write(
                entity_root.join(format!("{class_name}.java")),
                generate_projectile_java(package, projectile)
            )?;
            generated.push(format!("src/main/java/{}/entity/{class_name}.java", package.replace('.', "/")));
        }
        if projectiles.iter().any(|projectile| projectile.impact.as_ref()
            .and_then(|impact| impact.tick_field_behavior.as_ref())
            .is_some_and(|field| field.particle_registry_name.as_deref() == Some("gravity_ring"))) {
            let particle_dir = resources_root.join("assets").join(mod_id).join("particles");
            fs::create_dir_all(&particle_dir)?;
            fs::write(
                particle_dir.join("gravity_ring.json"),
                format!(r#"{{"textures":["{mod_id}:particles/gravity_ring"]}}"#),
            )?;
        }
    }

    if !armors.is_empty()
        || !entities.is_empty()
        || !projectiles.is_empty()
        || !held_items.is_empty()
        || !effect_ticks.is_empty()
        || !active_block_entities.is_empty()
        || !fluids.is_empty()
        || !creative_tabs.is_empty()
        || !custom_creative_tabs.is_empty()
        || health_overlay.is_some()
        || multi_life.is_some()
        || flammability_java.is_some()
        || native_combat.is_some()
        || !tool_charge_systems.is_empty()
        || item_actions.iter().any(|action| {
            action.block_break.is_some() || !action.fluid_contact_routes.is_empty()
        })
        || mob_interactions.needs_event_handlers()
        || block_actions.iter().any(|action| {
            !action.use_routes.is_empty()
                || !action.jump_routes.is_empty()
                || action.same_dimension_teleport.is_some()
                || action.random_dimension_grid.is_some()
                || action.random_same_dimension_grid.is_some()
                || action.dimensionalizer_puzzle.is_some()
        })
    {
        fs::write(java_base.join("NeoForgeMod.java"), generate_mod_entrypoint(
            package,
            mod_id,
            !armors.is_empty(),
            !entities.is_empty(),
            !entities.is_empty() || !projectiles.is_empty() || !held_items.is_empty() || !effect_ticks.is_empty(),
            !active_block_entities.is_empty(),
            !guis.is_empty(),
            !fluids.is_empty(),
            multi_life.is_some(),
            native_combat.as_ref().is_some_and(|combat| !combat.biome_damage_classes.is_empty()),
            !held_items.is_empty() || !effect_ticks.is_empty(),
            native_combat.is_some()
                || projectiles.iter().any(|projectile| projectile.impact.as_ref()
                    .and_then(|impact| impact.tick_field_behavior.as_ref())
                    .is_some_and(|field| field.particle_registry_name.is_some())),
            !creative_tabs.is_empty() || !custom_creative_tabs.is_empty() || !fluids.is_empty(),
            flammability_java.is_some(),
        ))?;
        generated.push(format!("src/main/java/{}/NeoForgeMod.java", package.replace('.', "/")));
    }

    let has_generated_item_classes = !raw_cube_pickups.is_empty()
        || !held_items.is_empty()
        || !effect_ticks.is_empty()
        || items.iter().any(|item| !item.lore.is_empty() || item.projectile_entity.is_some()
            || recover_stack_limit_override(&item.source_text).is_some())
        || tools.iter().any(|tool| !tool.lore.is_empty()
            || recover_stack_limit_override(&tool.source_text).is_some())
        || item_actions.iter().any(|action| !action.use_routes.is_empty())
        || native_combat.is_some_and(|combat| !combat.max_health_attack_items.is_empty())
        || armors.iter().flat_map(|armor| &armor.pieces).any(|piece| !piece.lore.is_empty());
    if has_generated_item_classes {
        let item_root = java_base.join("item");
        fs::create_dir_all(&item_root)?;

        if !held_items.is_empty() || !effect_ticks.is_empty() {
            if !held_items.is_empty() {
                fs::write(item_root.join("LegacyHeldItem.java"), crate::source::forge::common::items::held_items::generate_held_item_interface_java(package))?;
                generated.push(format!("src/main/java/{}/item/LegacyHeldItem.java", package.replace('.', "/")));
            }
            fs::write(
                item_root.join("LegacyHeldItemEvents.java"),
                crate::source::forge::common::items::held_items::generate_held_item_events_java(package, held_items, effect_ticks)
            )?;
            generated.push(format!("src/main/java/{}/item/LegacyHeldItemEvents.java", package.replace('.', "/")));
            let mode_update_plans = held_items.iter()
                .filter_map(|plan| plan.mode_update.clone())
                .collect::<Vec<_>>();
            let marked_block_action_plans = held_items.iter()
                .filter_map(|plan| plan.marked_block_action.clone())
                .collect::<Vec<_>>();
            if !mode_update_plans.is_empty() || !marked_block_action_plans.is_empty() {
                for (relative_path, source) in crate::targets::neoforge::v1_21_1::runtime::item_mode_key::generate_item_mode_key_java_with_actions(
                    package, mod_id, &mode_update_plans, &marked_block_action_plans
                ) {
                    let path = java_base.join(&relative_path);
                    if let Some(parent) = path.parent() {
                        fs::create_dir_all(parent)?;
                    }
                    fs::write(&path, source)?;
                    generated.push(format!(
                        "src/main/java/{}/{}",
                        package.replace('.', "/"),
                        relative_path.replace('\\', "/")
                    ));
                }

                if !marked_block_action_plans.is_empty() {
                    let relative_path = "combat/LegacyMarkedBlockActions.java";
                    let helper = crate::targets::neoforge::v1_21_1::runtime::marked_block_actions::generate_marked_block_actions_java(
                        package, mod_id, &marked_block_action_plans,
                        native_combat.is_some(), multi_life.is_some()
                    );
                    let path = java_base.join(relative_path);
                    if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
                    fs::write(&path, helper)?;
                    generated.push(format!(
                        "src/main/java/{}/{}",
                        package.replace('.', "/"), relative_path
                    ));
                }

                let lang_path = output_root.join("src/main/resources/assets")
                    .join(mod_id).join("lang/en_us.json");
                if let Some(parent) = lang_path.parent() {
                    fs::create_dir_all(parent)?;
                }
                let mut lang = match fs::read(&lang_path) {
                    Ok(bytes) => serde_json::from_slice::<serde_json::Value>(&bytes)
                        .unwrap_or_else(|_| serde_json::json!({})),
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound =>
                        serde_json::json!({}),
                    Err(error) => return Err(error.into()),
                };
                if !lang.is_object() {
                    lang = serde_json::json!({});
                }
                let translations = lang.as_object_mut().expect("language object");
                translations.entry(format!("key.{mod_id}.item_mode.desc"))
                    .or_insert_with(|| serde_json::json!("Item Mode"));
                translations.entry(format!("key.{mod_id}.category"))
                    .or_insert_with(|| serde_json::json!("Lost Infinity"));
                fs::write(&lang_path, serde_json::to_vec_pretty(&lang)?)?;
                generated.push(format!(
                    "src/main/resources/assets/{mod_id}/lang/en_us.json"
                ));
            }

            for plan in held_items {
                let Some(item) = items.iter().find(|item| item.id == plan.registry_name) else { continue };
                let class_name = crate::source::forge::common::items::held_items::held_item_class_name(&item.id);
                let projectile_use = held_projectile_use_for_item(
                    &item.id, &item.source_text, &item.class_name,
                    item.projectile_entity.as_deref(), projectiles, class_files
                );
                fs::write(
                    item_root.join(format!("{class_name}.java")),
                    crate::source::forge::common::items::held_items::generate_held_item_java_with_projectile(
                        package, &class_name, plan, &item.lore, projectile_use.as_ref()
                    )
                )?;
                generated.push(format!("src/main/java/{}/item/{class_name}.java", package.replace('.', "/")));
                if let Some(stack_limit) = recover_stack_limit_override(&item.source_text) {
                    let wrapper = super::item_emit::stack_limit_item_class_name(&item.id);
                    let source = generate_stack_limit_item_java(
                        package, &wrapper, &class_name,
                        "Item.Properties properties", "super(properties);", &stack_limit
                    );
                    fs::write(item_root.join(format!("{wrapper}.java")), source)?;
                    generated.push(format!("src/main/java/{}/item/{wrapper}.java", package.replace('.', "/")));
                }
            }
        }

        if let Some(pickup) = raw_cube_pickups.first() {
            let entity = entities.iter().find(|entity| normalized_id(&entity.registry_name) == pickup.entity_registry_name)
                .ok_or_else(|| anyhow::anyhow!("raw cube pickup references missing entity '{}'", pickup.entity_registry_name))?;
            let raw_item_class = "RawCubeItem";
            fs::write(
                item_root.join(format!("{raw_item_class}.java")),
                generate_raw_cube_item_java(package, entity, pickup)
            )?;
            generated.push(format!("src/main/java/{}/item/{raw_item_class}.java", package.replace('.', "/")));
        }

        for item in items.iter().filter(|item| {
            !raw_cube_pickups.iter().any(|pickup| pickup.item_ids.contains(&item.id))
                && !held_items.iter().any(|plan| plan.registry_name == item.id)
                && (!item.lore.is_empty() || item.projectile_entity.is_some()
                || item_actions.iter().any(|action| action.registry_name == item.id && !action.use_routes.is_empty())
                || native_combat.is_some_and(|combat| combat.max_health_attack_items.iter()
                    .any(|rule| rule.registry_name == item.id))
                || recover_stack_limit_override(&item.source_text).is_some())
        }) {
            let action = item_actions.iter().find(|action| {
                action.registry_name == item.id && !action.use_routes.is_empty()
            }).filter(|_| item.projectile_entity.is_none());
            let parent_class = if let Some(action) = action {
                let base_class = legacy_action_item_class_name(&item.id);
                let item_gui = guis.iter().find(|gui| gui.associated_items.iter().any(|item_id| item_id == &item.id));
                let source = generate_legacy_action_item_java(
                    package, &base_class, "Item", "Item.Properties properties", "super(properties);",
                    &item.lore, &action.use_routes, item_gui, mod_id
                );
                fs::write(item_root.join(format!("{base_class}.java")), source)?;
                generated.push(format!("src/main/java/{}/item/{base_class}.java", package.replace('.', "/")));
                base_class
            } else if let Some(projectile_id) = item.projectile_entity.as_deref()
                .filter(|_| !(item.class_name == "CritterCage" && !item.id.ends_with("cageempty")))
                .filter(|projectile_id| projectiles.iter().any(|projectile| projectile.id == *projectile_id))
            {
                let projectile = projectiles.iter().find(|projectile| projectile.id == projectile_id).unwrap();
                let base_class = projectile_launcher_class(&item.id);
                let source = generate_projectile_launcher_java_for_item_with_projectiles(
                    package, &base_class, item, projectile, projectiles, class_files
                );
                fs::write(item_root.join(format!("{base_class}.java")), source)?;
                generated.push(format!("src/main/java/{}/item/{base_class}.java", package.replace('.', "/")));
                base_class
            } else if !item.lore.is_empty() {
                let base_class = lore_class_name(&item.id);
                let source = generate_lore_item_java(
                    package, &base_class, "Item", &["net.minecraft.world.item.Item"],
                    "Item.Properties properties", "super(properties);", &item.lore
                );
                fs::write(item_root.join(format!("{base_class}.java")), source)?;
                generated.push(format!("src/main/java/{}/item/{base_class}.java", package.replace('.', "/")));
                base_class
            } else {
                "net.minecraft.world.item.Item".to_owned()
            };

            if let Some(rule) = native_combat.and_then(|combat| combat.max_health_attack_items.iter()
                .find(|rule| rule.registry_name == item.id))
            {
                let class_name = max_health_attack_item_class_name(&item.id);
                let source = generate_max_health_attack_item_java(
                    package, mod_id, &class_name, &parent_class, rule.divisor, rule.multiplier,
                    rule.hit_return_value, &rule.post_hit_effects, &rule.health_conditions,
                    rule.health_exchange, rule.health_exchange_target_players_only,
                    rule.target_effect_count_multiplier, rule.required_stack_boolean_tag.as_deref()
                );
                fs::write(item_root.join(format!("{class_name}.java")), source)?;
                generated.push(format!("src/main/java/{}/item/{class_name}.java", package.replace('.', "/")));
            }

            let stack_limit_parent = if let Some(rule) = native_combat.and_then(|combat| {
                combat.max_health_attack_items.iter().find(|rule| rule.registry_name == item.id)
            }) {
                max_health_attack_item_class_name(&item.id)
            } else {
                parent_class.clone()
            };
            if let Some(stack_limit) = recover_stack_limit_override(&item.source_text) {
                let class_name = super::item_emit::stack_limit_item_class_name(&item.id);
                let source = generate_stack_limit_item_java(
                    package, &class_name, &stack_limit_parent,
                    "Item.Properties properties", "super(properties);", &stack_limit
                );
                fs::write(item_root.join(format!("{class_name}.java")), source)?;
                generated.push(format!("src/main/java/{}/item/{class_name}.java", package.replace('.', "/")));
            }
        }

        for tool in tools.iter().filter(|tool| {
            !tool.lore.is_empty()
                || item_actions.iter().any(|action| action.registry_name == tool.id && !action.use_routes.is_empty())
                || super::projectile_emit::projectile_for_launcher_item(&tool.id, projectiles).is_some()
                || native_combat.is_some_and(|combat| combat.max_health_attack_items.iter()
                    .any(|rule| rule.registry_name == tool.id))
                || recover_stack_limit_override(&tool.source_text).is_some()
        }) {
            let builtin_parent = generated_tool_item_type(tool);
            let (parameters, super_call) = if matches!(tool.kind.as_str(), "Sword" | "Axe" | "Pickaxe" | "Shovel" | "Hoe") {
                ("Tier tier, Item.Properties properties", "super(tier, properties);")
            } else {
                ("Item.Properties properties", "super(properties);")
            };
            let action = item_actions.iter().find(|action| {
                action.registry_name == tool.id && !action.use_routes.is_empty()
            });
            let parent_class = if let Some(action) = action {
                let base_class = legacy_action_item_class_name(&tool.id);
                let source = generate_legacy_action_item_java(
                    package, &base_class, builtin_parent, parameters, super_call, &tool.lore, &action.use_routes, None, mod_id
                );
                fs::write(item_root.join(format!("{base_class}.java")), source)?;
                generated.push(format!("src/main/java/{}/item/{base_class}.java", package.replace('.', "/")));
                base_class
            } else if let Some(projectile) = super::projectile_emit::projectile_for_launcher_item(&tool.id, projectiles) {
                let base_class = projectile_launcher_class(&tool.id);
                let source = super::projectile_emit::generate_tool_projectile_launcher_java_with_classes(
                    package, &base_class, tool, projectile, class_files
                );
                fs::write(item_root.join(format!("{base_class}.java")), source)?;
                generated.push(format!("src/main/java/{}/item/{base_class}.java", package.replace('.', "/")));
                base_class
            } else if !tool.lore.is_empty() {
                let base_class = lore_class_name(&tool.id);
                let mut imports = vec![format!("net.minecraft.world.item.{builtin_parent}")];
                if parameters.contains("Tier") {
                    imports.push("net.minecraft.world.item.Tier".to_owned());
                }
                imports.push("net.minecraft.world.item.Item".to_owned());
                let import_refs: Vec<&str> = imports.iter().map(String::as_str).collect();
                let source = generate_lore_item_java(
                    package, &base_class, builtin_parent, &import_refs, parameters, super_call, &tool.lore
                );
                fs::write(item_root.join(format!("{base_class}.java")), source)?;
                generated.push(format!("src/main/java/{}/item/{base_class}.java", package.replace('.', "/")));
                base_class
            } else {
                format!("net.minecraft.world.item.{builtin_parent}")
            };

            if let Some(rule) = native_combat.and_then(|combat| combat.max_health_attack_items.iter()
                .find(|rule| rule.registry_name == tool.id))
            {
                let class_name = max_health_attack_item_class_name(&tool.id);
                let source = generate_max_health_attack_tool_java(
                    package, mod_id, &class_name, &parent_class, parameters, super_call,
                    rule.divisor, rule.multiplier, rule.hit_return_value, &rule.post_hit_effects,
                    &rule.health_conditions, rule.health_exchange,
                    rule.health_exchange_target_players_only, rule.target_effect_count_multiplier,
                    rule.required_stack_boolean_tag.as_deref()
                );
                fs::write(item_root.join(format!("{class_name}.java")), source)?;
                generated.push(format!("src/main/java/{}/item/{class_name}.java", package.replace('.', "/")));
                let stack_limit_parent = class_name.clone();
                if let Some(stack_limit) = recover_stack_limit_override(&tool.source_text) {
                    let wrapper = super::item_emit::stack_limit_item_class_name(&tool.id);
                    let source = generate_stack_limit_item_java(
                        package, &wrapper, &stack_limit_parent, parameters, super_call, &stack_limit
                    );
                    fs::write(item_root.join(format!("{wrapper}.java")), source)?;
                    generated.push(format!("src/main/java/{}/item/{wrapper}.java", package.replace('.', "/")));
                }
            } else if let Some(stack_limit) = recover_stack_limit_override(&tool.source_text) {
                let wrapper = super::item_emit::stack_limit_item_class_name(&tool.id);
                let source = generate_stack_limit_item_java(
                    package, &wrapper, &parent_class, parameters, super_call, &stack_limit
                );
                fs::write(item_root.join(format!("{wrapper}.java")), source)?;
                generated.push(format!("src/main/java/{}/item/{wrapper}.java", package.replace('.', "/")));
            }
        }

        for armor in armors {
            for piece in armor.pieces.iter().filter(|piece| !piece.lore.is_empty()) {
                let class_name = lore_class_name(&piece.id);
                let source = generate_lore_item_java(
                    package,
                    &class_name,
                    "ArmorItem",
                    &[
                        "net.minecraft.core.Holder",
                        "net.minecraft.world.item.ArmorItem",
                        "net.minecraft.world.item.ArmorMaterial",
                        "net.minecraft.world.item.Item",
                    ],
                    "Holder<ArmorMaterial> material, ArmorItem.Type type, Item.Properties properties",
                    "super(material, type, properties);",
                    &piece.lore,
                );
                fs::write(item_root.join(format!("{class_name}.java")), source)?;
                generated.push(format!("src/main/java/{}/item/{class_name}.java", package.replace('.', "/")));
            }
        }
    }

    let has_legacy_dimension_events =
        mob_interactions.needs_event_handlers()
            || item_actions.iter().any(|action| {
                action.block_break.is_some() || !action.fluid_contact_routes.is_empty()
            })
            || block_actions.iter().any(|action| {
                !action.use_routes.is_empty()
                    || !action.jump_routes.is_empty()
                    || action.same_dimension_teleport.is_some()
                    || action.random_dimension_grid.is_some()
                    || action.random_same_dimension_grid.is_some()
                    || action.dimensionalizer_puzzle.is_some()
                    || action.security_gate.is_some()
            });
    if has_legacy_dimension_events {
        let event_root = java_base.join("event");
        fs::create_dir_all(&event_root)?;
        fs::write(
            event_root.join("LegacyItemEvents.java"),
            generate_legacy_item_events_java(
                package, mod_id, item_actions, block_actions, mob_interactions, entities, multi_life
            )
        )?;
        generated.push(format!("src/main/java/{}/event/LegacyItemEvents.java", package.replace('.', "/")));

        let entrypoint = java_base.join("NeoForgeMod.java");
        if entrypoint.is_file() {
            let mut entry_source = fs::read_to_string(&entrypoint)?;
            let import = format!("import {package}.event.LegacyItemEvents;\n");
            if !entry_source.contains(&import) {
                let marker = format!("package {package};\n");
                entry_source = entry_source.replacen(&marker, &format!("{marker}\n{import}"), 1);
            }
            if !entry_source.contains("LegacyItemEvents.register();") {
                let constructor = "public NeoForgeMod(IEventBus modEventBus) {";
                if let Some(position) = entry_source.find(constructor) {
                    let insert_at = position + constructor.len();
                    entry_source.insert_str(insert_at, "\n        LegacyItemEvents.register();");
                } else {
                    anyhow::bail!("Could not locate NeoForgeMod constructor to register recovered legacy dimension events");
                }
            }
            fs::write(&entrypoint, entry_source)?;
            generated.push(format!("src/main/java/{}/NeoForgeMod.java", package.replace('.', "/")));
        } else {
            anyhow::bail!("NeoForgeMod.java is missing; cannot register recovered legacy dimension events");
        }
    }

    generated.sort();
    generated.dedup();
    Ok(generated)
}

#[cfg(test)]
mod held_projectile_use_tests {
    use super::*;

    fn projectile(id: &str, class_name: &str, item_id: &str) -> ProjectileRecord {
        ProjectileRecord {
            id: id.to_owned(),
            class_name: class_name.to_owned(),
            source_path: format!("{class_name}.java"),
            bound_item: Some(item_id.to_owned()),
            bound_items: vec![item_id.to_owned()],
            primary_bound_items: vec![item_id.to_owned()],
            is_arrow: false,
            is_fireball: false,
            impact: None,
        }
    }

    #[test]
    fn held_item_gui_registration_keeps_anonymous_body_on_held_item_subclass() {
        let mut generated = String::from(r#"public final class ModItems {
    public static final DeferredItem<Item> ITEM_PORTABLE_BEACON = ITEMS.register("portable_beacon", () -> new Item(new Item.Properties()) {
        @Override
        public InteractionResultHolder<ItemStack> use(Level level, Player player, InteractionHand hand) { return InteractionResultHolder.sidedSuccess(player.getItemInHand(hand), level.isClientSide()); }
    });
    public static final DeferredItem<Item> ITEM_NEXT = ITEMS.registerSimpleItem("next", new Item.Properties());
}
"#);
        assert!(rewrite_held_item_registration(
            &mut generated,
            "ITEM_PORTABLE_BEACON",
            "com.example",
            "HeldItemPortableBeacon",
            "portable_beacon",
            "new Item.Properties()",
            true,
        ));
        assert!(generated.contains(
            r#"DeferredItem<Item> ITEM_PORTABLE_BEACON = ITEMS.register("portable_beacon", () -> new com.example.item.HeldItemPortableBeacon(new Item.Properties()) {"#
        ));
        assert!(generated.contains("public InteractionResultHolder<ItemStack> use("));
        assert!(generated.contains("    });\n    public static final DeferredItem<Item> ITEM_NEXT"));
        assert!(!generated.contains(
            r#"ITEM_PORTABLE_BEACON = ITEMS.register("portable_beacon", () -> new Item("#
        ));
    }

    #[test]
    fn held_item_without_gui_keeps_simple_wrapper_registration() {
        let mut generated = String::from(r#"public final class ModItems {
    public static final DeferredItem<Item> ITEM_TEST = ITEMS.registerSimpleItem("test", new Item.Properties());
}
"#);
        assert!(rewrite_held_item_registration(
            &mut generated, "ITEM_TEST", "com.example", "HeldItemTest", "test",
            "new Item.Properties()", false,
        ));
        assert!(generated.contains(
            r#"DeferredItem<com.example.item.HeldItemTest> ITEM_TEST = ITEMS.register("test", () -> new com.example.item.HeldItemTest(new Item.Properties()));"#
        ));
    }

    #[test]
    fn resolves_single_projectile_and_uses_legacy_launch_parameters() {
        let projectiles = vec![projectile("astral_shot", "EntityAstralShot", "astral_bow")];
        let source = r#"
            class ItemAstralBow {
                public void onItemRightClick() {
                    EntityAstralShot shot = new EntityAstralShot(world, player);
                    shot.func_184538_a(player, player.rotationPitch, player.rotationYaw, 0.0F, 1.0F, 0.0F);
                }
            }
        "#;
        let resolved = held_projectile_use_for_item(
            "astral_bow", source, "ItemAstralBow", Some("astral_shot"),
            &projectiles, &BTreeMap::new()
        ).expect("one linked projectile should be preserved");
        assert_eq!(resolved.mode_tag, None);
        assert!(resolved.variants.is_empty());
        assert_eq!(resolved.projectile_registry_name, "astral_shot");
        assert_eq!(resolved.generated_projectile_class, "ConvertedProjectileEntityAstralShot");
        assert_eq!(resolved.shot_count, 1);
        assert_eq!(resolved.pitch_offset, 0.0);
        assert_eq!(resolved.velocity, 1.0);
        assert_eq!(resolved.inaccuracy, 0.0);
    }

    #[test]
    fn preserves_return_contract_for_held_trident_launchers() {
        use crate::conversion::projectiles::{ProjectileImpactProfile, ProjectileReturnProfile};
        let mut trident = projectile(
            "infinity_trident", "EntityInfinityTrident", "infinity_trident_mk1"
        );
        trident.impact = Some(ProjectileImpactProfile {
            area_radius: None,
            area_effects: Vec::new(),
            direct_hit_damage: None,
            kill_target_on_direct_hit: false,
            thrower_heal_max_health_fraction: None,
            child_spawns: Vec::new(),
            rules: Vec::new(),
            boost_negative_effects_on_hit: false,
            return_behavior: Some(ProjectileReturnProfile {
                item_lock_tag: "empty_data".to_owned(),
                return_distance: 1.5,
                initial_speed: 0.8,
                maximum_speed: 1.8,
                speed_increment: 0.05,
                flight_timeout_ticks: Some(1200),
                essence_tag: Some("essence".to_owned()),
            }),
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
        let source = r#"
            class ItemInfinityTridentMK1 {
                public void onItemRightClick() {
                    EntityInfinityTrident trident = new EntityInfinityTrident(world, player);
                    trident.func_184538_a(player, 0.0F, 0.0F, 0.0F, 2.5F, 0.0F);
                }
            }
        "#;
        let resolved = held_projectile_use_for_item(
            "infinity_trident_mk1", source, "ItemInfinityTridentMK1",
            Some("infinity_trident"), &[trident], &BTreeMap::new()
        ).expect("held trident must retain its return behavior");
        let returning = resolved.return_behavior.expect("return metadata must be retained");
        assert_eq!(returning.item_lock_tag, "empty_data");
        assert_eq!(returning.return_item_id, "infinity_trident_mk1");
        assert_eq!(returning.essence_tag.as_deref(), Some("essence"));
        assert_eq!(returning.flight_timeout_ticks, Some(1200));
    }

    #[test]
    fn recovers_infinity_trident_mk2_essence_threshold_branches() {
        use crate::conversion::projectiles::{ProjectileImpactProfile, ProjectileReturnProfile};
        let impact = |essence_tag: Option<&str>| ProjectileImpactProfile {
            area_radius: None,
            area_effects: Vec::new(),
            direct_hit_damage: None,
            kill_target_on_direct_hit: false,
            thrower_heal_max_health_fraction: None,
            child_spawns: Vec::new(),
            rules: Vec::new(),
            boost_negative_effects_on_hit: false,
            return_behavior: Some(ProjectileReturnProfile {
                item_lock_tag: "empty_data".to_owned(),
                return_distance: 1.5,
                initial_speed: 0.8,
                maximum_speed: 1.8,
                speed_increment: 0.05,
                flight_timeout_ticks: Some(1200),
                essence_tag: essence_tag.map(str::to_owned),
            }),
            block_impact_only: false,
            accumulate_pierced_targets: false,
            excluded_entity_class: None,
            selection_patterns: Vec::new(),
            zero_gravity: false,
            gravity: None,
            homing_behavior: None,
            tick_field_behavior: None,

            split_behavior: None,
        };
        let mut base = projectile(
            "infinity_trident", "EntityInfinityTrident", "infinity_trident_mk2"
        );
        base.impact = Some(impact(Some("essence")));
        let mut chain = projectile(
            "infinity_trident_mk2", "EntityInfinityTridentMK2", "infinity_trident_mk2"
        );
        chain.impact = Some(impact(None));
        let source = r#"
            public class ItemInfinityTridentMK2 {
                public ActionResult<ItemStack> func_77659_a(World worldIn, EntityPlayer playerIn, EnumHand handIn) {
                    ItemStack stack = playerIn.func_184586_b(handIn);
                    int mode = stack.func_77978_p().func_74762_e("empty_data");
                    int essence = stack.func_77978_p().func_74762_e("essence");
                    if (mode == 0) {
                        if (essence >= 10) {
                            stack.func_77978_p().func_74768_a("essence", 0);
                            if (!worldIn.field_72995_K) {
                                EntityInfinityTridentMK2 shot = new EntityInfinityTridentMK2(worldIn, playerIn);
                                shot.setThrower(playerIn);
                                shot.func_184538_a(playerIn, playerIn.field_70125_A, playerIn.field_70177_z, 0.0F, 2.0F, 0.0F);
                                worldIn.func_72838_d(shot);
                            }
                        } else if (!worldIn.field_72995_K) {
                            EntityInfinityTrident shot = new EntityInfinityTrident(worldIn, playerIn);
                            shot.setThrower(playerIn);
                            shot.setUpgraded();
                            shot.setEssence(essence);
                            shot.func_184538_a(playerIn, playerIn.field_70125_A, playerIn.field_70177_z, 0.0F, 2.0F, 0.0F);
                            worldIn.func_72838_d(shot);
                        }
                        stack.func_77978_p().func_74768_a("empty_data", 1);
                    }
                    return new ActionResult<>(EnumActionResult.SUCCESS, stack);
                }
            }
        "#;
        let resolved = held_projectile_use_for_item(
            "infinity_trident_mk2",
            source,
            "ItemInfinityTridentMK2",
            Some("infinity_trident"),
            &[base, chain],
            &BTreeMap::new()
        ).expect("MK2 threshold branches must recover rather than dropping the launcher");
        assert_eq!(resolved.mode_tag.as_deref(), Some("essence"));
        assert_eq!(resolved.variants.len(), 2);
        let chain_variant = resolved.variants.iter()
            .find(|variant| variant.projectile_registry_name == "infinity_trident_mk2")
            .expect("10+ essence must launch the chain projectile");
        assert_eq!(chain_variant.mode_operator, ">=");
        assert_eq!(chain_variant.mode_value, 10);
        assert!(!chain_variant.upgraded);
        assert_eq!(chain_variant.stack_integer_updates, vec![("essence".to_owned(), 0)]);
        let fallback = resolved.variants.iter()
            .find(|variant| variant.projectile_registry_name == "infinity_trident")
            .expect("low essence must launch the upgraded base projectile");
        assert_eq!(fallback.mode_operator, "<");
        assert_eq!(fallback.mode_value, 10);
        assert!(fallback.upgraded);
        assert!(fallback.stack_integer_updates.is_empty());
        assert_eq!(
            fallback.return_behavior.as_ref().and_then(|returning| returning.essence_tag.as_deref()),
            Some("essence")
        );
    }

    #[test]
    fn recovers_arc_blaster_main_hand_projectile_launch() {
        use crate::source::forge::common::items::held_items::LegacyHeldProjectileUse;
        let source = r#"
            public class ItemArcBlaster extends ItemCooldown implements IMaxAttack {
                public ActionResult<ItemStack> func_77659_a(World worldIn, EntityPlayer playerIn, EnumHand handIn) {
                    if (handIn == EnumHand.MAIN_HAND) {
                        ItemStack stack = playerIn.func_184586_b(handIn);
                        if (!this.showDurabilityBar(stack)) {
                            if (!worldIn.field_72995_K) {
                                EntityArcBlast shot = new EntityArcBlast(worldIn, playerIn);
                                shot.setThrower(playerIn);
                                shot.func_184538_a(playerIn, playerIn.field_70125_A,
                                    playerIn.field_70177_z, 0.0F, 4.0F, 0.0F);
                                worldIn.func_72838_d(shot);
                            }
                            stack.func_77978_p().func_74768_a("ComplexCooldown", 500);
                            stack.func_77978_p().func_74772_a("lastUse", System.currentTimeMillis());
                        }
                    }
                    return super.func_77659_a(worldIn, playerIn, handIn);
                }
            }
        "#;
        let linked = vec![projectile("arc_blast", "EntityArcBlast", "arc_blaster")];
        let resolved: LegacyHeldProjectileUse = held_projectile_use_for_item(
            "arc_blaster", source, "ItemArcBlaster", Some("arc_blast"),
            &linked, &BTreeMap::new()
        ).expect("Arc Blaster's direct projectile launch");
        assert_eq!(resolved.projectile_registry_name, "arc_blast");
        assert_eq!(resolved.shot_count, 1);
        assert_eq!(resolved.velocity, 4.0);
        assert_eq!(resolved.inaccuracy, 0.0);
    }

    #[test]
    fn resolves_all_elementium_bow_modes_for_each_registered_tier() {
        use crate::source::forge::common::items::held_items::LegacyHeldProjectileUse;
        let source = r#"
            public class ItemElementiumBow extends ItemCooldown implements IModeSelect {
                public ActionResult<ItemStack> onItemRightClick(World world, EntityPlayer player, EnumHand hand) {
                    ItemStack stack = player.getHeldItem(hand);
                    if (!this.showDurabilityBar(stack)) {
                        switch (stack.getTagCompound().getInteger("elements_data")) {
                            case 0: EntityElementiumAir air = new EntityElementiumAir(world, player);
                                air.func_184538_a(player, player.rotationPitch, player.rotationYaw, 0.0F, 4.0F, 0.0F);
                                world.spawnEntity(air); break;
                            case 1: for (int shot = 0; shot < 8; ++shot) {
                                EntityElementiumWater water = new EntityElementiumWater(world, player);
                                water.func_184538_a(player, player.rotationPitch, player.rotationYaw, 0.0F, 2.0F, 8.0F);
                                world.spawnEntity(water);
                            } break;
                            case 2: EntityElementiumEarth earth = new EntityElementiumEarth(world, player);
                                earth.func_184538_a(player, player.rotationPitch, player.rotationYaw, 0.0F, 2.5F, 0.0F);
                                world.spawnEntity(earth); break;
                            case 3: EntityElementiumFire fire = new EntityElementiumFire(world, player);
                                fire.func_184538_a(player, player.rotationPitch, player.rotationYaw, 0.0F, 2.5F, 0.0F);
                                world.spawnEntity(fire); break;
                            case 4: EntityElementiumShadow shadow = new EntityElementiumShadow(world, player);
                                shadow.func_184538_a(player, player.rotationPitch, player.rotationYaw, 0.0F, 2.5F, 0.0F);
                                world.spawnEntity(shadow); break;
                            case 5: EntityElementiumBlight blight = new EntityElementiumBlight(world, player);
                                blight.func_184538_a(player, player.rotationPitch, player.rotationYaw, 0.0F, 2.5F, 0.0F);
                                world.spawnEntity(blight); break;
                            case 6: EntityElementiumPlague plague = new EntityElementiumPlague(world, player);
                                plague.func_184538_a(player, player.rotationPitch, player.rotationYaw, 0.0F, 2.5F, 0.0F);
                                world.spawnEntity(plague); break;
                        }
                        stack.getTagCompound().setLong("lastUse", System.currentTimeMillis());
                    }
                    return super.onItemRightClick(world, player, hand);
                }
            }
        "#;
        let definitions = [
            ("elementium_air", "EntityElementiumAir"),
            ("elementium_water", "EntityElementiumWater"),
            ("elementium_earth", "EntityElementiumEarth"),
            ("elementium_fire", "EntityElementiumFire"),
            ("elementium_shadow", "EntityElementiumShadow"),
            ("elementium_blight", "EntityElementiumBlight"),
            ("elementium_plague", "EntityElementiumPlague"),
        ];
        for (item_id, state_count) in [
            ("elementium_bow_mk1", 4usize),
            ("elementium_bow_mk2", 5usize),
            ("elementium_bow_mk3", 7usize),
        ] {
            let all = definitions.iter().map(|(id, class)| projectile(id, class, item_id))
                .collect::<Vec<_>>();
            let linked = all.iter().take(state_count).cloned().collect::<Vec<_>>();
            let resolved: LegacyHeldProjectileUse = held_projectile_use_for_item(
                item_id, source, "ItemElementiumBow", Some("elementium_air"),
                &linked, &BTreeMap::new()
            ).expect("each tier should retain every projectile available to that item");
            assert_eq!(resolved.mode_tag.as_deref(), Some("elements_data"));
            assert_eq!(resolved.variants.len(), state_count);
            let expected_elements = [
                "elementium_air", "elementium_water", "elementium_earth",
                "elementium_fire", "elementium_shadow", "elementium_blight",
                "elementium_plague",
            ];
            assert_eq!(
                resolved.variants.iter().map(|variant| variant.projectile_registry_name.as_str())
                    .collect::<Vec<_>>(),
                expected_elements[..state_count],
                "{item_id} must map every selectable element to its corresponding projectile"
            );
            assert_eq!(resolved.variants[0].velocity, 4.0);
            assert_eq!(resolved.variants[1].projectile_registry_name, "elementium_water");
            assert_eq!(resolved.variants[1].shot_count, 8);
            assert_eq!(resolved.variants[1].velocity, 2.0);
            assert_eq!(resolved.variants[1].inaccuracy, 8.0);
            for variant in resolved.variants.iter().skip(2) {
                assert_eq!(variant.shot_count, 1);
                assert_eq!(variant.velocity, 2.5);
                assert_eq!(variant.inaccuracy, 0.0);
            }
        }
    }

    #[test]
    fn resolves_the_prime_elementium_bow_eight_shot_volley() {
        let source = r#"
            public class ItemElementiumPrime extends ItemCooldown {
                public ActionResult<ItemStack> onItemRightClick(World world, EntityPlayer player, EnumHand hand) {
                    if (!this.showDurabilityBar(player.getHeldItem(hand))) {
                        for (int shot = 0; shot < 8; ++shot) {
                            EntityElementiumPrime shotEntity = new EntityElementiumPrime(world, player);
                            shotEntity.func_184538_a(player, player.rotationPitch, player.rotationYaw, 0.0F, 2.0F, 8.0F);
                            world.spawnEntity(shotEntity);
                        }
                        player.getHeldItem(hand).getTagCompound().setLong("lastUse", System.currentTimeMillis());
                    }
                    return super.onItemRightClick(world, player, hand);
                }
                protected int getCooldown() { return 1000; }
            }
        "#;
        let projectiles = vec![projectile(
            "elementium_prime", "EntityElementiumPrime", "prime_elementium_bow"
        )];
        let resolved = held_projectile_use_for_item(
            "prime_elementium_bow", source, "ItemElementiumPrime",
            Some("elementium_prime"), &projectiles, &BTreeMap::new()
        ).expect("Prime launch should be retained by the shared held-item adapter");
        assert_eq!(resolved.shot_count, 8);
        assert_eq!(resolved.velocity, 2.0);
        assert_eq!(resolved.inaccuracy, 8.0);
    }

}
