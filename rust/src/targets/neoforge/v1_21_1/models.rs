//! NeoForge 1.21.1 armor and entity model Java generation.
//!
//! This module owns target-specific model hierarchy, humanoid-anchor, and
//! procedural-motion emission. Parsed model data and generic animation-clip
//! extraction remain in the shared/MCreator model module.

use anyhow::{bail, Result};
use serde_json::Value;
use std::collections::{BTreeSet, HashMap, HashSet};

use crate::model::{ParsedModel, Part};
use crate::models::java::{java_float, java_identifier, java_string, part_identifiers};
use crate::targets::mcreator::models::{
    animation_is_idle, generate_animation_definition_java, generate_mojmap_model_java, GeneratedAnimationJava,
};

fn armor_name_tokens(value: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut token = String::new();
    let mut previous_was_lower_or_digit = false;

    for ch in value.chars() {
        if !ch.is_ascii_alphanumeric() {
            if !token.is_empty() {
                tokens.push(std::mem::take(&mut token));
            }
            previous_was_lower_or_digit = false;
            continue;
        }
        if ch.is_ascii_uppercase() && previous_was_lower_or_digit && !token.is_empty() {
            tokens.push(std::mem::take(&mut token));
        }
        token.push(ch.to_ascii_lowercase());
        previous_was_lower_or_digit = ch.is_ascii_lowercase() || ch.is_ascii_digit();
    }
    if !token.is_empty() {
        tokens.push(token);
    }
    tokens
}

pub fn inferred_armor_slot_for_part(
    model: &ParsedModel,
    index: usize,
    by_name: &HashMap<String, usize>,
    visited: &mut BTreeSet<usize>,
) -> Option<&'static str> {
    if !visited.insert(index) {
        return None;
    }
    let part = model.parts.get(index)?;
    let tokens = [
        armor_name_tokens(&part.variable),
        armor_name_tokens(&part.name),
        armor_name_tokens(&part.source_name),
    ].concat();
    let has = |words: &[&str]| words.iter().any(|word| tokens.iter().any(|token| token == word));
    if has(&["helmet", "headguard", "head", "helm", "mask", "visor", "goggle", "face", "crown"]) {
        return Some("HEAD");
    }
    if has(&["boot", "boots", "foot", "feet", "shoe", "shoes", "ankle", "toe"]) {
        return Some("FEET");
    }
    if has(&["leg", "legs", "thigh", "shin", "knee", "pants", "greave"]) {
        return Some("LEGS");
    }
    if has(&["body", "torso", "chest", "breast", "arm", "shoulder", "wing", "back", "spine", "belt"]) {
        return Some("CHEST");
    }
    part.parent.as_ref()
        .and_then(|parent| by_name.get(parent))
        .and_then(|parent| inferred_armor_slot_for_part(model, *parent, by_name, visited))
}

/// Vanilla 1.21.x HumanoidModel anchor pivots in model-part coordinates.
fn humanoid_anchor_rest_offset(anchor: &str) -> [f64; 3] {
    match anchor {
        "right_arm" => [-5.0, 2.0, 0.0],
        "left_arm" => [5.0, 2.0, 0.0],
        "right_leg" => [-1.9, 12.0, 0.0],
        "left_leg" => [1.9, 12.0, 0.0],
        _ => [0.0, 0.0, 0.0],
    }
}

/// Emit the legacy armor model with per-equipment-slot visibility groups. Model
/// classes such as Lost Infinity's reusable four-piece ArmorSet contain all
/// four slots in one geometry class; the generated item extension selects the
/// relevant groups while the armor renderer is drawing each item.
pub fn generate_neoforge_armor_model_sources(
    model: &ParsedModel,
    class_name: &str,
    modid: &str,
    package: &str,
) -> Result<NeoForgeEntityModelExport> {
    generate_neoforge_armor_model_sources_for_slot(model, class_name, modid, package, None)
}

