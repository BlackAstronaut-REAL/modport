//! NeoForge 1.21.1 projectile Java emitters.
//!
//! These generators consume recovered projectile plans from the parent port
//! module. Source and compiled projectile interpretation remains in the port
//! recovery path and will be separated independently.

use super::*;

pub(super) fn generated_projectile_class(projectile: &ProjectileRecord) -> String {
    format!("ConvertedProjectile{}", java_type_identifier(&projectile.class_name))
}

pub(super) fn projectile_entity_field(projectile: &ProjectileRecord) -> String {
    java_field_name(&projectile.id, "PROJECTILE")
}

pub(super) fn projectile_launcher_class(item_id: &str) -> String {
    format!("ProjectileLauncher{}", java_type_identifier(item_id))
}

pub(super) fn projectile_for_launcher_item<'a>(
    item_id: &str,
    projectiles: &'a [ProjectileRecord],
) -> Option<&'a ProjectileRecord> {
    projectiles.iter()
        .find(|projectile| projectile.primary_bound_items.iter().any(|bound| bound == item_id))
        .or_else(|| projectiles.iter()
            .find(|projectile| projectile.bound_items.iter().any(|bound| bound == item_id)))
}



#[derive(Debug, Clone)]
struct LauncherProjectileCondition {
    tag: String,
    operator: String,
    value: i32,
}

#[derive(Clone)]
struct LauncherProjectileVariant<'a> {
    projectile: &'a ProjectileRecord,
    upgraded: bool,
    condition: Option<LauncherProjectileCondition>,
    reset_essence_tag: Option<String>,
}

fn source_if_branch(source: &str, start: usize) -> Option<(String, usize)> {
    let open = source[start..].find('(').map(|offset| start + offset)?;
    let (_, signature_end) = crate::source::java::extract_balanced(source, open, '(', ')').ok()?;
    let body_open = source[signature_end..].find('{').map(|offset| signature_end + offset)?;
    let (body, body_end) = crate::source::java::extract_balanced(source, body_open, '{', '}').ok()?;
    Some((body, body_end))
}

fn source_else_branch(source: &str, body_end: usize) -> Option<String> {
    let tail = &source[body_end..];
    let leading = tail.len() - tail.trim_start().len();
    let after_space = &tail[leading..];
    if !after_space.starts_with("else") {
        return None;
    }
    let after_else = &after_space[4..];
    let branch_leading = after_else.len() - after_else.trim_start().len();
    let after_else_space = &after_else[branch_leading..];
    let else_offset = body_end + leading + 4 + branch_leading;
    if after_else_space.starts_with("if") {
        source_if_branch(source, else_offset + 2).map(|(body, _)| body)
    } else if after_else_space.starts_with('{') {
        let open = else_offset + after_else_space.find('{')?;
        crate::source::java::extract_balanced(source, open, '{', '}')
            .ok()
            .map(|(body, _)| body)
    } else {
        None
    }
}

fn single_branch_projectile_class(body: &str) -> Option<String> {
    let constructors = crate::parsing::regex_cache::cached_regex(r"(?is)\bnew\s+([A-Za-z_$][A-Za-z0-9_$.]*)\s*\(").ok()?;
    let matches = constructors.captures_iter(body).collect::<Vec<_>>();
    if matches.len() != 1 {
        return None;
    }
    matches.first()?.get(1).map(|value| {
        value.as_str().rsplit('.').next().unwrap_or(value.as_str()).to_owned()
    })
}

/// Recover a narrow, source-backed two-way projectile choice from an integer
/// stack value. Both branches must contain exactly one distinct registered
/// projectile class, and the selector must be loaded from one literal NBT tag.
fn source_launcher_projectile_variants<'a>(
    item: &ItemRecord,
    projectiles: &'a [ProjectileRecord],
) -> Option<Vec<LauncherProjectileVariant<'a>>> {
    if item.source_text.trim().is_empty() {
        return None;
    }
    let source = crate::source::java::strip_java_comments(&item.source_text);
    let method = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(?:func_77659_a|onItemRightClick|use)\s*\("
    ).ok()?.find(&source)?;
    let signature_open = method.end().checked_sub(1)?;
    let (_, signature_end) = crate::source::java::extract_balanced(
        &source, signature_open, '(', ')'
    ).ok()?;
    let method_open = source[signature_end..].find('{')
        .map(|offset| signature_end + offset)?;
    let (method_body, _) = crate::source::java::extract_balanced(
        &source, method_open, '{', '}'
    ).ok()?;

    let mut integer_tags = BTreeMap::<String, String>::new();
    let tag_declarations = crate::parsing::regex_cache::cached_regex(
        r#"(?is)\b(?:int|Integer)\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*[^;]{0,400}?(?:func_74762_e|getInt)\s*\(\s*"([^"]+)"\s*\)"#
    ).ok()?;
    for capture in tag_declarations.captures_iter(&method_body) {
        if let (Some(variable), Some(tag)) = (capture.get(1), capture.get(2)) {
            integer_tags.insert(variable.as_str().to_owned(), tag.as_str().to_owned());
        }
    }

    let if_pattern = crate::parsing::regex_cache::cached_regex(r"(?is)\bif\s*\(").ok()?;
    let condition_pattern = crate::parsing::regex_cache::cached_regex(
        r"(?is)^\s*([A-Za-z_$][A-Za-z0-9_$]*)\s*(>=|<=|==|!=|>|<)\s*(-?\d+)\s*$"
    ).ok()?;
    let reset_pattern = crate::parsing::regex_cache::cached_regex(
        r#"(?is)(?:func_74768_a|putInt|setInteger)\s*\(\s*"([^"]+)"\s*,\s*0\s*\)"#
    ).ok()?;
    let upgraded_pattern = crate::parsing::regex_cache::cached_regex(r"(?is)\.\s*setUpgraded\s*\(\s*\)").ok()?;

    for matched in if_pattern.find_iter(&method_body) {
        let Some((when_true, body_end)) = source_if_branch(&method_body, matched.start()) else {
            continue;
        };
        let Some(when_false) = source_else_branch(&method_body, body_end) else {
            continue;
        };
        let true_class = single_branch_projectile_class(&when_true);
        let false_class = single_branch_projectile_class(&when_false);
        if true_class.is_none() && false_class.is_none() {
            continue;
        }

        let Some(condition_open) = method_body[matched.start()..].find('(')
            .map(|offset| matched.start() + offset) else { continue; };
        let Ok((condition_text, _)) = crate::source::java::extract_balanced(
            &method_body, condition_open, '(', ')'
        ) else { continue; };
        let Some(condition_match) = condition_pattern.captures(&condition_text) else {
            continue;
        };
        let Some(variable) = condition_match.get(1).map(|value| value.as_str()) else {
            continue;
        };
        let Some(tag) = integer_tags.get(variable).cloned() else {
            continue;
        };
        let Some(operator) = condition_match.get(2).map(|value| value.as_str().to_owned()) else {
            continue;
        };
        let Some(value) = condition_match.get(3).and_then(|value| value.as_str().parse::<i32>().ok()) else {
            continue;
        };

        let true_projectile = if let Some(class_name) = true_class.as_ref() {
            let Some(projectile) = projectiles.iter().find(|projectile| {
                projectile.class_name.rsplit(['/', '.']).next().unwrap_or(&projectile.class_name)
                    == class_name
            }) else { continue; };
            Some(projectile)
        } else {
            None
        };
        let false_projectile = if let Some(class_name) = false_class.as_ref() {
            let Some(projectile) = projectiles.iter().find(|projectile| {
                projectile.class_name.rsplit(['/', '.']).next().unwrap_or(&projectile.class_name)
                    == class_name
            }) else { continue; };
            Some(projectile)
        } else {
            None
        };
        if true_projectile.is_some() && false_projectile.is_some()
            && true_projectile.map(|p| &p.id) == false_projectile.map(|p| &p.id) {
            continue;
        }

        let condition = LauncherProjectileCondition { tag, operator, value };
        let true_reset = reset_pattern.captures(&when_true)
            .and_then(|capture| capture.get(1))
            .map(|value| value.as_str().to_owned())
            .filter(|tag| tag == &condition.tag);
        let false_reset = reset_pattern.captures(&when_false)
            .and_then(|capture| capture.get(1))
            .map(|value| value.as_str().to_owned())
            .filter(|tag| tag == &condition.tag);

        match (true_projectile, false_projectile) {
            (Some(true_projectile), Some(false_projectile)) => {
                return Some(vec![
                    LauncherProjectileVariant {
                        projectile: true_projectile,
                        upgraded: upgraded_pattern.is_match(&when_true),
                        condition: Some(condition),
                        reset_essence_tag: true_reset,
                    },
                    LauncherProjectileVariant {
                        projectile: false_projectile,
                        upgraded: upgraded_pattern.is_match(&when_false),
                        condition: None,
                        reset_essence_tag: false_reset,
                    },
                ]);
            }
            (Some(projectile), None) => {
                return Some(vec![LauncherProjectileVariant {
                    projectile,
                    upgraded: upgraded_pattern.is_match(&when_true),
                    condition: Some(condition),
                    reset_essence_tag: true_reset,
                }]);
            }
            (None, Some(projectile)) => {
                let inverted_operator = match condition.operator.as_str() {
                    "==" => "!=",
                    "!=" => "==",
                    ">=" => "<",
                    "<=" => ">",
                    ">" => "<=",
                    "<" => ">=",
                    _ => continue,
                };
                return Some(vec![LauncherProjectileVariant {
                    projectile,
                    upgraded: upgraded_pattern.is_match(&when_false),
                    condition: Some(LauncherProjectileCondition {
                        tag: condition.tag,
                        operator: inverted_operator.to_owned(),
                        value: condition.value,
                    }),
                    reset_essence_tag: false_reset,
                }]);
            }
            (None, None) => continue,
        }
    }
    None
}


fn compiled_integer_local_load(instruction: &crate::bytecode::Instruction) -> Option<u16> {
    match instruction.opcode {
        0x15 => instruction.operands.first().map(|local| *local as u16),
        0x1a..=0x1d => Some((instruction.opcode - 0x1a) as u16),
        _ => None,
    }
}

fn compiled_integer_local_store(instruction: &crate::bytecode::Instruction) -> Option<u16> {
    match instruction.opcode {
        0x36 => instruction.operands.first().map(|local| *local as u16),
        0x3b..=0x3e => Some((instruction.opcode - 0x3b) as u16),
        _ => None,
    }
}

fn compiled_fallthrough_comparison(opcode: u8) -> Option<&'static str> {
    match opcode {
        0x9f => Some("!="), // if_icmpeq branches away
        0xa0 => Some("=="), // if_icmpne branches away
        0xa1 => Some(">="), // if_icmplt branches away
        0xa2 => Some("<"),  // if_icmpge branches away
        0xa3 => Some("<="), // if_icmpgt branches away
        0xa4 => Some(">"),  // if_icmple branches away
        _ => None,
    }
}

fn compiled_branch_target(instruction: &crate::bytecode::Instruction) -> Option<usize> {
    if instruction.operands.len() < 2 {
        return None;
    }
    let displacement = i16::from_be_bytes([instruction.operands[0], instruction.operands[1]]) as isize;
    (instruction.offset as isize).checked_add(displacement)
        .and_then(|target| usize::try_from(target).ok())
}

fn compiled_branch_reset_tag(
    class: &crate::bytecode::ClassFile,
    instructions: &[crate::bytecode::Instruction],
    start: usize,
    end: usize,
    wanted_tag: &str,
) -> Option<String> {
    for (index, instruction) in instructions.iter().enumerate().filter(|(_, instruction)| {
        instruction.offset >= start && instruction.offset < end
    }) {
        let Some((_, name, _)) = compiled_instruction_member(class, instruction) else {
            continue;
        };
        if !matches!(name.as_str(), "func_74768_a" | "putInt" | "setInteger") {
            continue;
        }
        let value = index.checked_sub(1)
            .and_then(|previous| instructions.get(previous))
            .and_then(|previous| compiled_instruction_number(class, previous));
        if value != Some(0.0) {
            continue;
        }
        let tag = instructions[..index].iter().rev().take(4)
            .find_map(|previous| compiled_instruction_string(class, previous))?;
        if tag == wanted_tag {
            return Some(tag);
        }
    }
    None
}

fn compiled_branch_upgrades_projectile(
    class: &crate::bytecode::ClassFile,
    instructions: &[crate::bytecode::Instruction],
    projectile: &ProjectileRecord,
) -> bool {
    let wanted = projectile.class_name.rsplit(['/', '.']).next().unwrap_or(&projectile.class_name);
    instructions.iter().any(|instruction| {
        compiled_instruction_member(class, instruction).is_some_and(|(owner, name, _)| {
            name == "setUpgraded"
                && owner.rsplit('/').next().unwrap_or(&owner) == wanted
        })
    })
}