/// Keep the generated HierarchicalModel as the animation driver, but attach its
/// custom geometry below vanilla humanoid anchor parts. The armor item adapter
/// wraps the same baked ModelPart tree in HumanoidModel so NeoForge can copy
/// the wearer's head, body and limb poses before rendering.
pub fn generate_neoforge_armor_model_sources_for_slot(
    model: &ParsedModel,
    class_name: &str,
    modid: &str,
    package: &str,
    fallback_piece: Option<&str>,
) -> Result<NeoForgeEntityModelExport> {
    let by_name: HashMap<String, usize> = model.parts.iter().enumerate()
        .map(|(index, part)| (part.name.clone(), index)).collect();
    let identifiers = part_identifiers(&model.parts);
    let fallback_slot = match fallback_piece.unwrap_or("").to_ascii_lowercase().as_str() {
        "helmet" | "head" => Some("HEAD"),
        "body" | "chest" | "chestplate" => Some("CHEST"),
        "leggings" | "legs" => Some("LEGS"),
        "boots" | "feet" => Some("FEET"),
        _ => None,
    };
    let slots: Vec<Option<&'static str>> = (0..model.parts.len()).map(|index| {
        inferred_armor_slot_for_part(model, index, &by_name, &mut BTreeSet::new())
            .or(fallback_slot)
    }).collect();

    // A named head/limb child must not inherit an incompatible torso parent
    // from a legacy ModelRenderer tree (for example, a filtration mask whose
    // source constructor attached it below the body renderer).
    let parsed_parents: Vec<Option<usize>> = model.parts.iter().map(|part| {
        part.parent.as_ref().and_then(|name| by_name.get(name)).copied()
    }).collect();
    let effective_parents: Vec<Option<usize>> = parsed_parents.iter().enumerate().map(|(index, parent)| {
        (*parent).filter(|parent_index| {
            slots[index].is_none() || slots[*parent_index].is_none()
                || slots[index] == slots[*parent_index]
        })
    }).collect();

    let anchor_name = |index: usize| -> Option<&'static str> {
        if effective_parents[index].is_some() { return None; }
        let slot = slots[index]?;
        let part = &model.parts[index];
        let name = format!("{} {} {}", part.variable, part.name, part.source_name).to_ascii_lowercase();
        let left = name.contains("left") || name.contains("lef");
        let right = name.contains("right") || name.contains("rig");
        let arm = name.contains("arm") || name.contains("shoulder");
        let leg = name.contains("leg") || name.contains("foot") || name.contains("boot");
        match slot {
            "HEAD" => Some("head"),
            "CHEST" if arm && left => Some("left_arm"),
            "CHEST" if arm && right => Some("right_arm"),
            "CHEST" => Some("body"),
            "LEGS" if leg && left => Some("left_leg"),
            "LEGS" if leg && right => Some("right_leg"),
            "LEGS" => Some("body"),
            "FEET" if left => Some("left_leg"),
            "FEET" if right => Some("right_leg"),
            "FEET" => Some("body"),
            _ => None,
        }
    };

    // The legacy ModelBiped renderer parts already include vanilla pivots
    // (for example rightArm=[-5,2,0]). Once they are parented under matching
    // HumanoidModel anchors those pivots would be applied twice. Convert only
    // those reparented roots into anchor-local coordinates, preserving any
    // custom offset authored by the source model.
    let mut export_model = model.clone();
    for index in 0..model.parts.len() {
        if let Some(anchor) = anchor_name(index) {
            let rest = humanoid_anchor_rest_offset(anchor);
            for axis in 0..3 {
                export_model.parts[index].offset[axis] -= rest[axis];
            }
        }
    }
    let mut export = generate_neoforge_entity_model_sources(&export_model, class_name, modid, package)?;

    let anchor_variables = [
        ("head", "bridgeHeadAnchor"),
        ("hat", "bridgeHatAnchor"),
        ("body", "bridgeBodyAnchor"),
        ("right_arm", "bridgeRightArmAnchor"),
        ("left_arm", "bridgeLeftArmAnchor"),
        ("right_leg", "bridgeRightLegAnchor"),
        ("left_leg", "bridgeLeftLegAnchor"),
    ];
    let anchor_variable = |name: &str| -> Option<&'static str> {
        anchor_variables.iter().find(|(part, _)| *part == name).map(|(_, variable)| *variable)
    };

    let layer_root = "PartDefinition partdefinition = meshdefinition.getRoot();\n";
    if !export.source.contains(layer_root) {
        bail!("Generated armor model '{}' did not contain its model-layer root.", export.class_name);
    }
    let anchor_definitions = anchor_variables.iter().map(|(part, variable)| {
        format!(
            "\t\tPartDefinition {variable} = partdefinition.addOrReplaceChild(\"{part}\", CubeListBuilder.create(), PartPose.ZERO);\n"
        )
    }).collect::<String>();
    export.source = export.source.replacen(
        layer_root,
        &format!("{layer_root}{anchor_definitions}"),
        1,
    );

    for index in 0..model.parts.len() {
        let original_parent = parsed_parents[index];
        let effective_parent = effective_parents[index];
        let anchor = anchor_name(index);
        let old_definition_parent = original_parent.map(|parent| identifiers[parent].as_str())
            .unwrap_or("partdefinition");
        let new_definition_parent = effective_parent.map(|parent| identifiers[parent].as_str())
            .or_else(|| anchor.and_then(anchor_variable))
            .unwrap_or("partdefinition");
        if old_definition_parent != new_definition_parent {
            let old = format!(
                "PartDefinition {} = {}.addOrReplaceChild(",
                identifiers[index], old_definition_parent
            );
            let new = format!(
                "PartDefinition {} = {}.addOrReplaceChild(",
                identifiers[index], new_definition_parent
            );
            if !export.source.contains(&old) {
                bail!(
                    "Generated armor model '{}' did not contain part-definition parent '{}' for '{}'.",
                    export.class_name, old_definition_parent, model.parts[index].name
                );
            }
            export.source = export.source.replace(&old, &new);
        }

        let old_constructor_parent = original_parent.map(|parent| format!("this.{}", identifiers[parent]))
            .unwrap_or_else(|| "root".to_owned());
        let new_constructor_parent = effective_parent.map(|parent| format!("this.{}", identifiers[parent]))
            .or_else(|| anchor.map(|name| format!("root.getChild({})", java_string(name))))
            .unwrap_or_else(|| "root".to_owned());
        if old_constructor_parent != new_constructor_parent {
            let old = format!(
                "this.{} = {}.getChild({});",
                identifiers[index], old_constructor_parent, java_string(&model.parts[index].name)
            );
            let new = format!(
                "this.{} = {}.getChild({});",
                identifiers[index], new_constructor_parent, java_string(&model.parts[index].name)
            );
            if !export.source.contains(&old) {
                bail!(
                    "Generated armor model '{}' did not contain constructor parent '{}' for '{}'.",
                    export.class_name, old_constructor_parent, model.parts[index].name
                );
            }
            export.source = export.source.replace(&old, &new);
        }
    }

    // Reset each custom part without touching the humanoid anchors. Resetting the
    // complete tree would erase the wearer pose copied into those anchors.
    let mut reset_calls = String::new();
    for index in 0..model.parts.len() {
        reset_calls.push_str(&format!("\t\tthis.{}.resetPose();\n", identifiers[index]));
    }
    if reset_calls.is_empty() {
        reset_calls.push_str("\t\tthis.root.getAllParts().forEach(ModelPart::resetPose);\n");
    }
    let reset_all = "\t\tthis.root.getAllParts().forEach(ModelPart::resetPose);\n";
    if !export.source.contains(reset_all) {
        bail!("Generated armor model '{}' did not contain its animation pose reset.", export.class_name);
    }
    export.source = export.source.replacen(reset_all, &reset_calls, 1);

    // Worn armor is posed by the wearer's humanoid model (head look, limb swing). The generic
    // mob motion would add those rotations a second time, exaggerating the head and limbs.
    export.source = export.source.lines()
        .filter(|line| !line.contains("Generic legacy motion") && !(line.contains("getAnyDescendantWithName(") && line.contains("ifPresent(")))
        .collect::<Vec<_>>().join("\n") + "\n";

    // Preserve source-driven procedural root rotations on the custom bone.
    let mut runtime_rotations = String::new();
    for runtime in &model.render_runtime_rotations {
        let Some(axis) = runtime.get("axis").and_then(Value::as_str) else { continue; };
        let field = match axis { "X" => "xRot", "Y" => "yRot", "Z" => "zRot", _ => continue };
        let speed = runtime.get("speed").and_then(Value::as_f64).unwrap_or(0.0);
        let degrees = runtime.get("degrees").and_then(Value::as_bool).unwrap_or(false);
        let speed_radians = if degrees { speed.to_radians() } else { speed };
        let sources: BTreeSet<String> = runtime.get("parts").and_then(Value::as_array)
            .into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect();
        for index in 0..model.parts.len() {
            if effective_parents[index].is_some() { continue; }
            let part = &model.parts[index];
            let source = if part.source_name.is_empty() { &part.name } else { &part.source_name };
            if sources.contains(source) {
                runtime_rotations.push_str(&format!(
                    "\t\tthis.{}.{} += this.bridgeAgeInTicks * {};\n",
                    identifiers[index], field, java_float(speed_radians)?
                ));
            }
        }
    }
    if !runtime_rotations.is_empty() {
        let setup_end = "\t}\n\n\t@Override\n\tpublic void renderToBuffer";
        if !export.source.contains(setup_end) {
            bail!("Generated armor model '{}' did not contain its setupAnim boundary.", export.class_name);
        }
        export.source = export.source.replacen(
            setup_end,
            &format!("{runtime_rotations}{setup_end}"),
            1,
        );
    }

    let method = String::from(
        "\n\tpublic void setArmorSlot(EquipmentSlot equipmentSlot) {\n         \t\t// HumanoidArmorLayer controls visibility on the seven vanilla anchor parts.\n         \t\t// Keep nested custom geometry visible; filtering it again here hides shared-set helmets.\n         \t}\n"
    );
    export.source = export.source.replacen(
        "import net.minecraft.world.entity.Entity;\n",
        "import net.minecraft.world.entity.Entity;\nimport net.minecraft.world.entity.EquipmentSlot;\n",
        1,
    );
    let closing = export.source.rfind("\n}").context("Generated armor model has no class terminator")?;
    export.source.insert_str(closing, &method);
    Ok(export)
}


pub struct NeoForgeEntityModelExport {
    pub class_name: String,
    pub source: String,
    pub animation_source: Option<String>,
    pub animation_records: Vec<McreatorAnimationRecord>,
    pub part_count: usize,
    pub cube_count: usize,
}

/// Produce a self-contained native 1.21.1 HierarchicalModel and its optional
/// AnimationDefinition companion. This is separate from the MCreator source
/// bridge because the NeoForge porter registers model layers and renderers itself.
/// Split a legacy renderer name into lowercase tokens: `LLegFront2` ->
/// `["l", "leg", "front", "2"]`, `wing_right` -> `["wing", "right"]`.
pub(crate) fn motion_tokens(name: &str) -> Vec<String> {
    let chars: Vec<char> = name.chars().collect();
    let mut tokens = Vec::new();
    let mut current = String::new();
    for (index, &ch) in chars.iter().enumerate() {
        if !ch.is_ascii_alphanumeric() {
            if !current.is_empty() { tokens.push(std::mem::take(&mut current)); }
            continue;
        }
        let previous = index.checked_sub(1).map(|i| chars[i]);
        let next = chars.get(index + 1).copied();
        let boundary = match previous {
            Some(prev) if prev.is_ascii_alphanumeric() => {
                (ch.is_ascii_uppercase() && prev.is_ascii_lowercase())
                    || (ch.is_ascii_uppercase() && prev.is_ascii_uppercase() && next.is_some_and(|n| n.is_ascii_lowercase()))
                    || (ch.is_ascii_digit() != prev.is_ascii_digit())
            }
            _ => false,
        };
        if boundary && !current.is_empty() { tokens.push(std::mem::take(&mut current)); }
        current.push(ch.to_ascii_lowercase());
    }
    if !current.is_empty() { tokens.push(current); }
    tokens
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum MotionRole { Head, Leg, Arm, Wing, Tail }

pub(crate) fn motion_role(tokens: &[String]) -> Option<MotionRole> {
    let has = |words: &[&str]| tokens.iter().any(|token| {
        words.iter().any(|word| {
            token == word || token.strip_prefix(word).is_some_and(|suffix| {
                suffix.is_empty() || suffix == "s" || suffix.chars().all(|ch| ch.is_ascii_digit())
            })
        })
    });
    if has(&["wing"]) { Some(MotionRole::Wing) }
    else if has(&["tail"]) { Some(MotionRole::Tail) }
    else if has(&["leg", "thigh", "foot", "feet"]) { Some(MotionRole::Leg) }
    else if has(&["arm", "hand", "knife"]) { Some(MotionRole::Arm) }
    else if has(&["head", "skull", "cranium"]) { Some(MotionRole::Head) }
    else { None }
}

fn motion_tokens_for_part(part: &Part) -> Vec<String> {
    let mut tokens = Vec::new();
    for name in [&part.name, &part.variable, &part.source_name] {
        for token in motion_tokens(name) {
            if !tokens.contains(&token) { tokens.push(token); }
        }
    }
    tokens
}

/// -1 for right, +1 for left, 0 when the name does not say.
pub(crate) fn motion_side(tokens: &[String]) -> i32 {
    if tokens.iter().any(|t| t == "right" || t == "r") { -1 }
    else if tokens.iter().any(|t| t == "left" || t == "l") { 1 }
    else { 0 }
}

/// Generic 1.7.10/1.12-style motion for models whose renderer formulas were not
/// recovered as clips: head look, alternating limb swing (ModelBiped/ModelQuadruped
/// cadence), wing flaps and tail sway. Only the outermost part of each role is
/// driven so nested segments are not rotated twice; tail segments chain a small
/// lagging sway. Applied on top of resetPose, so bind poses are preserved.
pub(crate) fn procedural_motion_java(model: &ParsedModel, walk: bool, idle: bool) -> String {
    let mut by_name = HashMap::<&str, &Part>::new();
    for part in &model.parts {
        for alias in [&part.name, &part.variable, &part.source_name] {
            if !alias.is_empty() { by_name.entry(alias.as_str()).or_insert(part); }
        }
    }
    let role_of = |part: &Part| motion_role(&motion_tokens_for_part(part));
    let ancestor_has_role = |part: &Part, role: MotionRole| -> bool {
        let mut parent = part.parent.as_deref();
        let mut guard = 0;
        while let Some(name) = parent {
            guard += 1;
            if guard > 64 { break; }
            let Some(ancestor) = by_name.get(name) else { break };
            if role_of(ancestor) == Some(role) { return true; }
            parent = ancestor.parent.as_deref();
        }
        false
    };
    let mut lines = Vec::new();
    let mut head_done = false;
    let mut leg_index = 0usize;
    let mut arm_index = 0usize;
    let mut tail_depth = 0usize;
    for part in &model.parts {
        let tokens = motion_tokens_for_part(part);
        let Some(role) = motion_role(&tokens) else { continue };
        let side = motion_side(&tokens);
        let target = format!("this.getAnyDescendantWithName({}).ifPresent(part -> ", java_string(&part.name));
        match role {
            MotionRole::Head => {
                if head_done || ancestor_has_role(part, MotionRole::Head) { continue; }
                head_done = true;
                lines.push(format!("{target}{{ part.yRot += netHeadYaw * ((float) Math.PI / 180.0F); part.xRot += headPitch * ((float) Math.PI / 180.0F); }});"));
            }
            MotionRole::Leg | MotionRole::Arm if walk => {
                if ancestor_has_role(part, MotionRole::Leg) || ancestor_has_role(part, MotionRole::Arm) { continue; }
                let index = if role == MotionRole::Leg { leg_index += 1; leg_index } else { arm_index += 1; arm_index };
                // Named sides alternate left/right; unnamed (leg1..leg4) use a
                // diagonal trot: 1 & 4 in phase, 2 & 3 opposite.
                let mut phase_flip = match side {
                    1 => true,
                    -1 => false,
                    _ => matches!(index % 4, 2 | 3),
                };
                if tokens.iter().any(|t| matches!(t.as_str(), "back" | "hind" | "rear" | "b")) && side != 0 { phase_flip = !phase_flip; }
                if role == MotionRole::Arm { phase_flip = !phase_flip; }
                let phase = if phase_flip { " + (float) Math.PI" } else { "" };
                let amplitude = if role == MotionRole::Leg { "1.4F" } else { "1.0F" };
                lines.push(format!("{target}part.xRot += Mth.cos(limbSwing * 0.6662F{phase}) * {amplitude} * limbSwingAmount);"));
            }
            MotionRole::Wing if idle => {
                if ancestor_has_role(part, MotionRole::Wing) { continue; }
                let sign = if side < 0 { "-" } else { "" };
                lines.push(format!("{target}part.zRot += {sign}Mth.sin(ageInTicks * 0.3F) * 0.35F);"));
            }
            MotionRole::Tail => {
                let depth = tail_depth;
                tail_depth += 1;
                let lag = format!("{}.0F", depth);
                let mut motion = String::new();
                if idle { motion.push_str(&format!("part.yRot += Mth.sin(ageInTicks * 0.1F - {lag} * 0.5F) * 0.12F; ")); }
                if walk && !ancestor_has_role(part, MotionRole::Tail) {
                    motion.push_str("part.yRot += Mth.cos(limbSwing * 0.6662F) * 0.4F * limbSwingAmount; ");
                }
                if !motion.is_empty() { lines.push(format!("{target}{{ {motion}}});")); }
            }
            _ => {}
        }
    }
    if lines.is_empty() { return String::new(); }
    let mut out = String::from("\t\t// Generic legacy motion (no renderer clip recovered for these parts).\n");
    for line in lines { out.push_str("\t\t"); out.push_str(&line); out.push('\n'); }
    out
}

pub fn generate_neoforge_entity_model_sources(
    model: &ParsedModel,
    class_name: &str,
    modid: &str,
    package: &str,
) -> Result<NeoForgeEntityModelExport> {
    generate_neoforge_entity_model_sources_with_motion(model, class_name, modid, package, None)
}

/// Produce a static native entity model with no recovered keyframe or
/// name-inferred procedural animation. Used for entities that represent
/// stationary visual pickups rather than living animated mobs.
pub fn generate_neoforge_static_entity_model_sources(
    model: &ParsedModel,
    class_name: &str,
    modid: &str,
    package: &str,
) -> Result<NeoForgeEntityModelExport> {
    let mut static_model = model.clone();
    static_model.blockbench_animations.clear();
    static_model.render_runtime_rotations.clear();
    generate_neoforge_entity_model_sources_internal(
        &static_model, class_name, modid, package, None, false
    )
}

/// Like [`generate_neoforge_entity_model_sources`], but when the original compiled model class is
/// supplied its hand-written rotation code is translated and used instead of name-based guessing.
pub fn generate_neoforge_entity_model_sources_with_motion(
    model: &ParsedModel,
    class_name: &str,
    modid: &str,
    package: &str,
    legacy_class: Option<&crate::bytecode::ClassFile>,
) -> Result<NeoForgeEntityModelExport> {
    generate_neoforge_entity_model_sources_internal(
        model, class_name, modid, package, legacy_class, true
    )
}

fn generate_neoforge_entity_model_sources_internal(
    model: &ParsedModel,
    class_name: &str,
    modid: &str,
    package: &str,
    legacy_class: Option<&crate::bytecode::ClassFile>,
    animate: bool,
) -> Result<NeoForgeEntityModelExport> {
    let identifiers = part_identifiers(&model.parts);
    let motion = if animate { legacy_class.and_then(|class| {
        let by_variable: HashMap<&str, &String> = model.parts.iter().zip(identifiers.iter())
            .flat_map(|(part, identifier)| {
                [&part.variable, &part.name, &part.source_name].into_iter()
                    .filter(|name| !name.is_empty())
                    .map(move |name| (name.as_str(), identifier))
            }).collect();
        crate::legacy_model_motion::translate_model_motion(class, &|name| by_variable.get(name).map(|id| (*id).clone()))
    }) } else { None };
    let class_name = java_identifier(class_name, "ConvertedEntityModel");
    let generated_animation = if animate {
        generate_animation_definition_java(model, &class_name)?
    } else {
        None
    };
    let mut source = generate_mojmap_model_java(model, &class_name, modid)?;
    // The shared MCreator writer retains its historical imports and color
    // arguments. A native 1.21.1 HierarchicalModel uses ModelPart's
    // packed-color render overload and the PartPose type in geom, not builders.
    let old_render_signature = "\tpublic void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay,\n\t\t\tfloat red, float green, float blue, float alpha) {";
    let new_render_signature = "\tpublic void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay, int packedColor) {";
    if !source.contains(old_render_signature) {
        bail!("Generated base model '{}' did not contain the expected MCreator render signature.", class_name);
    }
    source = source.replace(old_render_signature, new_render_signature);
    source = source.replace(", red, green, blue, alpha);", ", packedColor);");

    let old_header = format!(
        "public class {class_name}<T extends Entity> extends EntityModel<T> {{"
    );
    let new_header = format!(
        "public class {class_name}<T extends Entity> extends HierarchicalModel<T> {{\n\tprivate final ModelPart root;"
    );
    if !source.contains(&old_header) {
        bail!("Generated base model '{}' did not contain the expected EntityModel header.", class_name);
    }
    source = source.replace(&old_header, &new_header);

    let constructor = format!("\tpublic {class_name}(ModelPart root) {{\n");
    if !source.contains(&constructor) {
        bail!("Generated base model '{}' did not contain its root constructor.", class_name);
    }
    source = source.replace(
        &constructor,
        &format!("{constructor}\t\tthis.root = root;\n"),
    );

    let root_getter_anchor = "\t}\n\n\tpublic static LayerDefinition createBodyLayer()";
    if !source.contains(root_getter_anchor) {
        bail!("Generated base model '{}' did not contain its layer-definition boundary.", class_name);
    }
    source = source.replace(
        root_getter_anchor,
        "\t}\n\n\t@Override\n\tpublic ModelPart root() {\n\t\treturn this.root;\n\t}\n\n\tpublic static LayerDefinition createBodyLayer()",
    );

    let mut animation_calls = String::from(
        "\t\tthis.root.getAllParts().forEach(ModelPart::resetPose);\n"
    );
    if let Some(animation) = generated_animation.as_ref() {
        let animation_class = format!("{class_name}Animation");
        for record in &animation.records {
            if !record.looping {
                continue;
            }
            if record.walking {
                animation_calls.push_str(&format!(
                    "\t\tif (limbSwingAmount > 0.0001F) KeyframeAnimations.animate(this, {animation_class}.{field}, (long) (limbSwing * 50.0F), limbSwingAmount, new Vector3f());\n",
                    field = record.field
                ));
            } else if animation_is_idle(&record.source_name) {
                animation_calls.push_str(&format!(
                    "\t\tKeyframeAnimations.animate(this, {animation_class}.{field}, (long) (ageInTicks * 50.0F), 1.0F, new Vector3f());\n",
                    field = record.field
                ));
            }
            // Non-looping clips remain definitions for later event/state triggers.
        }
    }
    let has_walk_clip = generated_animation.as_ref()
        .is_some_and(|animation| animation.records.iter().any(|record| record.walking));
    let has_idle_clip = generated_animation.as_ref().is_some_and(|animation| {
        animation.records.iter().any(|record| animation_is_idle(&record.source_name))
    });
    if animate {
        if let Some(motion) = motion.as_ref() {
            // The original model's own rotation code replaces generic name-based motion.
            animation_calls = format!(
                "\t\tthis.root.getAllParts().forEach(ModelPart::resetPose);\n{}",
                motion.entry_call
            );
        } else {
            animation_calls.push_str(&procedural_motion_java(model, !has_walk_clip, !has_idle_clip));
        }
    }
    let old_setup = format!(
        "\tpublic void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {{\n\t\tthis.bridgeAgeInTicks = ageInTicks;\n\t\t// AnimationDefinition clips are linked by the generated MCreator living-entity element.\n\t}}"
    );
    let new_setup = format!(
        "\tpublic void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {{\n\t\tthis.bridgeAgeInTicks = ageInTicks;\n{animation_calls}\t}}"
    );
    if !source.contains(&old_setup) {
        bail!("Generated base model '{}' did not contain the expected setupAnim body.", class_name);
    }
    source = source.replace(&old_setup, &new_setup);
    if let Some(motion) = motion.as_ref() {
        let anchor = "\t@Override\n\tpublic void renderToBuffer(";
        if let Some(position) = source.find(anchor) {
            source.insert_str(position, &format!("{}\n", motion.members));
        }
    }

    let imports = format!(r#"package {package}.client.model;

import com.mojang.blaze3d.vertex.PoseStack;
import com.mojang.blaze3d.vertex.VertexConsumer;
import com.mojang.math.Axis;
import net.minecraft.client.animation.KeyframeAnimations;
import net.minecraft.client.model.HierarchicalModel;
import net.minecraft.client.model.geom.ModelLayerLocation;
import net.minecraft.client.model.geom.ModelPart;
import net.minecraft.client.model.geom.builders.CubeDeformation;
import net.minecraft.client.model.geom.builders.CubeListBuilder;
import net.minecraft.client.model.geom.builders.LayerDefinition;
import net.minecraft.client.model.geom.builders.MeshDefinition;
import net.minecraft.client.model.geom.builders.PartDefinition;
import net.minecraft.client.model.geom.PartPose;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.util.Mth;
import net.minecraft.world.entity.Entity;
import org.joml.Vector3f;

"#);
    source = source.replacen(
        "// Generated by MojModelBridge native Rust from reconstructed model geometry\n// MCreator import format: Mojmap 1.21.x / Modded Entity\nimport com.mojang.math.Axis;\n\n",
        "",
        1,
    );
    source = format!("{imports}{source}");
    if generated_animation.is_some() {
        source = source.replace(
            "import net.minecraft.world.entity.Entity;\n",
            &format!("import net.minecraft.world.entity.Entity;\nimport {package}.client.model.animation.*;\n"),
        );
    }

    let animation_source = generated_animation.as_ref().map(|animation| {
        let animation_imports = format!(r#"package {package}.client.model.animation;

import net.minecraft.client.animation.AnimationChannel;
import net.minecraft.client.animation.AnimationDefinition;
import net.minecraft.client.animation.Keyframe;
import net.minecraft.client.animation.KeyframeAnimations;

"#);
        format!("{animation_imports}{}", animation.source)
    });
    let animation_records = generated_animation
        .map(|animation| animation.records)
        .unwrap_or_default();

    Ok(NeoForgeEntityModelExport {
        class_name,
        source,
        animation_source,
        animation_records,
        part_count: model.parts.len(),
        cube_count: model.cube_count(),
    })
}