/// Recover one two-way integer threshold selection from compiled item-use
/// bytecode. It intentionally accepts only adjacent local/constant comparisons
/// and exactly two registered projectile constructors, rejecting ambiguous CFGs.
fn compiled_launcher_projectile_variants<'a>(
    item: &ItemRecord,
    projectiles: &'a [ProjectileRecord],
    class_files: &BTreeMap<String, PathBuf>,
) -> Option<Vec<LauncherProjectileVariant<'a>>> {
    let path = compiled_class_path(class_files, &item.class_name)?;
    let bytes = fs::read(path).ok()?;
    let class = crate::bytecode::ClassFile::parse(&bytes).ok()?;
    let use_method_names = ["func_77659_a", "onItemRightClick", "use", "useItem"];
    let linked = projectiles.iter().filter(|projectile| {
        projectile.bound_items.iter().any(|bound| bound == &item.id)
            || projectile.primary_bound_items.iter().any(|bound| bound == &item.id)
    }).collect::<Vec<_>>();
    if linked.len() != 2 || linked[0].id == linked[1].id {
        return None;
    }

    for method in class.methods.iter().filter(|method| {
        use_method_names.contains(&method.name.as_str())
    }) {
        let Some(code) = method.code.as_ref() else { continue; };
        let Ok(instructions) = crate::bytecode::decode_instructions(&code.code) else {
            continue;
        };

        let mut integer_tag_locals = BTreeMap::<u16, String>::new();
        for (index, instruction) in instructions.iter().enumerate() {
            let Some((_, name, _)) = compiled_instruction_member(&class, instruction) else {
                continue;
            };
            if !matches!(name.as_str(), "func_74762_e" | "getInt") {
                continue;
            }
            let tag = instructions[..index].iter().rev().take(4)
                .find_map(|previous| compiled_instruction_string(&class, previous));
            let local = instructions.iter().skip(index + 1).take(3)
                .find_map(compiled_integer_local_store);
            if let (Some(tag), Some(local)) = (tag, local) {
                integer_tag_locals.insert(local, tag);
            }
        }

        let constructors = instructions.iter().filter_map(|instruction| {
            if instruction.opcode != 0xbb || instruction.operands.len() < 2 {
                return None;
            }
            let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            let class_name = class.class_name(index)?;
            let projectile = linked.iter().copied().find(|projectile| {
                projectile.class_name.rsplit(['/', '.']).next()
                    == class_name.rsplit('/').next()
            })?;
            Some((instruction.offset, projectile))
        }).collect::<Vec<_>>();
        if constructors.len() != 2 || constructors[0].1.id == constructors[1].1.id {
            continue;
        }

        for (index, branch) in instructions.iter().enumerate() {
            let Some(operator) = compiled_fallthrough_comparison(branch.opcode) else {
                continue;
            };
            let Some(target) = compiled_branch_target(branch) else {
                continue;
            };
            if target <= branch.offset {
                continue;
            }
            let Some(load) = index.checked_sub(2).and_then(|previous| instructions.get(previous)) else {
                continue;
            };
            let Some(constant) = index.checked_sub(1).and_then(|previous| instructions.get(previous)) else {
                continue;
            };
            let Some(local) = compiled_integer_local_load(load) else {
                continue;
            };
            let Some(tag) = integer_tag_locals.get(&local).cloned() else {
                continue;
            };
            let Some(value) = compiled_instruction_number(&class, constant)
                .filter(|value| value.is_finite() && value.fract() == 0.0
                    && *value >= i32::MIN as f64 && *value <= i32::MAX as f64)
                .map(|value| value as i32) else {
                continue;
            };

            let fallthrough = constructors.iter().find(|(offset, _)| {
                *offset > branch.offset && *offset < target
            }).copied();
            let taken = constructors.iter().find(|(offset, _)| *offset >= target).copied();
            let (Some((fallthrough_offset, fallthrough_projectile)),
                Some((taken_offset, taken_projectile))) = (fallthrough, taken) else {
                continue;
            };
            if fallthrough_projectile.id == taken_projectile.id {
                continue;
            }

            let reset_essence_tag = compiled_branch_reset_tag(
                &class, &instructions, branch.offset.saturating_add(1),
                fallthrough_offset, &tag
            );
            return Some(vec![
                LauncherProjectileVariant {
                    projectile: fallthrough_projectile,
                    upgraded: compiled_branch_upgrades_projectile(
                        &class, &instructions, fallthrough_projectile
                    ),
                    condition: Some(LauncherProjectileCondition {
                        tag: tag.clone(),
                        operator: operator.to_owned(),
                        value,
                    }),
                    reset_essence_tag,
                },
                LauncherProjectileVariant {
                    projectile: taken_projectile,
                    upgraded: compiled_branch_upgrades_projectile(
                        &class, &instructions, taken_projectile
                    ),
                    condition: None,
                    reset_essence_tag: compiled_branch_reset_tag(
                        &class, &instructions, taken_offset, usize::MAX, &tag
                    ),
                },
            ]);
        }
    }
    None
}

fn launcher_variant_launch_code(
    item: &ItemRecord,
    profile: &ProjectileLaunchProfile,
    variants: &[LauncherProjectileVariant<'_>],
    form_setup: &str,
) -> String {
    let pitch_offset = crate::targets::neoforge::v1_21_1::runtime::java::java_float_literal(
        profile.pitch_offset
    );
    let render_branch = |variant: &LauncherProjectileVariant<'_>, indent: &str| {
        let projectile = variant.projectile;
        let class_name = generated_projectile_class(projectile);
        let entity_field = projectile_entity_field(projectile);
        let mut code = String::new();
        if let Some(tag) = variant.reset_essence_tag.as_deref() {
            code.push_str(&format!(
                "{indent}CompoundTag branchState = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();\n{indent}branchState.putInt({}, 0);\n{indent}stack.set(DataComponents.CUSTOM_DATA, CustomData.of(branchState));\n",
                java_string_literal(tag)
            ));
        }
        code.push_str(&format!(
            "{indent}for (int shot = 0; shot < {}; shot++) {{\n{indent}    {class_name} projectile = new {class_name}(\n{indent}        ModEntities.{entity_field}.get(), player, level\n{indent}    );\n",
            profile.shot_count
        ));
        if variant.upgraded {
            code.push_str(&format!("{indent}    projectile.setUpgraded();\n"));
        }
        if let Some(returning) = projectile.impact.as_ref()
            .and_then(|impact| impact.return_behavior.as_ref()) {
            code.push_str(&format!(
                "{indent}    projectile.setReturnItem({});\n",
                java_string_literal(&item.id)
            ));
            code.push_str(&format!(
                "{indent}    projectile.setReturnStackId(stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag().getString({}));\n",
                java_string_literal("modport_return_id")
            ));
            if let Some(tag) = returning.essence_tag.as_deref() {
                code.push_str(&format!(
                    "{indent}    projectile.setEssence(stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag().getInt({}));\n",
                    java_string_literal(tag)
                ));
            }
        }
        if profile.split_on_launch && projectile.impact.as_ref()
            .is_some_and(|impact| impact.split_behavior.is_some()) {
            code.push_str(&format!("{indent}    projectile.setSplitting();\n"));
        }
        if !form_setup.is_empty() {
            code.push_str(&format!("{indent}    {form_setup}\n"));
        }
        code.push_str(&format!(
            // Projectile.shootFromRotation already adds the shooter's motion,
            // matching legacy EntityThrowable.func_184538_a. Do not add it again.
            "{indent}    projectile.shootFromRotation(\n{indent}        player, player.getXRot(), player.getYRot(), {pitch_offset}, {}F, {}F\n{indent}    );\n{indent}    projectile.hasImpulse = true;\n{indent}    level.addFreshEntity(projectile);\n{indent}}}\n",
            profile.velocity, profile.inaccuracy
        ));
        code
    };

    if variants.len() <= 1 {
        let variant = variants.first().expect("launcher always has a projectile variant");
        if let Some(condition) = variant.condition.as_ref() {
            let mut code = format!(
                "            int launchVariantValue = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag().getInt({});\n            if (launchVariantValue {} {}) {{\n",
                java_string_literal(&condition.tag), condition.operator, condition.value
            );
            code.push_str(&render_branch(variant, "                "));
            code.push_str("            }\n");
            return code;
        }
        return render_branch(variant, "            ");
    }
    let condition = variants[0].condition.as_ref()
        .expect("multi-projectile source variant has a selector condition");
    let mut code = format!(
        "            int launchVariantValue = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag().getInt({});\n            if (launchVariantValue {} {}) {{\n",
        java_string_literal(&condition.tag), condition.operator, condition.value
    );
    code.push_str(&render_branch(&variants[0], "                "));
    code.push_str("            } else {\n");
    code.push_str(&render_branch(&variants[1], "                "));
    code.push_str("            }\n");
    code
}

pub(super) fn generate_projectile_launcher_java(
    package: &str,
    class_name: &str,
    item: &ItemRecord,
    projectile: &ProjectileRecord,
) -> String {
    let profile = projectile_launch_profile(&item.id, &item.source_text);
    generate_projectile_launcher_java_with_profile(
        package, class_name, item, projectile, &profile
    )
}

pub(super) fn generate_projectile_launcher_java_with_classes(
    package: &str,
    class_name: &str,
    item: &ItemRecord,
    projectile: &ProjectileRecord,
    class_files: &BTreeMap<String, PathBuf>,
) -> String {
    let has_source_use_hook = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(?:func_77659_a|onItemRightClick|use|chargeStart)\s*\("
    ).is_ok_and(|pattern| pattern.is_match(&item.source_text));
    let source_profile = projectile_launch_profile(&item.id, &item.source_text);
    let profile = if has_source_use_hook {
        source_profile
    } else {
        compiled_projectile_launch_profile(&item.class_name, class_files)
            .unwrap_or(source_profile)
    };
    generate_projectile_launcher_java_with_profile(
        package, class_name, item, projectile, &profile
    )
}

pub(super) fn generate_projectile_launcher_java_for_item_with_projectiles(
    package: &str,
    class_name: &str,
    item: &ItemRecord,
    primary_projectile: &ProjectileRecord,
    projectiles: &[ProjectileRecord],
    class_files: &BTreeMap<String, PathBuf>,
) -> String {
    let has_source_use_hook = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(?:func_77659_a|onItemRightClick|use|chargeStart)\s*\("
    ).is_ok_and(|pattern| pattern.is_match(&item.source_text));
    let source_profile = projectile_launch_profile(&item.id, &item.source_text);
    let mut profile = if has_source_use_hook {
        source_profile
    } else {
        compiled_projectile_launch_profile(&item.class_name, class_files)
            .unwrap_or(source_profile)
    };
    let recovered = source_launcher_projectile_variants(item, projectiles)
        .or_else(|| compiled_launcher_projectile_variants(item, projectiles, class_files));
    let variants = recovered.unwrap_or_else(|| vec![LauncherProjectileVariant {
        projectile: primary_projectile,
        upgraded: profile.upgraded,
        condition: None,
        reset_essence_tag: None,
    }]);
    if variants.len() > 1 {
        // Upgrade semantics belong only to the source branch that calls setUpgraded().
        profile.upgraded = false;
    }
    generate_projectile_launcher_java_with_variants_and_parent(
        package,
        class_name,
        item,
        primary_projectile,
        &profile,
        "Item",
        "Item.Properties properties",
        "super(properties);",
        "",
        &variants,
    )
}

pub(super) fn generate_projectile_launcher_java_with_profile(
    package: &str,
    class_name: &str,
    item: &ItemRecord,
    projectile: &ProjectileRecord,
    profile: &ProjectileLaunchProfile,
) -> String {
    generate_projectile_launcher_java_with_profile_and_parent(
        package,
        class_name,
        item,
        projectile,
        profile,
        "Item",
        "Item.Properties properties",
        "super(properties);",
        "",
    )
}

pub(super) fn generate_projectile_launcher_java_with_profile_and_parent(
    package: &str,
    class_name: &str,
    item: &ItemRecord,
    projectile: &ProjectileRecord,
    profile: &ProjectileLaunchProfile,
    parent_class: &str,
    constructor_parameters: &str,
    constructor_body: &str,
    parent_imports: &str,
) -> String {
    let variant = LauncherProjectileVariant {
        projectile,
        upgraded: profile.upgraded,
        condition: None,
        reset_essence_tag: None,
    };
    generate_projectile_launcher_java_with_variants_and_parent(
        package, class_name, item, projectile, profile, parent_class,
        constructor_parameters, constructor_body, parent_imports, &[variant]
    )
}

fn generate_projectile_launcher_java_with_variants_and_parent(
    package: &str,
    class_name: &str,
    item: &ItemRecord,
    projectile: &ProjectileRecord,
    profile: &ProjectileLaunchProfile,
    parent_class: &str,
    constructor_parameters: &str,
    constructor_body: &str,
    parent_imports: &str,
    variants: &[LauncherProjectileVariant<'_>],
) -> String {
    let projectile_imports = {
        let mut class_names = BTreeSet::new();
        variants.iter().filter_map(|variant| {
            let class_name = generated_projectile_class(variant.projectile);
            class_names.insert(class_name.clone()).then_some(class_name)
        }).map(|class_name| format!("import {package}.entity.{class_name};\n"))
            .collect::<Vec<_>>().join("")
    };
    let components: Vec<String> = item.lore.iter()
        .flat_map(|line| lore_component_expressions(line))
        .collect();
    let has_ammo = profile.ammo_tag.is_some() && profile.maximum_ammo.is_some();
    let has_boolean_mode = profile.boolean_mode_tag.is_some();
    let has_integer_mode = profile.integer_mode_tag.is_some();
    let has_mode_state = has_boolean_mode || has_integer_mode;
    let has_variant_selection = variants.len() > 1
        || variants.iter().any(|variant| variant.condition.is_some());
    let selection_type_tag = projectile_selection_type_tag(&item.source_text);
    let has_selection_type = selection_type_tag.is_some();
    let return_behavior = variants.iter().find_map(|variant| {
        variant.projectile.impact.as_ref().and_then(|impact| impact.return_behavior.as_ref())
    });
    let has_return_state = return_behavior.is_some();
    let ammo_import = if has_ammo || has_return_state || has_selection_type || has_mode_state || has_variant_selection {
        let mut imports = "import net.minecraft.nbt.CompoundTag;\nimport net.minecraft.core.component.DataComponents;\nimport net.minecraft.world.item.component.CustomData;\n".to_owned();
        if has_return_state || has_mode_state {
            imports.push_str("import net.minecraft.world.item.component.CustomModelData;\n");
        }
        imports
    } else { String::new() };
    let mut mode_state_setup = String::new();
    if let Some(tag) = profile.boolean_mode_tag.as_deref() {
        let default_value = if profile.boolean_mode_default.unwrap_or(false) { "true" } else { "false" };
        mode_state_setup.push_str(&format!(
            "            boolean modeEnabled = modeData.contains({tag}) ? !modeData.getBoolean({tag}) : {default_value};\n            modeData.putBoolean({tag}, modeEnabled);\n            stack.set(DataComponents.CUSTOM_MODEL_DATA, new CustomModelData(modeEnabled ? 2 : 1));\n",
            tag=java_string_literal(tag), default_value=default_value
        ));
    }
    if let Some(tag) = profile.integer_mode_tag.as_deref() {
        let wrap_code = profile.integer_mode_wrap.map(|(bound, inclusive)| {
            let upper = if inclusive { bound.saturating_sub(1) } else { bound };
            let op = if inclusive { ">=" } else { ">" };
            format!("            if (modeValue {op} {bound}) modeValue = 0;\n            if (modeValue < 0) modeValue = {upper};\n",
                op=op, bound=bound, upper=upper)
        }).unwrap_or_default();
        mode_state_setup.push_str(&format!(
            "            int modeValue = modeData.getInt({tag}) + ({step});\n{wrap_code}            modeData.putInt({tag}, modeValue);\n            stack.set(DataComponents.CUSTOM_MODEL_DATA, new CustomModelData(modeValue + 1));\n",
            tag=java_string_literal(tag), step=profile.integer_mode_step, wrap_code=wrap_code
        ));
    }
    let mode_toggle_before_launch = if profile.mode_requires_sneaking && has_mode_state {
        format!(
            "        if (player.isShiftKeyDown()) {{\n            if (!level.isClientSide) {{\n                CompoundTag modeData = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();\n{mode_state_setup}                stack.set(DataComponents.CUSTOM_DATA, CustomData.of(modeData));\n            }}\n            return InteractionResultHolder.sidedSuccess(stack, level.isClientSide());\n        }}\n",
            mode_state_setup=mode_state_setup
        )
    } else { String::new() };
    let mode_state_in_launch = if has_mode_state && !profile.mode_requires_sneaking {
        format!(
            "            CompoundTag modeData = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();\n{mode_state_setup}            stack.set(DataComponents.CUSTOM_DATA, CustomData.of(modeData));\n",
            mode_state_setup=mode_state_setup
        )
    } else { String::new() };
    let activation_guard = if profile.requires_bar_hidden {
        "        if (this.isBarVisible(stack)) return InteractionResultHolder.fail(stack);\n"
    } else { "" };
    let consume_one = if profile.consume_one_on_use && !has_ammo {
        "            stack.shrink(1);\n"
    } else { "" };
    let boolean_mode_hover = profile.boolean_mode_tag.as_deref().map(|tag| format!(
        "        tooltipComponents.add(Component.literal(\"Mode: \" + (modeTooltipData.getBoolean({}) ? \"Enabled\" : \"Disabled\")));\n",
        java_string_literal(tag)
    )).unwrap_or_default();
    let integer_mode_hover = profile.integer_mode_tag.as_deref().map(|tag| format!(
        "        tooltipComponents.add(Component.literal(\"Mode: \" + modeTooltipData.getInt({})));\n",
        java_string_literal(tag)
    )).unwrap_or_default();
    let return_state_setup = if let Some(return_profile) = return_behavior {
        let tag = java_string_literal(&return_profile.item_lock_tag);
        format!(r#"            CompoundTag weaponState = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
            if (!weaponState.contains({tag})) weaponState.putInt({tag}, 0);
            if (weaponState.getInt({tag}) != 0) return InteractionResultHolder.fail(stack);
            weaponState.putInt({tag}, 1);
            weaponState.putString("modport_return_id", java.util.UUID.randomUUID().toString());
            stack.set(DataComponents.CUSTOM_DATA, CustomData.of(weaponState));
            stack.set(DataComponents.CUSTOM_MODEL_DATA, new CustomModelData(1));
"#)
    } else { String::new() };
    let (ammo_setup, ammo_consume, ammo_hover) = if let (Some(tag), Some(maximum)) =
        (profile.ammo_tag.as_deref(), profile.maximum_ammo) {
        let tag = tag.replace('\\', "\\\\").replace('"', "\\\"");
        (
            format!(r#"            CompoundTag ammoData = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
            if (!ammoData.contains("{tag}")) ammoData.putInt("{tag}", {maximum});
            int ammoRemaining = ammoData.getInt("{tag}");
            if (ammoRemaining <= 0) {{
                stack.shrink(1);
                return InteractionResultHolder.fail(stack);
            }}
            ammoData.putInt("{tag}", ammoRemaining - 1);
            stack.set(DataComponents.CUSTOM_DATA, CustomData.of(ammoData));
            boolean consumeExhaustedStack = ammoRemaining <= 1;
"#),
            "            if (consumeExhaustedStack) stack.shrink(1);\n".to_owned(),
            format!(r#"
        CompoundTag ammoTooltipData = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
        if (ammoTooltipData.contains("{tag}")) {{
            tooltipComponents.add(Component.literal("{tag} Remaining: " + ammoTooltipData.getInt("{tag}"))
                .withStyle(ChatFormatting.RED));
        }}
"#)
        )
    } else {
        (String::new(), String::new(), String::new())
    };
    let mut source = format!(r#"package {package}.item;

import java.util.List;
{projectile_imports}import {package}.registry.ModEntities;
{parent_imports}{ammo_import}import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.InteractionResultHolder;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.level.Level;

public class {class_name} extends {parent_class} {{
"#, ammo_import=ammo_import, parent_imports=parent_imports, parent_class=parent_class);
    if !components.is_empty() {
        source.push_str("    private static final List<Component> LEGACY_LORE = List.of(\n");
        for (index, component) in components.iter().enumerate() {
            source.push_str(&format!(
                "        {component}{}\n",
                if index + 1 == components.len() { "" } else { "," }
            ));
        }
        source.push_str("    );\n");
    }
    let form_setup = profile.random_weapon_form_bound
        .map(|bound| format!("projectile.setWeaponForm(level.getRandom().nextInt({bound}));"))
        .or_else(|| profile.weapon_form.map(|form| format!("projectile.setWeaponForm({form});")))
        .or_else(|| selection_type_tag.as_deref().map(|tag| format!(
            "projectile.setWeaponForm(stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag().getInt({}));",
            java_string_literal(tag)
        )))
        .or_else(|| profile.integer_mode_tag.as_deref().map(|tag| format!(
            "projectile.setWeaponForm(stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag().getInt({}));",
            java_string_literal(tag)
        )))
        .unwrap_or_default();
    // Keep launch parameters shared, but preserve branch-local entity classes,
    // upgrade flags, return metadata and stack resets.
    let variant_launch_code = launcher_variant_launch_code(item, profile, variants, &form_setup);
    source.push_str(&format!(r#"
    public {class_name}({constructor_parameters}) {{
        {constructor_body}
    }}

    @Override
    public InteractionResultHolder<ItemStack> use(Level level, Player player, InteractionHand hand) {{
        ItemStack stack = player.getItemInHand(hand);
{activation_guard}        if ({cooldown_ticks} > 0 && player.getCooldowns().isOnCooldown(this)) {{
            return InteractionResultHolder.fail(stack);
        }}
{mode_toggle_before_launch}        if (!level.isClientSide) {{
{mode_state_in_launch}
{return_state_setup}{ammo_setup}{variant_launch_code}
{ammo_consume}{consume_one}            if ({cooldown_ticks} > 0) {{
                player.getCooldowns().addCooldown(this, {cooldown_ticks});
            }}
        }}
        return InteractionResultHolder.sidedSuccess(stack, level.isClientSide());
    }}
"#,
        cooldown_ticks=profile.cooldown_ticks,
        return_state_setup=return_state_setup,
        ammo_setup=ammo_setup,
        variant_launch_code=variant_launch_code,
        ammo_consume=ammo_consume,
        activation_guard=activation_guard,
        mode_toggle_before_launch=mode_toggle_before_launch,
        mode_state_in_launch=mode_state_in_launch,
        consume_one=consume_one
    ));
    if !components.is_empty() || has_ammo || has_mode_state {
        source.push_str(r#"
    @Override
    public void appendHoverText(
        ItemStack stack,
        Item.TooltipContext context,
        List<Component> tooltipComponents,
        TooltipFlag tooltipFlag
    ) {
        super.appendHoverText(stack, context, tooltipComponents, tooltipFlag);
"#);
        if !components.is_empty() {
            source.push_str("        tooltipComponents.addAll(LEGACY_LORE);\n");
        }
        source.push_str(&ammo_hover);
        if has_mode_state {
            source.push_str("        CompoundTag modeTooltipData = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();\n");
            source.push_str(&boolean_mode_hover);
            source.push_str(&integer_mode_hover);
        }
        source.push_str("    }\n");
    }
    source.push_str("}\n");
    source
}


pub(super) fn generate_tool_projectile_launcher_java_with_classes(
    package: &str,
    class_name: &str,
    tool: &ToolRecord,
    projectile: &ProjectileRecord,
    class_files: &BTreeMap<String, PathBuf>,
) -> String {
    let has_source_use_hook = crate::parsing::regex_cache::cached_regex(
        r"(?is)\b(?:func_77659_a|onItemRightClick|use|chargeStart)\s*\("
    ).is_ok_and(|pattern| pattern.is_match(&tool.source_text));
    let source_profile = projectile_launch_profile(&tool.id, &tool.source_text);
    let profile = if has_source_use_hook {
        source_profile
    } else {
        compiled_projectile_launch_profile(&tool.class_name, class_files)
            .unwrap_or(source_profile)
    };
    let item = ItemRecord {
        id: tool.id.clone(),
        class_name: tool.class_name.clone(),
        source_path: tool.source_path.clone(),
        source_text: tool.source_text.clone(),
        stack_size: 1,
        kind: "tool".to_owned(),
        lore: tool.lore.clone(),
        projectile_entity: Some(projectile.id.clone()),
        food: None,
        durability: Some(tool.durability),
        rarity: None,
        fire_resistant: false,
        craft_remainder: None,
        no_repair: false,
        warnings: tool.warnings.clone(),
    };
    let parent_class = generated_tool_item_type(tool);
    let tiered = matches!(tool.kind.as_str(), "Sword" | "Axe" | "Pickaxe" | "Shovel" | "Hoe");
    let (constructor_parameters, constructor_body) = if tiered {
        ("Tier tier, Item.Properties properties", "super(tier, properties);")
    } else {
        ("Item.Properties properties", "super(properties);")
    };
    let mut parent_imports = format!("import net.minecraft.world.item.{parent_class};\n");
    if tiered {
        parent_imports.push_str("import net.minecraft.world.item.Tier;\n");
    }
    generate_projectile_launcher_java_with_profile_and_parent(
        package,
        class_name,
        &item,
        projectile,
        &profile,
        parent_class,
        constructor_parameters,
        constructor_body,
        &parent_imports,
    )
}


pub(super) fn generate_projectile_return_methods(projectile: &ProjectileRecord) -> String {
    let Some(impact) = projectile.impact.as_ref() else { return String::new(); };
    let Some(profile) = impact.return_behavior.as_ref() else { return String::new(); };
    let homing_tick_call = if impact.homing_behavior.is_some() {
        "        if (!this.level().isClientSide() && !this.modportReturning) tickHoming();\n"
    } else {
        ""
    };
    let has_sequential_chain = projectile.impact.as_ref().is_some_and(|impact| {
        impact.accumulate_pierced_targets && !impact.block_impact_only
            && impact.area_radius.is_some()
    });
    let chain_tick_call = if has_sequential_chain {
        "        if (!this.level().isClientSide() && !this.modportReturning) this.tickSequentialChain();\n"
    } else {
        ""
    };
    let timeout_return = profile.flight_timeout_ticks.map(|timeout| {
        format!("            if (!this.modportReturning && this.tickCount > {timeout}) beginReturning();\n")
    }).unwrap_or_default();
    let mut items = projectile.bound_items.clone();
    if items.is_empty() {
        if let Some(item) = projectile.bound_item.as_ref() { items.push(item.clone()); }
    }
    items.sort();
    items.dedup();
    let item_cases = items.iter().map(|id| {
        let field = java_field_name(id, "ITEM");
        format!("            case {} -> ModItems.{}.get();\n",
            java_string_literal(id), field)
    }).collect::<Vec<_>>().join("");
    let default_item = items.first().map(|id| {
        format!("ModItems.{}.get()", java_field_name(id, "ITEM"))
    }).unwrap_or_else(|| if projectile.is_arrow { "Items.ARROW".to_owned() } else { "Items.ENDER_PEARL".to_owned() });

    let tag = java_string_literal(&profile.item_lock_tag);
    let save_essence = profile.essence_tag.as_deref().map(|key| {
        format!("        data.putInt({}, this.getEssence());\n", java_string_literal(key))
    }).unwrap_or_default();
    let essence_methods = if profile.essence_tag.is_some() {
        r#"
    public int getEssence() {
        return this.getPersistentData().getInt("modport_essence");
    }
    public void setEssence(int essence) {
        this.getPersistentData().putInt("modport_essence", Math.max(0, essence));
    }
"#
    } else { "" };

    format!(r#"    private boolean modportReturning = false;
    private float modportReturnSpeed = {initial_speed}F;

    public void setReturnItem(String itemId) {{
        this.getPersistentData().putString("modport_return_item", itemId);
    }}

    public void setReturnStackId(String stackId) {{
        this.getPersistentData().putString("modport_return_stack_id", stackId);
    }}

    private Item getReturnItem() {{
        return switch (this.getPersistentData().getString("modport_return_item")) {{
{item_cases}            default -> {default_item};
        }};
    }}

    private void beginReturning() {{
        this.modportReturning = true;
        this.setNoGravity(true);
        this.noPhysics = true;
        this.setDeltaMovement(0.0D, 0.0D, 0.0D);
    }}

    private void restoreReturnedStack(ItemStack stack) {{
        CompoundTag data = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
        data.putInt({tag}, 0);
        data.remove("modport_return_id");
{save_essence}        stack.set(DataComponents.CUSTOM_DATA, CustomData.of(data));
        stack.set(DataComponents.CUSTOM_MODEL_DATA, new CustomModelData(0));
    }}

    private void finishReturn(Player player) {{
        boolean restored = false;
        String returnStackId = this.getPersistentData().getString("modport_return_stack_id");
        // A thrown stack may only be restored once. If overlapping or duplicated
        // projectiles share an identity, the first return wins and later ones
        // must not manufacture fallback copies after the original is unlocked.
        if (returnStackId.isEmpty()) {{
            this.discard();
            return;
        }}
        CompoundTag receipts = player.getPersistentData().getCompound("modport_return_receipts");
        long now = this.level().getGameTime();
        java.util.ArrayList<String> expiredReceipts = new java.util.ArrayList<>();
        for (String receiptId : receipts.getAllKeys()) {{
            if (now - receipts.getLong(receiptId) > 1200L) expiredReceipts.add(receiptId);
        }}
        for (String receiptId : expiredReceipts) receipts.remove(receiptId);
        if (receipts.contains(returnStackId)) {{
            player.getPersistentData().put("modport_return_receipts", receipts);
            this.discard();
            return;
        }}
        for (int slot = 0; slot < player.getInventory().getContainerSize(); slot++) {{
            ItemStack existing = player.getInventory().getItem(slot);
            String existingReturnId = existing.isEmpty() ? ""
                : existing.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY)
                    .copyTag().getString("modport_return_id");
            if (existing.is(getReturnItem()) && returnStackId.equals(existingReturnId)) {{
                restoreReturnedStack(existing);
                restored = true;
                break;
            }}
        }}
        // Commit the receipt only after locating and unlocking the original stack.
        // Never manufacture a replacement: its enchantments, upgrades and custom
        // data belong to that original ItemStack.
        if (restored) {{
            receipts.putLong(returnStackId, now);
            player.getPersistentData().put("modport_return_receipts", receipts);
        }}
        this.discard();
    }}

    private void tickReturning() {{
        if (!(this.getOwner() instanceof Player player) || !player.isAlive()) {{
            this.discard();
            return;
        }}
        Vec3 destination = player.position().add(0.0D, player.getBbHeight() / 1.5D, 0.0D);
        Vec3 difference = destination.subtract(this.position());
        if (difference.length() <= {distance}D) {{
            finishReturn(player);
            return;
        }}
        this.setDeltaMovement(difference.normalize().scale(this.modportReturnSpeed));
        this.setNoGravity(true);
        this.noPhysics = true;
        this.modportReturnSpeed = Math.min({max_speed}F,
            this.modportReturnSpeed + {increment}F);
        this.hasImpulse = true;
    }}

    @Override
    public void tick() {{
        if (!this.level().isClientSide() && this.modportLifetimeExpired()) {{
            if (this.getOwner() instanceof Player player) finishReturn(player);
            else this.discard();
            return;
        }}
        if (!this.level().isClientSide() && this.modportReturning) {{
            tickReturning();
            if (this.isRemoved()) return;
        }}
        super.tick();
{chain_tick_call}{homing_tick_call}        if (!this.level().isClientSide()) {{
{timeout_return}            if (this.modportReturning && this.getOwner() instanceof Player player
                && player.isAlive()
                && player.position().add(0.0D, player.getBbHeight() / 1.5D, 0.0D)
                    .distanceTo(this.position()) <= {distance}D) finishReturn(player);
        }}
    }}
{essence_methods}"#,
        initial_speed=profile.initial_speed, max_speed=profile.maximum_speed,
        increment=profile.speed_increment, distance=profile.return_distance,
        tag=tag, save_essence=save_essence,
        item_cases=item_cases, default_item=default_item, essence_methods=essence_methods,
        chain_tick_call=chain_tick_call, homing_tick_call=homing_tick_call,
        timeout_return=timeout_return
    )
}

fn generate_projectile_homing_method(profile: &ProjectileHomingProfile) -> String {
    format!(r#"
    private LivingEntity modportHomingTarget;

    private void tickHoming() {{
        if (this.tickCount <= {start_delay}) return;
        if (this.modportHomingTarget == null
            || !this.modportHomingTarget.isAlive()
            || this.modportHomingTarget.isRemoved()) {{
            var searchOrigin = this.blockPosition();
            var searchBounds = new AABB(
                searchOrigin.getX() - {radius}D, searchOrigin.getY() - {radius}D,
                searchOrigin.getZ() - {radius}D, searchOrigin.getX() + {radius}D,
                searchOrigin.getY() + {radius}D, searchOrigin.getZ() + {radius}D
            );
            this.modportHomingTarget = this.level().getEntitiesOfClass(
                LivingEntity.class, searchBounds,
                candidate -> candidate != this.getOwner()
            ).stream().min(java.util.Comparator.comparingDouble(this::distanceToSqr))
                .orElse(null);
        }}
        if (this.modportHomingTarget != null) {{
            var desiredDirection = this.modportHomingTarget.position()
                .add(0.0D, this.modportHomingTarget.getBbHeight() / {height_divisor}D, 0.0D)
                .subtract(this.position()).normalize();
            var currentDirection = this.getDeltaMovement().normalize();
            var directionDifference = desiredDirection.subtract(currentDirection);
            this.setDeltaMovement(this.getDeltaMovement().add(
                directionDifference.scale({steering_speed}D)
            ));
            this.hasImpulse = true;
        }}
        if (this.tickCount > {timeout}) this.discard();
    }}
"#,
        start_delay=profile.start_delay_ticks,
        radius=profile.search_radius,
        height_divisor=profile.target_height_divisor,
        steering_speed=profile.steering_speed,
        timeout=profile.flight_timeout_ticks,
    )
}

pub(super) fn generate_projectile_impact_methods(projectile: &ProjectileRecord) -> String {
    let Some(profile) = projectile.impact.as_ref() else { return String::new(); };
    let finish = if profile.return_behavior.is_some() { "this.beginReturning();" } else { "this.discard();" };
    let essence_increment = if profile.return_behavior.as_ref().is_some_and(|ret| ret.essence_tag.is_some()) {
        "this.setEssence(this.getEssence() + 1);"
    } else { "" };
    let selection_patterns = profile.selection_patterns.iter()
        .map(|pattern| java_string_literal(pattern))
        .collect::<Vec<_>>().join(", ");
    let generate_area_effect_call = |effect: &ProjectileAreaEffect, indent: &str| format!(
        "{indent}target.addEffect(new net.minecraft.world.effect.MobEffectInstance(\n{indent}    net.minecraft.core.registries.BuiltInRegistries.MOB_EFFECT.getHolderOrThrow(net.minecraft.resources.ResourceKey.create(net.minecraft.core.registries.Registries.MOB_EFFECT, net.minecraft.resources.ResourceLocation.parse({}))),\n{indent}    {}, {}));\n",
        java_string_literal(&effect.effect_registry_name),
        effect.duration_ticks,
        effect.amplifier,
    );
    let area_effect_calls = profile.area_effects.iter()
        .filter(|effect| !effect.on_successful_hit && !effect.direct_hit_only)
        .map(|effect| generate_area_effect_call(effect, "            "))
        .collect::<String>();
    let direct_hit_area_effect_calls = profile.area_effects.iter()
        .filter(|effect| effect.direct_hit_only)
        .map(|effect| generate_area_effect_call(effect, "            "))
        .collect::<String>();
    let successful_hit_area_effect_calls = profile.area_effects.iter()
        .filter(|effect| effect.on_successful_hit)
        .map(|effect| generate_area_effect_call(effect, "                    "))
        .collect::<String>();
    let mut direct_hit_actions = String::new();
    if let Some(amount) = profile.direct_hit_damage.filter(|value| value.is_finite() && *value > 0.0) {
        direct_hit_actions.push_str(&format!(
            "            target.hurt(this.damageSources().thrown(this, attacker), {amount:?}F);\n"
        ));
    }
    if profile.kill_target_on_direct_hit {
        direct_hit_actions.push_str("            target.kill();\n");
    }
    direct_hit_actions.push_str(&direct_hit_area_effect_calls);
    if let Some(fraction) = profile.thrower_heal_max_health_fraction
        .filter(|value| value.is_finite() && *value > 0.0 && *value <= 1.0) {
        direct_hit_actions.push_str(&format!(
            "            attacker.heal(attacker.getMaxHealth() * {fraction:?}F);\n"
        ));
    }
    let rules = profile.rules.iter().map(|rule| {
        let nullable = |value: Option<f32>| value.map(|number| format!("{number}F"))
            .unwrap_or_else(|| "null".to_owned());
        let classes = rule.damage_classes.iter()
            .map(|class| format!("\"{}\"", class.replace('\\', "").replace('"', "")))
            .collect::<Vec<_>>().join(", ");
        format!(
            "        new ImpactRule({}, {}, {}F, {}F, {}, {}, java.util.List.of({}), {}, {}, {}, {}, {}, {}, {}, {})",
            rule.form,
            rule.divisor,
            rule.multiplier,
            rule.additional_target_multiplier,
            nullable(rule.true_damage_multiplier),
            nullable(rule.upgraded_true_damage_multiplier),
            classes,
            nullable(rule.attacker_min_fraction),
            nullable(rule.attacker_max_fraction),
            nullable(rule.target_min_fraction),
            nullable(rule.target_max_fraction),
            rule.target_effect.as_ref().map(|value| java_string_literal(value))
                .unwrap_or_else(|| "null".to_owned()),
            rule.target_effect_required.map(|value| value.to_string())
                .unwrap_or_else(|| "null".to_owned()),
            rule.consume_target_effect,
            rule.apply_target_effect_duration.unwrap_or(0)
        )
    }).collect::<Vec<_>>().join(",\n");

    let has_success_actions = profile.boost_negative_effects_on_hit
        || !successful_hit_area_effect_calls.is_empty()
        || profile.rules.iter().any(|rule| {
            rule.consume_target_effect || rule.apply_target_effect_duration.is_some()
        });
    let mut success_actions = String::new();
    success_actions.push_str(&successful_hit_area_effect_calls);
    if profile.rules.iter().any(|rule| rule.consume_target_effect) {
        success_actions.push_str("                    if (rule.consumeTargetEffect() && targetEffect != null) target.removeEffect(targetEffect);\n");
    }
    if profile.rules.iter().any(|rule| rule.apply_target_effect_duration.is_some()) {
        success_actions.push_str("                    if (rule.applyTargetEffectDuration() > 0 && targetEffect != null) target.addEffect(new MobEffectInstance(targetEffect, rule.applyTargetEffectDuration(), 0));\n");
    }
    if profile.boost_negative_effects_on_hit {
        success_actions.push_str("                    boostNegativeEffects(target);\n");
    }
    let true_damage_call = if has_success_actions {
        format!(r#"                var damageResult = CombatDamage.dealTrueDamage(
                    this, target, target.getMaxHealth() * fraction, rule.damageClasses()
                );
                if (damageResult.didSuccessfulHit()) {{
{success_actions}                }}"#)
    } else {
        "                CombatDamage.dealTrueDamage(this, target, target.getMaxHealth() * fraction, rule.damageClasses());".to_owned()
    };
    let max_health_call = if has_success_actions {
        format!(r#"                float scaledMultiplier = (rule.multiplier()
                    + rule.additionalTargetMultiplier() * additionalTargets) * (this.getUpgraded() ? 2.0F : 1.0F);
                var damageResult = rule.damageClasses().isEmpty()
                    ? CombatDamage.dealMaxHealthDamage(this, target, rule.divisor(), scaledMultiplier)
                    : CombatDamage.dealMaxHealthDamage(this, target, rule.divisor(), scaledMultiplier, rule.damageClasses());
                if (damageResult.didSuccessfulHit()) {{
{success_actions}                }}"#)
    } else {
        "                float scaledMultiplier = (rule.multiplier() + rule.additionalTargetMultiplier() * additionalTargets) * (this.getUpgraded() ? 2.0F : 1.0F);\n                if (rule.damageClasses().isEmpty()) {\n                    CombatDamage.dealMaxHealthDamage(this, target, rule.divisor(), scaledMultiplier);\n                } else {\n                    CombatDamage.dealMaxHealthDamage(this, target, rule.divisor(), scaledMultiplier, rule.damageClasses());\n                }".to_owned()
    };
    let homing_method = profile.homing_behavior.as_ref()
        .map(generate_projectile_homing_method)
        .unwrap_or_default();
    let boost_method = if profile.boost_negative_effects_on_hit {
        r#"
    private static void boostNegativeEffects(LivingEntity target) {
        for (MobEffectInstance effect : new ArrayList<>(target.getActiveEffects())) {
            boolean negative = effect.getEffect().value().getCategory() == MobEffectCategory.HARMFUL;
            if (!negative) {
                try {
                    Object marker = effect.getEffect().value().getClass()
                        .getMethod("negativeLostEffect").invoke(effect.getEffect().value());
                    negative = Boolean.TRUE.equals(marker);
                } catch (ReflectiveOperationException ignored) {
                    // Ordinary effects without the legacy negative marker are unchanged.
                }
            }
            if (!negative) continue;
            target.addEffect(new MobEffectInstance(
                effect.getEffect(), effect.getDuration() + 100,
                Math.min(9, effect.getAmplifier() + 1)
            ));
        }
    }
"#.to_owned()
    } else { String::new() };

    let target_filter = profile.excluded_entity_class.as_ref().map(|class_name| {
        format!("candidate -> candidate != attacker && !(candidate instanceof Converted{})",
            java_type_identifier(class_name))
    }).unwrap_or_else(|| "candidate -> candidate != attacker".to_owned());
    let sequential_chain = profile.accumulate_pierced_targets
        && !profile.block_impact_only && profile.area_radius.is_some();
    let chain_target_filter = profile.excluded_entity_class.as_ref().map(|class_name| {
        format!(
            "candidate -> candidate != attacker && !candidate.getClass().getSimpleName().equals({})",
            java_string_literal(&format!("Converted{}", java_type_identifier(class_name)))
        )
    }).unwrap_or_else(|| "candidate -> candidate != attacker".to_owned());
    let on_hit = if profile.block_impact_only && profile.accumulate_pierced_targets {
        r#"    private final java.util.Map<java.util.UUID, LivingEntity> modportPiercedTargets =
        new java.util.LinkedHashMap<>();

    @Override
    public void tick() {
        super.tick();
        if (this.isRemoved()) return;
        if (!this.level().isClientSide() && this.modportLifetimeExpired()) {
            this.discard();
            return;
        }
        if (!this.level().isClientSide()) {
            for (LivingEntity target : this.level().getEntitiesOfClass(
                LivingEntity.class, this.getBoundingBox().inflate(0.5D))) {
                this.modportPiercedTargets.putIfAbsent(target.getUUID(), target);
            }
        }
    }

    @Override
    protected void onHit(HitResult result) {
        if (this.level().isClientSide()) return;
        // The legacy impact callback ignores entity hits and resolves its
        // collected living targets only when the ray trace reaches a block.
        if (result instanceof net.minecraft.world.phys.BlockHitResult) {
            if (this.getOwner() instanceof LivingEntity attacker) {
                int additionalTargets = Math.max(0, this.modportPiercedTargets.size() - 1);
                for (LivingEntity target : this.modportPiercedTargets.values()) {
                    applyImpactRules(attacker, target, additionalTargets);
                }
            }
            this.discard();
        }
    }
"#.to_owned()
    } else if sequential_chain {
        let radius = profile.area_radius.unwrap_or(0.0);
        format!(r#"    private final java.util.List<LivingEntity> modportChainTargets =
        new java.util.ArrayList<>();
    private int modportChainIndex = 0;
    private boolean modportChainStarted = false;

    private LivingEntity modportCurrentChainTarget() {{
        while (this.modportChainIndex < this.modportChainTargets.size()) {{
            LivingEntity target = this.modportChainTargets.get(this.modportChainIndex);
            if (target != null && target.isAlive() && !target.isRemoved()) return target;
            this.modportChainIndex++;
        }}
        return null;
    }}

    private void tickSequentialChain() {{
        if (!this.modportChainStarted) return;
        LivingEntity target = this.modportCurrentChainTarget();
        if (target == null) {{
            {finish}
            return;
        }}
        if (target.distanceTo(this) < 0.5D) {{
            this.modportChainIndex++;
            if (this.modportCurrentChainTarget() == null) {finish}
            return;
        }}
        var direction = target.position()
            .add(0.0D, target.getBbHeight() / 2.2D, 0.0D)
            .subtract(this.position()).normalize();
        this.setDeltaMovement(direction.scale(1.0D));
        this.setNoGravity(true);
        this.hasImpulse = true;
    }}

    @Override
    protected void onHit(HitResult result) {{
        super.onHit(result);
        if (this.level().isClientSide()) return;
        if (!(this.getOwner() instanceof LivingEntity attacker)) {{
            {finish}
            return;
        }}
        if (result instanceof EntityHitResult entityHit
            && entityHit.getEntity() instanceof LivingEntity target) {{
            if (target == attacker) {{
                if (this.modportChainStarted) {finish}
                return;
            }}
            if (!this.modportChainStarted) {{
                applyImpactRules(attacker, target, 0);
{area_effect_calls}                this.modportChainTargets.addAll(this.level().getEntitiesOfClass(
                    LivingEntity.class,
                    new AABB(this.position(), this.position()).inflate({radius}D),
                    {chain_target_filter}
                ));
                this.modportChainStarted = true;
                return;
            }}
            LivingEntity current = this.modportCurrentChainTarget();
            if (current != null && current.getUUID().equals(target.getUUID())) {{
                applyImpactRules(attacker, current, 0);
{area_effect_calls}                this.modportChainIndex++;
                if (this.modportCurrentChainTarget() == null) {finish}
            }}
            return;
        }}
        if (result instanceof net.minecraft.world.phys.BlockHitResult) {{
            {finish}
        }}
    }}
"#,
            finish=finish,
            radius=radius,
            area_effect_calls=area_effect_calls,
            chain_target_filter=chain_target_filter,
        )
    } else if let Some(radius) = profile.area_radius {
        format!(r#"    @Override
    protected void onHit(HitResult result) {{
        super.onHit(result);
        if (this.level().isClientSide()) return;
        if (!(this.getOwner() instanceof LivingEntity attacker)) {{
            {finish}
            return;
        }}
        AABB area = this.getBoundingBox().inflate({radius}D);
        java.util.List<LivingEntity> targets = this.level().getEntitiesOfClass(
            LivingEntity.class, area, {target_filter}
        );
        int additionalTargets = Math.max(0, targets.size() - 1);
        for (LivingEntity target : targets) {{
            applyImpactRules(attacker, target, additionalTargets);
{area_effect_calls}            {essence_increment}
        }}
        if (result instanceof EntityHitResult entityHit
            && entityHit.getEntity() instanceof LivingEntity target && target != attacker) {{
{direct_hit_actions}        }}
        {finish}
    }}
"#, finish=finish, essence_increment=essence_increment, target_filter=target_filter,
            direct_hit_actions=direct_hit_actions)
    } else {
        format!(r#"    @Override
    protected void onHit(HitResult result) {{
        super.onHit(result);
        if (this.level().isClientSide()) return;
        if (!(this.getOwner() instanceof LivingEntity attacker)) {{
            {finish}
            return;
        }}
        if (result instanceof EntityHitResult entityHit
            && entityHit.getEntity() instanceof LivingEntity target && target != attacker) {{
            applyImpactRules(attacker, target, 0);
{area_effect_calls}{direct_hit_actions}            {essence_increment}
        }}
        {finish}
    }}
"#, finish=finish, essence_increment=essence_increment,
            direct_hit_actions=direct_hit_actions)
    };
    let on_hit = if projectile.is_fireball {
        on_hit
            .replace(
                "    @Override\n    protected void onHit(HitResult result) {",
                "    private void applyRecoveredImpact(HitResult result) {",
            )
            .replace("        super.onHit(result);\n", "")
    } else {
        on_hit
    };
    format!(r#"    private record ImpactRule(int form, int divisor, float multiplier, float additionalTargetMultiplier,
        Float trueDamageMultiplier, Float upgradedTrueDamageMultiplier, java.util.List<String> damageClasses,
        Float attackerMin, Float attackerMax, Float targetMin, Float targetMax,
        String targetEffect, Boolean targetEffectRequired, boolean consumeTargetEffect,
        int applyTargetEffectDuration) {{}}

    private static final java.util.List<String> SELECTION_PATTERNS = java.util.List.of({selection_patterns});
    private static final java.util.List<ImpactRule> IMPACT_RULES = java.util.List.of(
{rules}
    );

    private void applyImpactRules(LivingEntity attacker, LivingEntity target, int additionalTargets) {{
        float attackerRatio = attacker.getMaxHealth() <= 0.0F ? 0.0F
            : attacker.getHealth() / attacker.getMaxHealth();
        float targetRatio = target.getMaxHealth() <= 0.0F ? 0.0F
            : target.getHealth() / target.getMaxHealth();
        for (ImpactRule rule : IMPACT_RULES) {{
            if (!SELECTION_PATTERNS.isEmpty()) {{
                int selectedGroup = this.getWeaponForm();
                String targetName = target.getName().getString().toLowerCase(java.util.Locale.ROOT);
                if (selectedGroup < 0 || selectedGroup >= SELECTION_PATTERNS.size()
                    || targetName.isEmpty()
                    || !targetName.substring(0, 1).matches(SELECTION_PATTERNS.get(selectedGroup))) continue;
            }}
            if (rule.form() != this.getWeaponForm()) continue;
            if (rule.attackerMin() != null && attackerRatio < rule.attackerMin()) continue;
            if (rule.attackerMax() != null && attackerRatio > rule.attackerMax()) continue;
            if (rule.targetMin() != null && targetRatio < rule.targetMin()) continue;
            if (rule.targetMax() != null && targetRatio > rule.targetMax()) continue;
            net.minecraft.core.Holder<net.minecraft.world.effect.MobEffect> targetEffect = null;
            if (rule.targetEffect() != null) {{
                var effectHolder = net.minecraft.core.registries.BuiltInRegistries.MOB_EFFECT.getHolder(
                    net.minecraft.resources.ResourceLocation.parse(rule.targetEffect())
                );
                if (effectHolder.isEmpty()) continue;
                targetEffect = effectHolder.get();
            }}
            if (rule.targetEffectRequired() != null
                && (targetEffect == null || target.hasEffect(targetEffect) != rule.targetEffectRequired())) continue;
            if (rule.trueDamageMultiplier() != null) {{
                float fraction = rule.upgradedTrueDamageMultiplier() != null && this.getUpgraded()
                    ? rule.upgradedTrueDamageMultiplier() : rule.trueDamageMultiplier();
                if (rule.upgradedTrueDamageMultiplier() == null && this.getUpgraded()) fraction *= 2.0F;
{true_damage_call}
            }} else {{
{max_health_call}
            }}
        }}
    }}

{boost_method}
{homing_method}
{on_hit}"#,
        rules=if rules.is_empty() { "        // No source-backed form rules were recovered.".to_owned() } else { rules },
        true_damage_call=true_damage_call,
        max_health_call=max_health_call,
        boost_method=boost_method,
        homing_method=homing_method,
        on_hit=on_hit
    ) + &generate_projectile_return_methods(projectile)
}

pub(super) fn generate_projectile_split_methods(
    package: &str,
    projectile: &ProjectileRecord,
) -> String {
    let Some(profile) = projectile.impact.as_ref() else { return String::new(); };
    let split = profile.split_behavior.as_ref();
    let child_spawns = &profile.child_spawns;
    let sequential_chain_tick = profile.accumulate_pierced_targets
        && !profile.block_impact_only && profile.area_radius.is_some()
        && profile.return_behavior.is_none();
    let homing_tick = profile.homing_behavior.is_some()
        && profile.return_behavior.is_none();
    let tick_field = profile.tick_field_behavior.as_ref();
    if split.is_none() && child_spawns.is_empty() && !sequential_chain_tick
        && !homing_tick && tick_field.is_none() {
        return String::new();
    }

    let mut child_spawn_calls = String::new();
    for (spawn_index, child_spawn) in child_spawns.iter().enumerate() {
        let child_class = format!(
            "ConvertedProjectile{}",
            java_type_identifier(&child_spawn.child_class_name)
        );
        let child_field = java_field_name(&child_spawn.child_registry_name, "PROJECTILE");
        let offset = child_spawn.spawn_height_offset;
        let direction_setup = if child_spawn.randomized_spawn_direction {
            format!(
                "                var childMotion{index} = this.getDeltaMovement().normalize()\n                    .xRot((float)(this.getRandom().nextDouble() * Math.PI / 2.0D - Math.PI / 4.0D))\n                    .yRot((float)(this.getRandom().nextDouble() * Math.PI / 2.0D - Math.PI / 4.0D));\n",
                index=spawn_index
            )
        } else {
            format!("                var childMotion{index} = this.getDeltaMovement();\n", index=spawn_index)
        };
        let radius = child_spawn.randomized_spawn_offset_radius;
        let motion_scale = child_spawn.spawn_motion_offset_scale;
        let position = if radius > 0.0 {
            format!(
                "                child{index}.setPos(this.getX() + childMotion{index}.x * {motion_scale}D + (this.getRandom().nextDouble() * 2.0D - 1.0D) * {radius}D,\n                    this.getY() + {offset}D + (this.getRandom().nextDouble() * 2.0D - 1.0D) * {radius}D,\n                    this.getZ() + childMotion{index}.z * {motion_scale}D + (this.getRandom().nextDouble() * 2.0D - 1.0D) * {radius}D);\n",
                index=spawn_index,
                motion_scale=motion_scale,
                offset=offset,
                radius=radius
            )
        } else {
            format!(
                "                child{index}.setPos(this.getX() + childMotion{index}.x * {motion_scale}D, this.getY() + {offset}D, this.getZ() + childMotion{index}.z * {motion_scale}D);\n",
                index=spawn_index,
                motion_scale=motion_scale,
                offset=offset
            )
        };
        child_spawn_calls.push_str(&format!(
            "        if (this.tickCount % {interval} == 0 && this.getOwner() != null) {{\n            for (int childIndex{index} = 0; childIndex{index} < {count}; childIndex{index}++) {{\n                {child_class} child{index} = new {child_class}(ModEntities.{child_field}.get(), this.level());\n                child{index}.setOwner(this.getOwner());\n{direction_setup}{position}                child{index}.shoot(childMotion{index}.x, childMotion{index}.y, childMotion{index}.z, {velocity}F, {inaccuracy}F);\n                child{index}.hasImpulse = true;\n                this.level().addFreshEntity(child{index});\n            }}\n        }}\n",
            interval=child_spawn.interval_ticks.max(1),
            index=spawn_index,
            count=child_spawn.child_count.max(1),
            child_class=child_class,
            child_field=child_field,
            direction_setup=direction_setup,
            position=position,
            velocity=child_spawn.child_velocity,
            inaccuracy=child_spawn.child_inaccuracy
        ));
    }

    let split_setter = split.map(|_| String::from(
        "    public void setSplitting() {\n        this.getPersistentData().putBoolean(\"modport_splitting\", true);\n    }\n\n"
    )).unwrap_or_default();
    let tick_field_particle_call = tick_field
        .filter(|field| field.particle_count_per_tick > 0
            && field.particle_registry_name.as_deref() == Some("gravity_ring"))
        .map(|field| format!(r#"
        for (int particleIndex = 0; particleIndex < {count}; particleIndex++) {{
            this.level().addParticle(LegacyParticleRegistry.GRAVITY_RING.get(),
                this.getX() + (this.getRandom().nextDouble() - 0.5D) * {offset}D,
                this.getY() + (this.getRandom().nextDouble() - 0.5D) * {offset}D,
                this.getZ() + (this.getRandom().nextDouble() - 0.5D) * {offset}D,
                0.0D, 0.0D, 0.0D);
        }}
"#, count=field.particle_count_per_tick, offset=field.particle_offset_scale))
        .unwrap_or_default();
    let tick_field_call = tick_field.map(|field| format!(r#"
        if (this.getOwner() instanceof net.minecraft.world.entity.LivingEntity fieldOwner) {{
            var fieldBounds = this.getBoundingBox().inflate({radius_x}D, {radius_y}D, {radius_z}D);
            for (net.minecraft.world.entity.LivingEntity fieldTarget : this.level().getEntitiesOfClass(
                net.minecraft.world.entity.LivingEntity.class, fieldBounds,
                candidate -> candidate != fieldOwner
            )) {{
                var fieldMotion = fieldTarget.getDeltaMovement();
                fieldTarget.setDeltaMovement(fieldMotion.add(
                    Math.signum(this.getX() - fieldTarget.getX()) * {pull_x}D,
                    Math.signum(this.getY() - fieldTarget.getY()) * {pull_y}D,
                    Math.signum(this.getZ() - fieldTarget.getZ()) * {pull_z}D
                ));
                fieldTarget.hasImpulse = true;
                if (this.tickCount % {interval} == 0 && this.distanceTo(fieldTarget) < {distance}D) {{
                    CombatDamage.dealMaxHealthDamage(fieldOwner, fieldTarget, {divisor});
                }}
            }}
        }}
"#,
        radius_x=field.radius_x,
        radius_y=field.radius_y,
        radius_z=field.radius_z,
        pull_x=field.pull_x,
        pull_y=field.pull_y,
        pull_z=field.pull_z,
        interval=field.damage_interval_ticks.max(1),
        distance=field.damage_distance,
        divisor=field.damage_divisor
    )).unwrap_or_default();
    let split_body = split.map(|split| {
        let sound = split.sound_id.as_deref().map(|id| format!(
            "            this.level().playSound(null, this.blockPosition(), {package}.registry.ModEntities.{}.get(), net.minecraft.sounds.SoundSource.NEUTRAL, {:?}F, {:?}F);\n",
            entity_sound_field(id), split.sound_volume, split.sound_pitch
        )).unwrap_or_default();
        format!(
            "        if (this.getPersistentData().getBoolean(\"modport_splitting\")\n                && this.tickCount >= {delay} && this.getOwner() != null) {{\n            var motion = this.getDeltaMovement();\n            for (int childIndex = 0; childIndex < {children}; childIndex++) {{\n                {class_name} child = new {class_name}(ModEntities.{entity_field}.get(), this.level());\n                child.setOwner(this.getOwner());\n                child.setPos(this.getX(), this.getY(), this.getZ());\n                child.shoot(motion.x, motion.y, motion.z, {velocity}F, {inaccuracy}F);\n                child.hasImpulse = true;\n                this.level().addFreshEntity(child);\n            }}\n{sound}            this.discard();\n        }}\n",
            delay=split.delay_ticks,
            children=split.child_count,
            class_name=generated_projectile_class(projectile),
            entity_field=projectile_entity_field(projectile),
            velocity=split.child_velocity,
            inaccuracy=split.child_inaccuracy,
            sound=sound
        )
    }).unwrap_or_default();

    format!(
        "{split_setter}    @Override\n    public void tick() {{\n        super.tick();\n        if (this.isRemoved()) return;\n        if (!this.level().isClientSide() && this.modportLifetimeExpired()) {{\n            this.discard();\n            return;\n        }}\n        if (this.level().isClientSide()) {{\n{tick_field_particle_call}            return;\n        }}\n{homing_tick_call}{chain_tick_call}{tick_field_call}{child_spawn_calls}{split_body}    }}\n\n",
        split_setter=split_setter,
        homing_tick_call=if homing_tick {
            "        this.tickHoming();\n        if (this.isRemoved()) return;\n"
        } else { "" },
        chain_tick_call=if sequential_chain_tick { "        this.tickSequentialChain();\n" } else { "" },
        tick_field_particle_call=tick_field_particle_call,
        tick_field_call=tick_field_call,
        child_spawn_calls=child_spawn_calls,
        split_body=split_body
    )
}

fn generate_dryads_grip_tree_methods() -> String {
    r#"
    private static final int[][] MODPORT_NITRO_TREE_LOG_OFFSETS = {
        {0, 1, 0}, {0, 2, 0}, {0, 3, 0}, {0, 4, 0}, {0, 5, 0}
    };
    private static final int[][] MODPORT_NITRO_TREE_LEAF_OFFSETS = {
        {-1, 4, 0}, {0, 4, -1}, {0, 4, 1}, {1, 4, 1}, {1, 4, 0},
        {1, 4, -1}, {1, 4, -2}, {1, 4, 2}, {-1, 4, -2}, {-1, 4, 2},
        {-1, 4, 1}, {-1, 4, -1}, {-2, 4, 1}, {-2, 4, 0}, {0, 4, 2},
        {0, 4, -2}, {-2, 4, -1}, {-2, 4, -2}, {-2, 4, 2}, {2, 4, 0},
        {2, 4, 1}, {2, 4, -1}, {2, 4, -2}, {2, 4, 2}, {0, 5, 1},
        {0, 5, -1}, {1, 5, 0}, {-1, 5, 0}, {1, 5, 1}, {-1, 5, 1},
        {1, 5, -1}, {-1, 5, -1}, {1, 6, 0}, {-1, 6, 0}, {0, 6, 1},
        {0, 6, -1}, {0, 6, 0}
    };

    private BlockPos modportNitroTreePos;
    private int modportNitroLogIndex;
    private int modportNitroLeafIndex;

    @Override
    protected void onHit(HitResult result) {
        if (this.level().isClientSide() || this.modportNitroTreePos != null) return;
        if (!(result instanceof net.minecraft.world.phys.BlockHitResult blockHit)) return;

        this.modportNitroTreePos = blockHit.getBlockPos();
        this.modportNitroLogIndex = 0;
        this.modportNitroLeafIndex = 0;
        this.setNoGravity(true);
        this.noPhysics = true;
        this.setDeltaMovement(0.0D, 0.0D, 0.0D);
        this.hasImpulse = true;

        var tetherBounds = new AABB(
            Vec3.atLowerCornerOf(this.modportNitroTreePos.offset(-15, -15, -15)),
            Vec3.atLowerCornerOf(this.modportNitroTreePos.offset(15, 15, 15))
        );
        for (LivingEntity target : this.level().getEntitiesOfClass(LivingEntity.class, tetherBounds)) {
            if (target != this.getOwner()) {
                LegacyStatusEffects.applyTethered(target, 400);
            }
        }
    }

    private void modportGrowNitroTreeStep() {
        BlockState logState = ModBlocks.BLOCK_LOGS_NITRO.get().defaultBlockState();
        if (logState.hasProperty(RotatedPillarBlock.AXIS)) {
            logState = logState.setValue(RotatedPillarBlock.AXIS, Direction.Axis.Y);
        }
        BlockState leafState = ModBlocks.BLOCK_LEAVES_NITRO.get().defaultBlockState();

        if (this.modportNitroLogIndex < MODPORT_NITRO_TREE_LOG_OFFSETS.length) {
            int[] offset = MODPORT_NITRO_TREE_LOG_OFFSETS[this.modportNitroLogIndex++];
            BlockPos position = this.modportNitroTreePos.offset(offset[0], offset[1], offset[2]);
            if (this.level().isEmptyBlock(position)) this.level().setBlock(position, logState, 3);
            return;
        }

        if (this.modportNitroLeafIndex < MODPORT_NITRO_TREE_LEAF_OFFSETS.length) {
            int[] first = MODPORT_NITRO_TREE_LEAF_OFFSETS[this.modportNitroLeafIndex++];
            BlockPos firstPosition = this.modportNitroTreePos.offset(first[0], first[1], first[2]);
            if (this.level().isEmptyBlock(firstPosition)) this.level().setBlock(firstPosition, leafState, 3);

            if (this.modportNitroLeafIndex < MODPORT_NITRO_TREE_LEAF_OFFSETS.length) {
                int[] second = MODPORT_NITRO_TREE_LEAF_OFFSETS[this.modportNitroLeafIndex++];
                BlockPos secondPosition = this.modportNitroTreePos.offset(second[0], second[1], second[2]);
                if (this.level().isEmptyBlock(secondPosition)) this.level().setBlock(secondPosition, leafState, 3);
            }
            return;
        }

        this.discard();
    }

    @Override
    public void tick() {
        super.tick();
        if (this.isRemoved() || this.level().isClientSide()) return;
        if (this.modportNitroTreePos != null) {
            this.modportGrowNitroTreeStep();
        } else if (this.modportLifetimeExpired()) {
            this.discard();
        }
    }

    @Override
    public void addAdditionalSaveData(CompoundTag tag) {
        super.addAdditionalSaveData(tag);
        if (this.modportNitroTreePos != null) {
            tag.putLong("ModPortNitroTreePos", this.modportNitroTreePos.asLong());
        }
        tag.putInt("ModPortNitroLogIndex", this.modportNitroLogIndex);
        tag.putInt("ModPortNitroLeafIndex", this.modportNitroLeafIndex);
    }

    @Override
    public void readAdditionalSaveData(CompoundTag tag) {
        super.readAdditionalSaveData(tag);
        if (tag.contains("ModPortNitroTreePos")) {
            this.modportNitroTreePos = BlockPos.of(tag.getLong("ModPortNitroTreePos"));
            this.modportNitroLogIndex = Math.max(0, Math.min(
                MODPORT_NITRO_TREE_LOG_OFFSETS.length, tag.getInt("ModPortNitroLogIndex")));
            this.modportNitroLeafIndex = Math.max(0, Math.min(
                MODPORT_NITRO_TREE_LEAF_OFFSETS.length, tag.getInt("ModPortNitroLeafIndex")));
            this.setNoGravity(true);
            this.noPhysics = true;
        }
    }
"#.to_owned()
}

pub(super) fn generate_projectile_java(package: &str, projectile: &ProjectileRecord) -> String {
    let class_name = generated_projectile_class(projectile);
    // bound_item is the launcher/weapon that creates this entity, not the
    // projectile's rendered payload. Never display the launcher as the flying
    // projectile merely because it was the source of a constructor call.
    let class = compact(&projectile.class_name);
    let default_item = if class.contains("snowball") {
        "Items.SNOWBALL".to_owned()
    } else if class.contains("egg") {
        "Items.EGG".to_owned()
    } else if class.contains("enderpearl") {
        "Items.ENDER_PEARL".to_owned()
    } else if class.contains("experiencebottle") {
        "Items.EXPERIENCE_BOTTLE".to_owned()
    } else if class.contains("lingeringpotion") {
        "Items.LINGERING_POTION".to_owned()
    } else if class.contains("potion") {
        "Items.SPLASH_POTION".to_owned()
    } else if class.contains("fireball") || class.contains("firecharge") {
        "Items.FIRE_CHARGE".to_owned()
    } else {
        "Items.ENDER_PEARL".to_owned()
    };
    let item_import = String::new();
    let is_dryads_grip_attack = compact(&projectile.class_name) == "entitydryadsgripattack";
    let tree_imports = if is_dryads_grip_attack {
        format!(
            "import {package}.registry.ModBlocks;\nimport {package}.combat.LegacyStatusEffects;\nimport net.minecraft.core.BlockPos;\nimport net.minecraft.core.Direction;\nimport net.minecraft.nbt.CompoundTag;\nimport net.minecraft.world.level.block.RotatedPillarBlock;\nimport net.minecraft.world.level.block.state.BlockState;\nimport net.minecraft.world.phys.Vec3;\n"
        )
    } else {
        String::new()
    };
    let tree_methods = if is_dryads_grip_attack {
        generate_dryads_grip_tree_methods()
    } else {
        String::new()
    };
    let has_projectile_tick_behavior = projectile.impact.as_ref().is_some_and(|impact| {
        impact.split_behavior.is_some() || !impact.child_spawns.is_empty()
            || impact.tick_field_behavior.is_some()
    });
    let has_split_sound = projectile.impact.as_ref()
        .and_then(|impact| impact.split_behavior.as_ref())
        .is_some_and(|split| split.sound_id.is_some());
    let split_imports = if has_projectile_tick_behavior {
        let mut imports = format!("import {package}.registry.ModEntities;\n");
        if projectile.impact.as_ref().and_then(|impact| impact.tick_field_behavior.as_ref())
            .is_some_and(|field| field.particle_registry_name.as_deref() == Some("gravity_ring")) {
            imports.push_str(&format!("import {package}.combat.LegacyParticleRegistry;\n"));
        }
        if has_split_sound {
            imports.push_str("import net.minecraft.sounds.SoundSource;\n");
        }
        imports
    } else {
        String::new()
    };
    let projectile_base_imports = if projectile.is_arrow {
        "import net.minecraft.world.entity.projectile.AbstractArrow;\nimport net.minecraft.world.item.ItemStack;\nimport net.minecraft.world.item.Items;\n"
    } else if projectile.is_fireball {
        "import net.minecraft.world.entity.projectile.LargeFireball;\nimport net.minecraft.world.phys.Vec3;\nimport net.minecraft.world.item.Items;\n"
    } else {
        "import net.minecraft.world.entity.projectile.ThrowableItemProjectile;\nimport net.minecraft.world.item.Items;\n"
    };
    let fireball_impact_call = if projectile.impact.is_some() {
        "        this.applyRecoveredImpact(result);\n"
    } else {
        ""
    };
    let projectile_base = if projectile.is_arrow {
        format!(r#"public final class {class_name} extends AbstractArrow {{
    public {class_name}(EntityType<? extends {class_name}> entityType, Level level) {{
        super(entityType, level);
    }}

    public {class_name}(EntityType<? extends {class_name}> entityType, LivingEntity shooter, Level level) {{
        super(entityType, shooter, level, new ItemStack(Items.ARROW), null);
    }}

    @Override
    protected ItemStack getDefaultPickupItem() {{
        return new ItemStack(Items.ARROW);
    }}

    /**
     * Public compatibility bridge for generated launchers that attach their
     * source item to an arrow projectile. AbstractArrow exposes only the
     * protected setPickupItemStack method.
     */
    public void setItem(ItemStack stack) {{
        this.setPickupItemStack(stack);
    }}
"#)
    } else if projectile.is_fireball {
        format!(r#"public final class {class_name} extends LargeFireball {{
    public {class_name}(EntityType<? extends {class_name}> entityType, Level level) {{
        super(entityType, level);
    }}

    private int legacyDamageDivisor;
    private int legacyExplosionPower = 4;

    public {class_name}(EntityType<? extends {class_name}> entityType, Level level,
            LivingEntity shooter, Vec3 movement, int explosionPower) {{
        this(entityType, level, shooter, movement, explosionPower, 0);
    }}

    public {class_name}(EntityType<? extends {class_name}> entityType, Level level,
            LivingEntity shooter, Vec3 movement, int explosionPower, int legacyDamageDivisor) {{
        super(level, shooter, movement, explosionPower);
        this.legacyExplosionPower = Math.max(0, explosionPower);
        this.legacyDamageDivisor = Math.max(0, legacyDamageDivisor);
    }}

    public int getLegacyDamageDivisor() {{
        return this.legacyDamageDivisor;
    }}

    @Override
    protected void onHit(HitResult result) {{
        if (this.level().isClientSide()) return;
        if (this.legacyDamageDivisor <= 0) {{
            super.onHit(result);
{fireball_impact_call}            return;
        }}
        if (result instanceof EntityHitResult entityHit) {{
            net.minecraft.world.entity.Entity target = entityHit.getEntity();
            if (!target.isRemoved()) {{
                target.hurt(this.damageSources().fireball(this, this.getOwner()), 0.5F);
                if (target instanceof LivingEntity livingTarget) {{
                    {package}.combat.CombatDamage.dealMaxHealthDamage(
                        this, livingTarget, this.legacyDamageDivisor
                    );
                }}
            }}
        }}
{fireball_impact_call}        this.level().explode(
            null, this.getX(), this.getY(), this.getZ(), this.legacyExplosionPower,
            false, net.minecraft.world.level.Level.ExplosionInteraction.NONE
        );
        this.discard();
    }}

    @Override
    public void addAdditionalSaveData(net.minecraft.nbt.CompoundTag tag) {{
        super.addAdditionalSaveData(tag);
        tag.putInt("ModPortLegacyDamageDivisor", this.legacyDamageDivisor);
        tag.putInt("ModPortLegacyExplosionPower", this.legacyExplosionPower);
    }}

    @Override
    public void readAdditionalSaveData(net.minecraft.nbt.CompoundTag tag) {{
        super.readAdditionalSaveData(tag);
        if (tag.contains("ModPortLegacyDamageDivisor")) {{
            this.legacyDamageDivisor = Math.max(0, tag.getInt("ModPortLegacyDamageDivisor"));
        }}
        if (tag.contains("ModPortLegacyExplosionPower")) {{
            this.legacyExplosionPower = Math.max(0, tag.getInt("ModPortLegacyExplosionPower"));
        }}
    }}
"#)
    } else {
        format!(r#"public final class {class_name} extends ThrowableItemProjectile {{
    public {class_name}(EntityType<? extends ThrowableItemProjectile> entityType, Level level) {{
        super(entityType, level);
    }}

    public {class_name}(EntityType<? extends ThrowableItemProjectile> entityType, LivingEntity shooter, Level level) {{
        super(entityType, shooter, level);
    }}

    @Override
    protected Item getDefaultItem() {{
        return {default_item};
    }}
"#)
    };
    let gravity_override = projectile.impact.as_ref()
        .filter(|_| !projectile.is_arrow && !projectile.is_fireball)
        .and_then(|profile| profile.gravity.or_else(|| profile.zero_gravity.then_some(0.0)))
        .map(|gravity| {
            let float_literal = crate::targets::neoforge::v1_21_1::runtime::java::java_float_literal(gravity);
            let literal = float_literal.strip_suffix('F').unwrap_or(&float_literal);
            format!(
                "    @Override\n    protected double getDefaultGravity() {{ return {literal}D; }}\n",
            )
        })
        .unwrap_or_default();
    let impact_import = if projectile.impact.is_some() {
        let mut imports = format!("import {package}.combat.CombatDamage;\n");
        if projectile.impact.as_ref().is_some_and(|profile| profile.boost_negative_effects_on_hit) {
            imports.push_str("import java.util.ArrayList;\nimport net.minecraft.world.effect.MobEffectCategory;\nimport net.minecraft.world.effect.MobEffectInstance;\n");
        } else if projectile.impact.as_ref().is_some_and(|profile| profile.rules.iter().any(|rule| rule.apply_target_effect_duration.is_some())) {
            imports.push_str("import net.minecraft.world.effect.MobEffectInstance;\n");
        }
        if projectile.impact.as_ref().is_some_and(|profile| profile.return_behavior.is_some()) {
            imports.push_str(&format!("import {package}.registry.ModItems;\n"));
            imports.push_str("import net.minecraft.nbt.CompoundTag;\nimport net.minecraft.core.component.DataComponents;\nimport net.minecraft.world.item.component.CustomData;\nimport net.minecraft.world.item.component.CustomModelData;\nimport net.minecraft.world.item.ItemStack;\nimport net.minecraft.world.item.Items;\nimport net.minecraft.world.phys.Vec3;\n");
        }
        imports
    } else {
        String::new()
    };
    let has_return_tick = projectile.impact.as_ref()
        .is_some_and(|impact| impact.return_behavior.is_some());
    let has_split_tick = projectile.impact.as_ref().is_some_and(|impact| {
        let sequential_chain = impact.accumulate_pierced_targets
            && !impact.block_impact_only && impact.area_radius.is_some();
        let homing_tick = impact.homing_behavior.is_some() && impact.return_behavior.is_none();
        let impact_tick = impact.block_impact_only && impact.accumulate_pierced_targets;
        impact.split_behavior.is_some() || !impact.child_spawns.is_empty()
            || sequential_chain || impact_tick || homing_tick || impact.tick_field_behavior.is_some()
    });
    let default_lifetime_tick = if has_return_tick || has_split_tick || is_dryads_grip_attack {
        String::new()
    } else {
        "    @Override\n    public void tick() {\n        super.tick();\n        if (!this.level().isClientSide() && this.modportLifetimeExpired()) {\n            this.discard();\n        }\n    }\n\n".to_owned()
    };
    let impact_methods = if is_dryads_grip_attack {
        String::new()
    } else {
        generate_projectile_impact_methods(projectile)
    };
    let split_methods = if is_dryads_grip_attack {
        String::new()
    } else {
        generate_projectile_split_methods(package, projectile)
    };
    format!(r#"package {package}.entity;

{item_import}{impact_import}{split_imports}{tree_imports}import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.player.Player;
{projectile_base_imports}import net.minecraft.world.phys.HitResult;
import net.minecraft.world.phys.EntityHitResult;
import net.minecraft.world.phys.AABB;
import net.minecraft.world.item.Item;
import net.minecraft.world.level.Level;

{projectile_base}
{gravity_override}    private static final long MODPORT_MAX_LIFETIME_TICKS = 2400L;

    private boolean modportLifetimeExpired() {{
        var projectileData = this.getPersistentData();
        if (!projectileData.contains("modport_projectile_fired_at")) {{
            projectileData.putLong("modport_projectile_fired_at", this.level().getGameTime());
            return false;
        }}
        return this.level().getGameTime() - projectileData.getLong("modport_projectile_fired_at")
            >= MODPORT_MAX_LIFETIME_TICKS;
    }}

{default_lifetime_tick}    public void setWeaponForm(int form) {{
        this.getPersistentData().putInt("modport_weapon_form", form);
    }}

    public int getWeaponForm() {{
        return this.getPersistentData().getInt("modport_weapon_form");
    }}

    public void setUpgraded() {{
        this.getPersistentData().putBoolean("modport_upgraded", true);
    }}

    public boolean getUpgraded() {{
        return this.getPersistentData().getBoolean("modport_upgraded");
    }}

{impact_methods}
{split_methods}
{tree_methods}}}
"#,
        impact_methods=impact_methods,
        split_imports=split_imports,
        split_methods=split_methods,
        tree_imports=tree_imports,
        tree_methods=tree_methods,
        projectile_base_imports=projectile_base_imports,
        projectile_base=projectile_base,
        gravity_override=gravity_override,
        default_lifetime_tick=default_lifetime_tick
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emits_block_only_piercing_damage_without_invented_owner_exclusion() {
        let projectile = ProjectileRecord {
            id: "entity_piercing_shot".to_owned(),
            class_name: "EntityPiercingShot".to_owned(),
            source_path: "EntityPiercingShot.java".to_owned(),
            bound_item: Some("the_apex".to_owned()),
            bound_items: vec!["the_apex".to_owned()],
            primary_bound_items: vec!["the_apex".to_owned()],
            is_arrow: false,
            is_fireball: false,
            impact: Some(ProjectileImpactProfile {
                area_radius: None,
                area_effects: Vec::new(),
                direct_hit_damage: None,
                kill_target_on_direct_hit: false,
                thrower_heal_max_health_fraction: None,
                child_spawns: Vec::new(),
                rules: vec![ProjectileImpactRule {
                    form: 0,
                    divisor: 10,
                    multiplier: 6.0,
                    additional_target_multiplier: 3.0,
                    true_damage_multiplier: None,
                    upgraded_true_damage_multiplier: None,
                    damage_classes: Vec::new(),
                    attacker_min_fraction: None,
                    attacker_max_fraction: None,
                    target_min_fraction: None,
                    target_max_fraction: None,
                    target_effect: None,
                    target_effect_required: None,
                    consume_target_effect: false,
                    apply_target_effect_duration: None,
                }],
                boost_negative_effects_on_hit: false,
                return_behavior: None,
                block_impact_only: true,
                accumulate_pierced_targets: true,
                excluded_entity_class: None,
                selection_patterns: Vec::new(),
                zero_gravity: false,
                gravity: Some(0.02),
                homing_behavior: None,
                tick_field_behavior: None,
                split_behavior: None,
            }),
        };
        let generated = generate_projectile_java("com.example", &projectile);
        assert!(generated.contains("this.getBoundingBox().inflate(0.5D)"));
        assert!(generated.contains("this.modportPiercedTargets.putIfAbsent(target.getUUID(), target);"));
        assert!(!generated.contains("candidate -> candidate != this.getOwner()"));
        assert!(!generated.contains("target != this.getOwner()"));
        assert!(!generated.contains("result instanceof EntityHitResult"));
        assert!(generated.contains("result instanceof net.minecraft.world.phys.BlockHitResult"));
        assert!(generated.contains("int additionalTargets = Math.max(0, this.modportPiercedTargets.size() - 1);"));
        assert!(generated.contains("CombatDamage.dealMaxHealthDamage(this, target, rule.divisor(), scaledMultiplier)"));
        assert!(generated.contains("protected double getDefaultGravity() { return 0.02D; }"));
        assert!(generated.contains("@Override\n    protected double getDefaultGravity() { return 0.02D; }"));
        assert!(!generated.contains("@Override\\n    protected double getDefaultGravity()"));
        assert!(!generated.contains("protected double getDefaultGravity() { return 0.0D; }"));
    }

    #[test]
    fn generates_nearest_target_homing_tick_and_preserves_steering_constants() {
        let projectile = ProjectileRecord {
            id: "astral_shot".to_owned(),
            class_name: "EntityAstralShot".to_owned(),
            source_path: "EntityAstralShot.java".to_owned(),
            bound_item: Some("astral_bow".to_owned()),
            bound_items: vec!["astral_bow".to_owned()],
            primary_bound_items: vec!["astral_bow".to_owned()],
            is_arrow: false,
            is_fireball: false,
            impact: Some(ProjectileImpactProfile {
                area_radius: Some(3.0),
                area_effects: Vec::new(),
                direct_hit_damage: None,
                kill_target_on_direct_hit: false,
                thrower_heal_max_health_fraction: None,
                child_spawns: Vec::new(),
                rules: Vec::new(),
                boost_negative_effects_on_hit: false,
                return_behavior: None,
                block_impact_only: false,
                accumulate_pierced_targets: false,
                excluded_entity_class: None,
                selection_patterns: Vec::new(),
                zero_gravity: true,
                gravity: Some(0.0),
                homing_behavior: Some(ProjectileHomingProfile {
                    search_radius: 20.0,
                    steering_speed: 0.1,
                    start_delay_ticks: 2,
                    flight_timeout_ticks: 100,
                    target_height_divisor: 1.5,
                }),
                tick_field_behavior: None,
                split_behavior: None,
            }),
        };

        let generated = generate_projectile_java("com.example", &projectile);
        assert!(generated.contains("private LivingEntity modportHomingTarget;"));
        assert!(generated.contains("var searchOrigin = this.blockPosition();"));
        assert!(generated.contains("searchOrigin.getX() - 20D"));
        assert!(generated.contains("searchOrigin.getZ() + 20D"));
        assert!(generated.contains("if (this.tickCount <= 2) return;"));
        assert!(generated.contains("getBbHeight() / 1.5D"));
        assert!(generated.contains("directionDifference.scale(0.1D)"));
        assert!(generated.contains("if (this.tickCount > 100) this.discard();"));
        assert!(generated.contains("this.tickHoming();"));
        assert!(generated.contains("protected double getDefaultGravity() { return 0.0D; }"));
    }


    #[test]
    fn generates_gravity_warper_inflight_pull_and_periodic_damage() {
        let projectile = ProjectileRecord {
            id: "gravity_warper".into(),
            class_name: "EntityGravityWarper".into(),
            source_path: "EntityGravityWarper.java".into(),
            bound_item: Some("gravitator".into()),
            bound_items: vec!["gravitator".into()],
            primary_bound_items: vec!["gravitator".into()],
            is_arrow: false,
            is_fireball: false,
            impact: Some(ProjectileImpactProfile {
                area_radius: None,
                area_effects: Vec::new(),
                direct_hit_damage: None,
                kill_target_on_direct_hit: false,
                thrower_heal_max_health_fraction: None,
                child_spawns: Vec::new(),
                rules: Vec::new(),
                boost_negative_effects_on_hit: false,
                return_behavior: None,
                block_impact_only: false,
                accumulate_pierced_targets: false,
                excluded_entity_class: None,
                selection_patterns: Vec::new(),
                zero_gravity: true,
                gravity: Some(0.0),
                homing_behavior: None,
                tick_field_behavior: Some(crate::conversion::projectiles::ProjectileTickFieldProfile {
                    radius_x: 15.0, radius_y: 15.0, radius_z: 15.0,
                    pull_x: 0.5, pull_y: 0.6, pull_z: 0.5,
                    damage_interval_ticks: 5,
                    damage_distance: 3.0,
                    damage_divisor: 6,
                    particle_registry_name: Some("gravity_ring".into()),
                    particle_count_per_tick: 3,
                    particle_offset_scale: 1.0,
                }),
                split_behavior: None,
            }),
        };
        let java = generate_projectile_java("com.example", &projectile);
        assert!(java.contains("LegacyParticleRegistry.GRAVITY_RING.get()"));
        assert!(java.contains("particleIndex < 3"));
        assert!(java.contains("(this.getRandom().nextDouble() - 0.5D) * 1D"));
        assert!(java.contains("if (this.level().isClientSide())"));
        assert!(java.contains("this.getBoundingBox().inflate(15D, 15D, 15D)"));
        assert!(java.contains("candidate -> candidate != fieldOwner"));
        assert!(java.contains("Math.signum(this.getX() - fieldTarget.getX()) * 0.5D"));
        assert!(java.contains("Math.signum(this.getY() - fieldTarget.getY()) * 0.6D"));
        assert!(java.contains("Math.signum(this.getZ() - fieldTarget.getZ()) * 0.5D"));
        assert!(java.contains("this.tickCount % 5 == 0 && this.distanceTo(fieldTarget) < 3D"));
        assert!(java.contains("CombatDamage.dealMaxHealthDamage(fieldOwner, fieldTarget, 6)"));
        assert!(java.contains("protected double getDefaultGravity() { return 0.0D; }"));
    }

    #[test]
    fn generates_delayed_self_splitter_with_exact_child_count_and_ballistics() {
        let projectile = ProjectileRecord {
            id: "fury_projectile".to_owned(),
            class_name: "EntityFuryProjectile".to_owned(),
            source_path: "EntityFuryProjectile.java".to_owned(),
            bound_item: Some("fury".to_owned()),
            bound_items: vec!["fury".to_owned()],
            primary_bound_items: vec!["fury".to_owned()],
            is_arrow: false,
            is_fireball: false,
            impact: Some(ProjectileImpactProfile {
                area_radius: None,
                area_effects: Vec::new(),
                direct_hit_damage: None,
                kill_target_on_direct_hit: false,
                thrower_heal_max_health_fraction: None,
                child_spawns: Vec::new(),
                rules: Vec::new(),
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
                split_behavior: Some(ProjectileSplitProfile {
                    delay_ticks: 15,
                    child_count: 12,
                    child_velocity: 1.5,
                    child_inaccuracy: 20.0,
                    sound_id: Some("fury_split".to_owned()),
                    sound_volume: 1.5,
                    sound_pitch: 1.0,
                }),
            }),
        };
        let generated = generate_projectile_java("com.example", &projectile);
        assert!(generated.contains("public void setSplitting()"));
        assert!(generated.contains("this.tickCount >= 15"));
        assert!(generated.contains("childIndex < 12"));
        assert!(generated.contains("child.shoot(motion.x, motion.y, motion.z, 1.5F, 20F)"));
        assert!(generated.contains("this.discard();"));
        assert!(generated.contains("ModEntities.PROJECTILE_FURY_PROJECTILE.get()"));
    }

    #[test]
    fn emits_projectile_area_effect_inside_successful_damage_branch() {
        let projectile = ProjectileRecord {
            id: "astral_shot".to_owned(),
            class_name: "EntityAstralShot".to_owned(),
            source_path: "EntityAstralShot.java".to_owned(),
            bound_item: Some("astral_bow".to_owned()),
            bound_items: vec!["astral_bow".to_owned()],
            primary_bound_items: vec!["astral_bow".to_owned()],
            is_arrow: false,
            is_fireball: false,
            impact: Some(ProjectileImpactProfile {
                area_radius: Some(3.0),
                area_effects: vec![ProjectileAreaEffect {
                    effect_registry_name: "distortion".to_owned(),
                    duration_ticks: 300,
                    amplifier: 0,
                    on_successful_hit: true,
                    direct_hit_only: false,
                }],
                direct_hit_damage: None,
                kill_target_on_direct_hit: false,
                thrower_heal_max_health_fraction: None,
                child_spawns: Vec::new(),
                rules: vec![ProjectileImpactRule {
                    form: 0,
                    divisor: 1,
                    multiplier: 1.0,
                    additional_target_multiplier: 0.0,
                    true_damage_multiplier: Some(1.0),
                    upgraded_true_damage_multiplier: None,
                    damage_classes: vec!["Darkborn".to_owned()],
                    attacker_min_fraction: None,
                    attacker_max_fraction: None,
                    target_min_fraction: None,
                    target_max_fraction: None,
                    target_effect: None,
                    target_effect_required: None,
                    consume_target_effect: false,
                    apply_target_effect_duration: None,
                }],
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
            }),
        };
        let generated = generate_projectile_java("com.example", &projectile);
        let success_gate = generated.find("if (damageResult.didSuccessfulHit())")
            .expect("damage success gate");
        let effect_call = generated.find("target.addEffect(new net.minecraft.world.effect.MobEffectInstance")
            .expect("Distortion effect call");
        assert!(effect_call > success_gate, "effect must be emitted after successful-hit gate");
        assert!(generated.contains("ResourceLocation.parse(\"distortion\")"));
        assert!(!generated[..success_gate].contains("target.addEffect("));
    }

    #[test]
    fn direct_hit_projectile_effects_and_thrower_healing_stay_out_of_area_targets() {
        let projectile = ProjectileRecord {
            id: "elementium_prime".to_owned(),
            class_name: "EntityElementiumPrime".to_owned(),
            source_path: "EntityElementiumPrime.java".to_owned(),
            bound_item: Some("prime_elementium_bow".to_owned()),
            bound_items: vec!["prime_elementium_bow".to_owned()],
            primary_bound_items: vec!["prime_elementium_bow".to_owned()],
            is_arrow: false,
            is_fireball: false,
            impact: Some(ProjectileImpactProfile {
                area_radius: Some(5.0),
                area_effects: vec![ProjectileAreaEffect {
                    effect_registry_name: "blighted".to_owned(),
                    duration_ticks: 300,
                    amplifier: 1,
                    on_successful_hit: false,
                    direct_hit_only: true,
                }],
                direct_hit_damage: None,
                kill_target_on_direct_hit: false,
                thrower_heal_max_health_fraction: Some(0.2),
                child_spawns: Vec::new(),
                rules: Vec::new(),
                boost_negative_effects_on_hit: false,
                return_behavior: None,
                block_impact_only: false,
                accumulate_pierced_targets: false,
                excluded_entity_class: None,
                selection_patterns: Vec::new(),
                zero_gravity: false,
                gravity: Some(0.02),
                homing_behavior: None,
                tick_field_behavior: None,
                split_behavior: None,
            }),
        };
        let generated = generate_projectile_java("com.example", &projectile);
        let area_loop = generated.find("for (LivingEntity target : targets)")
            .expect("area damage loop");
        let direct_hit = generated.find("if (result instanceof EntityHitResult entityHit")
            .expect("direct entity-hit branch");
        let effect_call = generated.find("target.addEffect(").expect("direct hit effect");
        let heal_call = generated.find("attacker.heal(attacker.getMaxHealth() * 0.2F)")
            .expect("thrower heal");
        assert!(effect_call > direct_hit);
        assert!(effect_call > area_loop);
        assert!(heal_call > direct_hit);
        assert_eq!(generated.matches("target.addEffect(").count(), 1,
            "direct-hit potion effects must not be applied to every nearby entity");
        assert!(generated.contains("this.getBoundingBox().inflate(5D)"));
    }

    #[test]
    fn generated_launchers_inherit_shooter_motion_only_once() {
        let item = ItemRecord {
            id: "apex".to_owned(),
            class_name: "ItemTheApex".to_owned(),
            source_path: "ItemTheApex.java".to_owned(),
            source_text: r#"
                public class ItemTheApex {
                    public ActionResult<ItemStack> onItemRightClick(World world, EntityPlayer player) {
                        EntityPiercingShot shot = new EntityPiercingShot(world, player);
                        shot.func_184538_a(player, player.rotationPitch, player.rotationYaw, 0.0F, 3.0F, 0.0F);
                        world.spawnEntity(shot);
                        return ActionResult.SUCCESS;
                    }
                }
            "#.to_owned(),
            stack_size: 1,
            kind: "weapon".to_owned(),
            lore: Vec::new(),
            projectile_entity: None,
            food: None,
            durability: None,
            rarity: None,
            fire_resistant: false,
            craft_remainder: None,
            no_repair: false,
            warnings: Vec::new(),
        };
        let projectile = ProjectileRecord {
            id: "entity_piercing_shot".to_owned(),
            class_name: "EntityPiercingShot".to_owned(),
            source_path: "EntityPiercingShot.java".to_owned(),
            bound_item: Some("apex".to_owned()),
            bound_items: vec!["apex".to_owned()],
            primary_bound_items: vec!["apex".to_owned()],
            is_arrow: false,
            is_fireball: false,
            impact: None,
        };
        let generated = generate_projectile_launcher_java(
            "com.example", "ProjectileLauncherApex", &item, &projectile
        );
        assert!(generated.contains("projectile.shootFromRotation("));
        assert!(generated.contains("player.getXRot(), player.getYRot()"));
        assert!(!generated.contains("projectile.setDeltaMovement(projectile.getDeltaMovement().add(player.getDeltaMovement()))"));
    }

    #[test]
    fn arrow_projectiles_expose_item_payload_setter_for_generated_launchers() {
        let projectile = ProjectileRecord {
            id: "irukandji_arrow".to_owned(),
            class_name: "IrukandjiArrow".to_owned(),
            source_path: "EntityIrukandjiArrow.java".to_owned(),
            bound_item: Some("orespawn_skatebow".to_owned()),
            bound_items: vec!["orespawn_skatebow".to_owned(), "orespawn_ultimatebow".to_owned()],
            primary_bound_items: vec!["orespawn_skatebow".to_owned()],
            is_arrow: true,
            is_fireball: false,
            impact: None,
        };
        let java = generate_projectile_java("com.modport.orespawn", &projectile);
        assert!(java.contains("extends AbstractArrow"));
        assert!(java.contains("public void setItem(ItemStack stack)"));
        assert!(java.contains("this.setPickupItemStack(stack);"));
        assert!(java.contains("import net.minecraft.world.item.ItemStack;"));
    }
}


#[cfg(test)]
mod single_branch_mode_launcher_tests {
    use super::*;

    #[test]
    fn preserves_mode_gate_when_only_one_branch_launches_a_projectile() {
        let item = ItemRecord {
            id: "dryads_grip".to_owned(),
            class_name: "ItemDryadsGrip".to_owned(),
            source_path: "ItemDryadsGrip.java".to_owned(),
            source_text: r#"
                public class ItemDryadsGrip extends ItemCooldown implements IModeSelect {
                    public ActionResult<ItemStack> func_77659_a(World worldIn, EntityPlayer playerIn, EnumHand handIn) {
                        ItemStack stack = playerIn.func_184586_b(handIn);
                        int attack_style = stack.func_77978_p().func_74762_e("usetype_data");
                        if (attack_style == 0) {
                            EntityDryadsGripAttack shot = new EntityDryadsGripAttack(worldIn, playerIn);
                            shot.func_184538_a(playerIn, playerIn.field_70125_A, playerIn.field_70177_z, 0.0F, 2.0F, 0.0F);
                            worldIn.func_72838_d(shot);
                        } else {
                            CustomRayTraceResult trace_result = this.simpleBlockTrace(worldIn, playerIn, 60);
                            if (trace_result != null) worldIn.func_175698_g(trace_result.getResultPos());
                        }
                        return super.func_77659_a(worldIn, playerIn, handIn);
                    }
                }
            "#.to_owned(),
            stack_size: 1,
            kind: "weapon".to_owned(),
            lore: Vec::new(),
            projectile_entity: Some("dryads_grip_attack".to_owned()),
            food: None,
            durability: None,
            rarity: None,
            fire_resistant: false,
            craft_remainder: None,
            no_repair: false,
            warnings: Vec::new(),
        };
        let projectile = ProjectileRecord {
            id: "dryads_grip_attack".to_owned(),
            class_name: "EntityDryadsGripAttack".to_owned(),
            source_path: "EntityDryadsGripAttack.java".to_owned(),
            bound_item: Some("dryads_grip".to_owned()),
            bound_items: vec!["dryads_grip".to_owned()],
            primary_bound_items: vec!["dryads_grip".to_owned()],
            is_arrow: false,
            is_fireball: false,
            impact: None,
        };
        let launcher = generate_projectile_launcher_java_for_item_with_projectiles(
            "com.example", "ProjectileLauncherDryadsGrip", &item, &projectile,
            std::slice::from_ref(&projectile), &BTreeMap::new()
        );
        let gate = launcher.find("if (launchVariantValue == 0)")
            .expect("the primary tree shot must stay behind usetype_data == 0");
        let launch_expression = "new ConvertedProjectileEntityDryadsGripAttack(";
        let launch = launcher.find(launch_expression)
            .expect("the primary mode must launch the tree projectile");
        assert!(gate < launch, "projectile spawn must be inside the source mode branch");
        assert_eq!(
            launcher.matches(launch_expression).count(),
            1,
            "the alternate detonation branch must not also launch a projectile"
        );
    }
}

#[cfg(test)]
mod dryads_grip_tree_projectile_tests {
    use super::*;

    #[test]
    fn dryads_grip_projectile_grows_source_tree_and_tethers_nearby_living_entities() {
        let projectile = ProjectileRecord {
            id: "dryads_grip_attack".to_owned(),
            class_name: "EntityDryadsGripAttack".to_owned(),
            source_path: "EntityDryadsGripAttack.java".to_owned(),
            bound_item: Some("dryads_grip".to_owned()),
            bound_items: vec!["dryads_grip".to_owned()],
            primary_bound_items: vec!["dryads_grip".to_owned()],
            is_arrow: false,
            is_fireball: false,
            impact: None,
        };
        let java = generate_projectile_java("com.example", &projectile);
        assert!(java.contains("ModBlocks.BLOCK_LOGS_NITRO.get()"));
        assert!(java.contains("ModBlocks.BLOCK_LEAVES_NITRO.get()"));
        assert!(java.contains("LegacyStatusEffects.applyTethered(target, 400)"));
        assert!(java.contains("offset(-15, -15, -15)"));
        assert!(java.contains("Vec3.atLowerCornerOf(this.modportNitroTreePos.offset(-15, -15, -15))"));
        assert!(java.contains("Vec3.atLowerCornerOf(this.modportNitroTreePos.offset(15, 15, 15))"));
        assert!(java.contains("public void addAdditionalSaveData(CompoundTag tag)"));
        assert!(java.contains("public void readAdditionalSaveData(CompoundTag tag)"));
        assert!(java.contains("MODPORT_NITRO_TREE_LOG_OFFSETS"));
        assert!(java.contains("MODPORT_NITRO_TREE_LEAF_OFFSETS"));
        assert!(java.contains("modportNitroLeafIndex++"));
        assert!(java.contains("tag.putLong(\"ModPortNitroTreePos\""));
        assert!(java.contains("tag.getLong(\"ModPortNitroTreePos\""));
        assert_eq!(java.matches("public void tick()").count(), 1);
    }
}

#[cfg(test)]
mod projectile_lifetime_tests {
    use super::*;

    #[test]
    fn every_generated_projectile_gets_a_persisted_two_minute_lifetime() {
        let projectile = ProjectileRecord {
            id: "water_stuck_test".to_owned(),
            class_name: "EntityWaterStuckTest".to_owned(),
            source_path: "EntityWaterStuckTest.java".to_owned(),
            bound_item: None,
            bound_items: Vec::new(),
            primary_bound_items: Vec::new(),
            is_arrow: false,
            is_fireball: false,
            impact: None,
        };
        let generated = generate_projectile_java("com.example", &projectile);
        assert!(generated.contains("MODPORT_MAX_LIFETIME_TICKS = 2400L"));
        assert!(generated.contains("modport_projectile_fired_at"));
        assert!(generated.contains("this.level().getGameTime()"));
        assert!(generated.contains(">= MODPORT_MAX_LIFETIME_TICKS"));
        assert_eq!(generated.matches("public void tick()").count(), 1);
        assert!(generated.contains("this.modportLifetimeExpired()"));

        let mut returning = projectile.clone();
        returning.id = "returning_lifetime_test".to_owned();
        returning.class_name = "EntityReturningLifetimeTest".to_owned();
        returning.impact = Some(ProjectileImpactProfile {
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
                return_distance: 3.5,
                initial_speed: 0.1,
                maximum_speed: 1.5,
                speed_increment: 0.1,
                flight_timeout_ticks: None,
                essence_tag: None,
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
        let return_java = generate_projectile_java("com.example", &returning);
        assert!(return_java.contains("if (this.getOwner() instanceof Player player) finishReturn(player)"),
            "hard lifetime expiry must restore the locked launcher stack for returning projectiles");
        assert_eq!(return_java.matches("public void tick()").count(), 1);
    }
}


#[cfg(test)]
mod projectile_lifetime_specialized_tick_tests {
    use super::*;

    #[test]
    fn piercing_projectiles_keep_one_tick_override_with_lifetime_guard() {
        let projectile = ProjectileRecord {
            id: "piercing_lifetime_test".to_owned(),
            class_name: "EntityPiercingLifetimeTest".to_owned(),
            source_path: "EntityPiercingLifetimeTest.java".to_owned(),
            bound_item: None,
            bound_items: Vec::new(),
            primary_bound_items: Vec::new(),
            is_arrow: false,
            is_fireball: false,
            impact: Some(ProjectileImpactProfile {
                area_radius: None,
                area_effects: Vec::new(),
                direct_hit_damage: None,
                kill_target_on_direct_hit: false,
                thrower_heal_max_health_fraction: None,
                child_spawns: Vec::new(),
                rules: Vec::new(),
                boost_negative_effects_on_hit: false,
                return_behavior: None,
                block_impact_only: true,
                accumulate_pierced_targets: true,
                excluded_entity_class: None,
                selection_patterns: Vec::new(),
                zero_gravity: false,
                gravity: None,
                homing_behavior: None,
                tick_field_behavior: None,
                split_behavior: None,
            }),
        };
        let generated = generate_projectile_java("com.example", &projectile);
        assert_eq!(generated.matches("public void tick()").count(), 1);
        assert!(generated.contains("this.modportLifetimeExpired()"));
        assert!(generated.contains("modportPiercedTargets"));
    }
}
