//! MCreator model and animation export. Source model parsing remains shared through the common model and Java parsing modules.

use anyhow::{bail, Context, Result};
use serde::Serialize;
use serde_json::Value;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use crate::bytecode::parse_any_model_class;
use crate::model::{expand_render_instances, ParsedModel, Part};
use crate::source::parse_java_model;

#[derive(Debug, Clone, Serialize)]
pub struct McreatorAnimationRecord {
    pub field: String,
    pub source_name: String,
    pub length: f64,
    pub channel_count: usize,
    pub helper_count: usize,
    pub walking: bool,
    pub looping: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ModelSourceExport {
    pub source: PathBuf,
    pub model_path: PathBuf,
    pub animation_path: Option<PathBuf>,
    pub class_name: String,
    pub part_count: usize,
    pub cube_count: usize,
    pub animations: Vec<McreatorAnimationRecord>,
    pub warnings: Vec<String>,
}

fn animation_name_tokens(value: &str) -> HashSet<String> {
    let chars: Vec<char> = value.chars().collect();
    let mut tokens = HashSet::new();
    let mut current = String::new();
    for (index, ch) in chars.iter().copied().enumerate() {
        if !ch.is_ascii_alphanumeric() {
            if !current.is_empty() {
                tokens.insert(std::mem::take(&mut current));
            }
            continue;
        }
        let previous = index.checked_sub(1).map(|i| chars[i]);
        let next = chars.get(index + 1).copied();
        let camel_boundary = ch.is_ascii_uppercase()
            && previous.is_some_and(|prev| {
                prev.is_ascii_lowercase()
                    || (prev.is_ascii_uppercase() && next.is_some_and(|next| next.is_ascii_lowercase()))
            });
        if camel_boundary && !current.is_empty() {
            tokens.insert(std::mem::take(&mut current));
        }
        current.push(ch.to_ascii_lowercase());
    }
    if !current.is_empty() {
        tokens.insert(current);
    }
    tokens
}

fn animation_name_has_any_token(name: &str, candidates: &[&str]) -> bool {
    let tokens = animation_name_tokens(name);
    candidates.iter().any(|candidate| tokens.contains(*candidate))
}

fn animation_is_walking(name: &str) -> bool {
    animation_name_has_any_token(name, &["walk", "run"])
}

fn animation_is_idle(name: &str) -> bool {
    animation_name_has_any_token(name, &["idle", "stand", "rest", "hover", "fly", "swim", "flap"])
}

fn animation_should_loop(clip: &Value, name: &str) -> bool {
    let explicit = match clip.get("loop") {
        Some(Value::Bool(value)) => Some(*value),
        Some(Value::String(value)) => {
            let mode = value.trim().to_ascii_lowercase();
            if mode.is_empty() { None }
            else { Some(matches!(mode.as_str(), "loop" | "true" | "yes")) }
        }
        _ => None,
    };
    explicit.unwrap_or_else(|| {
        let one_shot = animation_name_has_any_token(
            name,
            &["attack", "hurt", "death", "die", "hit", "spawn", "bite", "swing", "interact", "cast"],
        );
        !one_shot && animation_name_has_any_token(
            name,
            &["walk", "run", "idle", "stand", "rest", "hover", "fly", "swim", "flap"],
        )
    })
}

fn java_identifier(value: &str, fallback: &str) -> String {
    const KEYWORDS: &[&str] = &[
        "abstract", "assert", "boolean", "break", "byte", "case", "catch", "char", "class",
        "const", "continue", "default", "do", "double", "else", "enum", "extends", "final",
        "finally", "float", "for", "goto", "if", "implements", "import", "instanceof", "int",
        "interface", "long", "native", "new", "package", "private", "protected", "public",
        "return", "short", "static", "strictfp", "super", "switch", "synchronized", "this",
        "throw", "throws", "transient", "try", "void", "volatile", "while", "record", "sealed",
    ];
    let mut result: String = value.chars()
        .map(|ch| if ch.is_ascii_alphanumeric() || ch == '_' || ch == '$' { ch } else { '_' })
        .collect();
    if result.is_empty() { result = fallback.to_owned(); }
    if result.chars().next().map(|ch| ch.is_ascii_digit()).unwrap_or(false) {
        result.insert(0, '_');
    }
    if KEYWORDS.contains(&result.as_str()) { result.push('_'); }
    result
}

fn java_string(value: &str) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "\"\"".to_owned())
}

fn java_float(value: f64) -> Result<String> {
    if !value.is_finite() { bail!("Cannot emit a non-finite Java float literal."); }
    let value = if value.abs() < 5e-8 { 0.0 } else { value };
    let mut text = format!("{value:.7}");
    while text.contains('.') && text.ends_with('0') { text.pop(); }
    if text.ends_with('.') { text.push('0'); }
    if !text.contains('.') { text.push_str(".0"); }
    Ok(format!("{text}F"))
}

fn snake_case(value: &str) -> String {
    let chars: Vec<char> = value.chars().collect();
    let mut output = String::new();
    for (index, ch) in chars.iter().copied().enumerate() {
        if ch.is_ascii_uppercase() && index > 0 {
            let previous = chars[index - 1];
            if previous.is_ascii_lowercase() || previous.is_ascii_digit() {
                output.push('_');
            }
        }
        if ch.is_ascii_alphanumeric() {
            output.push(ch.to_ascii_lowercase());
        } else if !output.is_empty() && !output.ends_with('_') {
            output.push('_');
        }
    }
    let output = output.trim_matches('_').to_owned();
    if output.is_empty() { "converted_entity".to_owned() } else { output }
}

fn pascal_case(value: &str) -> String {
    let mut output = String::new();
    let mut upper = true;
    for ch in value.chars() {
        if !ch.is_ascii_alphanumeric() {
            upper = true;
            continue;
        }
        if upper {
            output.push(ch.to_ascii_uppercase());
            upper = false;
        } else {
            output.push(ch);
        }
    }
    if output.is_empty() { output = "ConvertedAnimation".to_owned(); }
    if output.chars().next().map(|ch| ch.is_ascii_digit()).unwrap_or(false) {
        output.insert_str(0, "Converted");
    }
    output
}

fn part_order(parts: &[Part]) -> Result<Vec<usize>> {
    let mut by_name = HashMap::<String, usize>::new();
    for (index, part) in parts.iter().enumerate() {
        if by_name.insert(part.name.clone(), index).is_some() {
            bail!("MCreator model export found duplicate part name '{}'.", part.name);
        }
    }

    fn visit(
        index: usize,
        parts: &[Part],
        by_name: &HashMap<String, usize>,
        state: &mut [u8],
        result: &mut Vec<usize>,
    ) -> Result<()> {
        match state[index] {
            2 => return Ok(()),
            1 => bail!("Cyclic model hierarchy involving '{}'.", parts[index].name),
            _ => {}
        }
        state[index] = 1;
        if let Some(parent) = parts[index].parent.as_ref().and_then(|name| by_name.get(name)).copied() {
            visit(parent, parts, by_name, state, result)?;
        }
        state[index] = 2;
        result.push(index);
        Ok(())
    }

    let mut sorted: Vec<usize> = (0..parts.len()).collect();
    sorted.sort_by_key(|index| (parts[*index].source_index, *index));
    let mut state = vec![0u8; parts.len()];
    let mut result = Vec::with_capacity(parts.len());
    for index in sorted {
        visit(index, parts, &by_name, &mut state, &mut result)?;
    }
    Ok(result)
}

fn part_identifiers(parts: &[Part]) -> Vec<String> {
    let mut used = HashSet::<String>::new();
    parts.iter().enumerate().map(|(index, part)| {
        let base = java_identifier(
            if part.variable.is_empty() { &part.name } else { &part.variable },
            &format!("part{index}"),
        );
        let mut candidate = base.clone();
        let mut suffix = 2usize;
        while candidate.eq_ignore_ascii_case("root") || !used.insert(candidate.to_ascii_lowercase()) {
            candidate = format!("{base}_{suffix}");
            suffix += 1;
        }
        candidate
    }).collect()
}

/// Generate the Mojmap 1.21.x EntityModel source consumed by the MCreator
/// source bridge. The generated file is a class fragment; package/import headers
/// are added by the workspace bridge when it copies the model into src/main/java.
pub fn generate_mojmap_model_java(model: &ParsedModel, class_name: &str, modid: &str) -> Result<String> {
    if model.parts.is_empty() { bail!("Cannot generate a MCreator model with no parts."); }
    let class_name = java_identifier(class_name, "ConvertedEntityModel");
    let order = part_order(&model.parts)?;
    let identifiers = part_identifiers(&model.parts);
    let by_name: HashMap<String, usize> = model.parts.iter().enumerate()
        .map(|(index, part)| (part.name.clone(), index)).collect();

    let mut lines = vec![
        "// Generated by MojModelBridge native Rust from reconstructed model geometry".to_owned(),
        "// MCreator import format: Mojmap 1.21.x / Modded Entity".to_owned(),
        "import com.mojang.math.Axis;".to_owned(),
        String::new(),
        format!("public class {class_name}<T extends Entity> extends EntityModel<T> {{"),
        "\tprivate float bridgeAgeInTicks;".to_owned(),
        "\tpublic static final ModelLayerLocation LAYER_LOCATION = new ModelLayerLocation(".to_owned(),
        format!(
            "\t\t\tResourceLocation.fromNamespaceAndPath({}, {}), \"main\");",
            java_string(modid), java_string(&snake_case(&class_name))
        ),
    ];

    for index in &order {
        lines.push(format!("\tprivate final ModelPart {};", identifiers[*index]));
    }
    lines.extend([
        String::new(),
        format!("\tpublic {class_name}(ModelPart root) {{"),
    ]);

    for index in &order {
        let part = &model.parts[*index];
        let parent = part.parent.as_ref().and_then(|name| by_name.get(name)).copied();
        let parent_expression = parent.map(|parent| format!("this.{}", identifiers[parent]))
            .unwrap_or_else(|| "root".to_owned());
        lines.push(format!(
            "\t\tthis.{} = {}.getChild({});",
            identifiers[*index], parent_expression, java_string(&part.name)
        ));
    }
    lines.extend([
        "\t}".to_owned(),
        String::new(),
        "\tpublic static LayerDefinition createBodyLayer() {".to_owned(),
        "\t\tMeshDefinition meshdefinition = new MeshDefinition();".to_owned(),
        "\t\tPartDefinition partdefinition = meshdefinition.getRoot();".to_owned(),
        String::new(),
    ]);

    for index in &order {
        let part = &model.parts[*index];
        let parent = part.parent.as_ref().and_then(|name| by_name.get(name)).copied();
        let parent_identifier = parent.map(|parent| identifiers[parent].as_str()).unwrap_or("partdefinition");
        let mut builder = "CubeListBuilder.create()".to_owned();
        for cube in &part.cubes {
            builder.push_str(&format!(".texOffs({}, {})", cube.uv_x, cube.uv_y));
            if cube.mirror { builder.push_str(".mirror()"); }
            builder.push_str(&format!(
                ".addBox({}, {}, {}, {}, {}, {}, new CubeDeformation({}))",
                java_float(cube.x)?, java_float(cube.y)?, java_float(cube.z)?,
                java_float(cube.dx)?, java_float(cube.dy)?, java_float(cube.dz)?,
                java_float(cube.inflate)?
            ));
            if cube.mirror { builder.push_str(".mirror(false)"); }
        }
        let [ox, oy, oz] = part.offset;
        let [rx, ry, rz] = part.rotation;
        let pose = if [rx, ry, rz].iter().all(|value| value.abs() < 1e-8) {
            format!("PartPose.offset({}, {}, {})", java_float(ox)?, java_float(oy)?, java_float(oz)?)
        } else {
            format!(
                "PartPose.offsetAndRotation({}, {}, {}, {}, {}, {})",
                java_float(ox)?, java_float(oy)?, java_float(oz)?,
                java_float(rx)?, java_float(ry)?, java_float(rz)?
            )
        };
        lines.push(format!(
            "\t\tPartDefinition {} = {}.addOrReplaceChild({},\n\t\t\t\t{}, {});\n",
            identifiers[*index], parent_identifier, java_string(&part.name), builder, pose
        ));
    }

    lines.extend([
        format!("\t\treturn LayerDefinition.create(meshdefinition, {}, {});",
            model.texture_width, model.texture_height),
        "\t}".to_owned(),
        String::new(),
        "\t@Override".to_owned(),
        "\tpublic void setupAnim(T entity, float limbSwing, float limbSwingAmount, float ageInTicks, float netHeadYaw, float headPitch) {".to_owned(),
        "\t\tthis.bridgeAgeInTicks = ageInTicks;".to_owned(),
        "\t\t// AnimationDefinition clips are linked by the generated MCreator living-entity element.".to_owned(),
        "\t}".to_owned(),
        String::new(),
        "\t@Override".to_owned(),
        "\tpublic void renderToBuffer(PoseStack poseStack, VertexConsumer vertexConsumer, int packedLight, int packedOverlay,".to_owned(),
        "\t\t\tfloat red, float green, float blue, float alpha) {".to_owned(),
    ]);

    let roots: Vec<usize> = order.iter().copied().filter(|index| {
        model.parts[*index].parent.as_ref().and_then(|parent| by_name.get(parent)).is_none()
    }).collect();
    let mut handled = BTreeSet::<usize>::new();
    for runtime in &model.render_runtime_rotations {
        let Some(axis) = runtime.get("axis").and_then(Value::as_str) else { continue; };
        let enum_axis = match axis { "X" => "XP", "Y" => "YP", "Z" => "ZP", _ => continue };
        let speed = runtime.get("speed").and_then(Value::as_f64).unwrap_or(0.0);
        let degrees = runtime.get("degrees").and_then(Value::as_bool).unwrap_or(false);
        let speed = if degrees { speed } else { speed.to_degrees() };
        let angle = java_float(speed)?;
        let sources: BTreeSet<String> = runtime.get("parts").and_then(Value::as_array)
            .into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect();
        let group: Vec<usize> = roots.iter().copied().filter(|index| {
            let part = &model.parts[*index];
            let source = if part.source_name.is_empty() { &part.name } else { &part.source_name };
            sources.contains(source)
        }).collect();
        if group.is_empty() { continue; }
        lines.push("\t\tposeStack.pushPose();".to_owned());
        lines.push(format!("\t\tposeStack.mulPose(Axis.{enum_axis}.rotationDegrees(this.bridgeAgeInTicks * {angle}));"));
        for index in group {
            lines.push(format!(
                "\t\tthis.{}.render(poseStack, vertexConsumer, packedLight, packedOverlay, red, green, blue, alpha);",
                identifiers[index]
            ));
            handled.insert(index);
        }
        lines.push("\t\tposeStack.popPose();".to_owned());
    }
    for index in roots {
        if handled.contains(&index) { continue; }
        lines.push(format!(
            "\t\tthis.{}.render(poseStack, vertexConsumer, packedLight, packedOverlay, red, green, blue, alpha);",
            identifiers[index]
        ));
    }
    lines.extend(["\t}".to_owned(), "}".to_owned(), String::new()]);
    Ok(lines.join("\n"))
}

fn animation_field_name(class_name: &str, animation_name: &str, used: &mut HashSet<String>) -> String {
    let suffix = animation_name.rsplit('.').next().unwrap_or(animation_name);
    let base = java_identifier(&pascal_case(&format!("{class_name} {suffix}")), "ConvertedAnimation");
    let mut value = base.clone();
    let mut suffix_number = 2usize;
    while !used.insert(value.to_ascii_lowercase()) {
        value = format!("{base}{suffix_number}");
        suffix_number += 1;
    }
    value
}

fn number_value(value: Option<&Value>) -> Option<f64> {
    value.and_then(|value| value.as_f64().or_else(|| value.as_str()?.parse::<f64>().ok()))
}

fn animation_keyframes(animator: &Value, channel: &str) -> Vec<(f64, [f64; 3])> {
    let mut frames = Vec::new();
    let Some(keyframes) = animator.get("keyframes").and_then(Value::as_array) else { return frames; };
    for keyframe in keyframes {
        if keyframe.get("channel").and_then(Value::as_str) != Some(channel) { continue; }
        let Some(time) = number_value(keyframe.get("time")) else { continue; };
        let Some(point) = keyframe.get("data_points").and_then(Value::as_array).and_then(|points| points.first()) else { continue; };
        let Some(x) = number_value(point.get("x")) else { continue; };
        let Some(y) = number_value(point.get("y")) else { continue; };
        let Some(z) = number_value(point.get("z")) else { continue; };
        frames.push((time, [x, y, z]));
    }
    frames.sort_by(|left, right| left.0.total_cmp(&right.0));
    frames
}

#[derive(Debug, Clone)]
pub struct GeneratedAnimationJava {
    pub source: String,
    pub records: Vec<McreatorAnimationRecord>,
}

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

fn generate_animation_definition_java(model: &ParsedModel, class_name: &str) -> Result<Option<GeneratedAnimationJava>> {
    if model.blockbench_animations.is_empty() { return Ok(None); }
    let class_name = java_identifier(class_name, "ConvertedEntityModel");
    let animation_class = format!("{class_name}Animation");
    let mut used_fields = HashSet::<String>::new();
    let mut declarations = Vec::<String>::new();
    let mut methods = Vec::<String>::new();
    let mut records = Vec::<McreatorAnimationRecord>::new();
    let channel_limit = 6usize;

    for clip in &model.blockbench_animations {
        let Some(animation_name) = clip.get("name").and_then(Value::as_str) else { continue; };
        let mut additions = Vec::<String>::new();
        let mut max_time = number_value(clip.get("length")).unwrap_or(0.0);
        let animators = clip.get("animators").and_then(Value::as_object);
        let Some(animators) = animators else { continue; };

        for animator in animators.values() {
            let Some(bone_name) = animator.get("name").and_then(Value::as_str) else { continue; };
            let targets = model.parts.iter().filter(|part| {
                let source = if part.source_name.is_empty() { &part.name } else { &part.source_name };
                part.name == bone_name || source == bone_name
            }).map(|part| part.name.clone()).collect::<Vec<_>>();
            let target_bones = if targets.is_empty() { vec![bone_name.to_owned()] } else { targets };

            for (channel, target, vector_method) in [
                ("rotation", "ROTATION", "degreeVec"),
                ("position", "POSITION", "posVec"),
            ] {
                let frames = animation_keyframes(animator, channel);
                if frames.is_empty() { continue; }
                let mut frame_sources = Vec::new();
                for (time, vector) in &frames {
                    max_time = max_time.max(*time);
                    frame_sources.push(format!(
                        "new Keyframe({}, KeyframeAnimations.{}({}, {}, {}), AnimationChannel.Interpolations.LINEAR)",
                        java_float(*time)?, vector_method,
                        java_float(vector[0])?, java_float(vector[1])?, java_float(vector[2])?
                    ));
                }
                let frame_list = frame_sources.join(",\n\t\t\t\t\t\t\t");
                for target_bone in &target_bones {
                    additions.push(format!(
                        "\t\t\t.addAnimation({},\n\t\t\t\t\tnew AnimationChannel(AnimationChannel.Targets.{},\n\t\t\t\t\t\t\t{}))",
                        java_string(target_bone), target, frame_list
                    ));
                }
            }
        }

        if additions.is_empty() { continue; }
        let field_name = animation_field_name(&class_name, animation_name, &mut used_fields);
        let length = max_time.max(0.05);
        let looped = animation_should_loop(clip, animation_name);
        declarations.push(format!("\tpublic static final AnimationDefinition {field_name} = build{field_name}();"));
        let chunks: Vec<Vec<String>> = additions.chunks(channel_limit).map(|chunk| chunk.to_vec()).collect();
        let mut build = vec![
            format!("\tprivate static AnimationDefinition build{field_name}() {{"),
            format!("\t\tAnimationDefinition.Builder builder = AnimationDefinition.Builder.withLength({}){};",
                java_float(length)?, if looped { ".looping()" } else { "" }),
        ];
        for index in 0..chunks.len() {
            build.push(format!("\t\tbuilder = add{field_name}Part{}(builder);", index + 1));
        }
        build.extend(["\t\treturn builder.build();".to_owned(), "\t}".to_owned()]);
        methods.push(build.join("\n"));
        for (index, chunk) in chunks.iter().enumerate() {
            methods.push(format!(
                "\tprivate static AnimationDefinition.Builder add{field_name}Part{}(AnimationDefinition.Builder builder) {{\n\t\treturn builder\n{};\n\t}}",
                index + 1, chunk.join("\n")
            ));
        }
        records.push(McreatorAnimationRecord {
            field: field_name,
            source_name: animation_name.to_owned(),
            length,
            channel_count: additions.len(),
            helper_count: chunks.len(),
            walking: animation_is_walking(animation_name),
            looping: looped,
        });
    }

    if declarations.is_empty() { return Ok(None); }
    let source = [
        "// Generated by MojModelBridge native Rust from sampled animation keyframes",
        "// Large clips are split into helper methods to avoid the JVM method-size limit.",
        "",
    ].into_iter().map(str::to_owned).chain([
        format!("public class {animation_class} {{"),
        declarations.join("\n"),
        String::new(),
        methods.join("\n\n"),
        "}".to_owned(),
        String::new(),
    ]).collect::<Vec<_>>().join("\n");
    Ok(Some(GeneratedAnimationJava { source, records }))
}

/// Parse a Java or compiled class model, expand repeated render instances, and
/// write MCreator staging Java files under models/mojmap-1.21.x and models/animations.

#[derive(Debug, Clone)]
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
fn motion_tokens(name: &str) -> Vec<String> {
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
enum MotionRole { Head, Leg, Arm, Wing, Tail }

fn motion_role(tokens: &[String]) -> Option<MotionRole> {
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
fn motion_side(tokens: &[String]) -> i32 {
    if tokens.iter().any(|t| t == "right" || t == "r") { -1 }
    else if tokens.iter().any(|t| t == "left" || t == "l") { 1 }
    else { 0 }
}

/// Generic 1.7.10/1.12-style motion for models whose renderer formulas were not
/// recovered as clips: head look, alternating limb swing (ModelBiped/ModelQuadruped
/// cadence), wing flaps and tail sway. Only the outermost part of each role is
/// driven so nested segments are not rotated twice; tail segments chain a small
/// lagging sway. Applied on top of resetPose, so bind poses are preserved.
fn procedural_motion_java(model: &ParsedModel, walk: bool, idle: bool) -> String {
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

pub fn export_model_sources(
    source: &Path,
    output_root: &Path,
    modid: &str,
    requested_class_name: Option<&str>,
    target_generator: &str,
    overwrite: bool,
) -> Result<ModelSourceExport> {
    export_model_sources_with_args(source, output_root, modid, requested_class_name,
        target_generator, overwrite, &[])
}

/// Parse and expand model geometry without writing generated files. This is
/// the CPU-heavy portion and can safely run on independent model inputs in parallel.
pub fn parse_model_source_with_args(source: &Path, constructor_args: &[Value]) -> Result<ParsedModel> {
    if !source.is_file() {
        bail!("Model source does not exist or is not a file: {}", source.display());
    }
    let extension = source.extension().and_then(|value| value.to_str()).unwrap_or("").to_ascii_lowercase();
    let mut model = match extension.as_str() {
        "java" => {
            let text = fs::read_to_string(source).with_context(|| format!("Reading {}", source.display()))?;
            parse_java_model(&text, &source.to_string_lossy(), constructor_args)?
        }
        "class" => parse_any_model_class(source, constructor_args)?,
        _ => bail!("MCreator model export accepts .java or .class input."),
    };
    expand_render_instances(&mut model);
    if model.cube_count() == 0 {
        bail!("No model cubes were recovered from {}. {}", source.display(), model.warnings.join(" | "));
    }
    Ok(model)
}

/// Generate and write one already-parsed model. File writes remain sequential in
/// the workspace exporter; parallel callers should parallelize parsing first.
pub fn export_parsed_model_sources(
    model: &ParsedModel,
    source: &Path,
    output_root: &Path,
    modid: &str,
    requested_class_name: Option<&str>,
    target_generator: &str,
    overwrite: bool,
) -> Result<ModelSourceExport> {
    let class_name = java_identifier(
        requested_class_name.unwrap_or(&model.class_name),
        "ConvertedEntityModel",
    );
    let generator_folder = if target_generator == "neoforge-1.21.1" {
        "mojmap-1.21.x"
    } else if target_generator == "forge-1.20.1" {
        "mojmap-1.20.x"
    } else {
        bail!("Unsupported MCreator model target generator '{target_generator}'.");
    };
    let models_dir = output_root.join("models").join(generator_folder);
    let animations_dir = output_root.join("models").join("animations");
    let model_path = models_dir.join(format!("{class_name}.java"));
    let generated_animation = generate_animation_definition_java(model, &class_name)?;
    let animation_path = generated_animation.as_ref().map(|_| {
        animations_dir.join(format!("{class_name}Animation.java"))
    });
    if !overwrite {
        if model_path.exists() { bail!("Output already exists: {}", model_path.display()); }
        if let Some(path) = animation_path.as_ref().filter(|path| path.exists()) {
            bail!("Output already exists: {}", path.display());
        }
    }

    let model_java = generate_mojmap_model_java(model, &class_name, modid)?;
    fs::create_dir_all(&models_dir)?;
    fs::write(&model_path, format!("{model_java}\n"))
        .with_context(|| format!("Writing MCreator model {}", model_path.display()))?;
    let mut animation_records = Vec::new();
    if let (Some(path), Some(animation)) = (animation_path.as_ref(), generated_animation.as_ref()) {
        fs::create_dir_all(&animations_dir)?;
        fs::write(path, format!("{}\n", animation.source))
            .with_context(|| format!("Writing MCreator animation {}", path.display()))?;
        animation_records = animation.records.clone();
    }

    Ok(ModelSourceExport {
        source: source.to_path_buf(),
        model_path,
        animation_path,
        class_name,
        part_count: model.parts.len(),
        cube_count: model.cube_count(),
        animations: animation_records,
        warnings: model.warnings.clone(),
    })
}

pub fn export_model_sources_with_args(
    source: &Path,
    output_root: &Path,
    modid: &str,
    requested_class_name: Option<&str>,
    target_generator: &str,
    overwrite: bool,
    constructor_args: &[Value],
) -> Result<ModelSourceExport> {
    let model = parse_model_source_with_args(source, constructor_args)?;
    export_parsed_model_sources(
        &model, source, output_root, modid, requested_class_name,
        target_generator, overwrite,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Cube, Part};
    use serde_json::json;
    use tempfile::tempdir;

    fn model() -> ParsedModel {
        let mut model = ParsedModel::new("ModelWing".into(), 64, 64, vec![
            Part {
                name: "body".into(), variable: "body".into(), parent_variable: "root".into(),
                offset: [0.0, 0.0, 0.0], rotation: [0.0; 3],
                cubes: vec![Cube { x:-4.0,y:0.0,z:-2.0,dx:8.0,dy:12.0,dz:4.0,uv_x:0,uv_y:0,mirror:false,inflate:0.25,name:"body_cube".into() }],
                parent: None, children: vec!["wing".into()], source_index:0, source_name:"body".into(),
                render_instance_index:0,render_instance_spec:Value::Null,origin:[0.0,24.0,0.0],group_uuid:String::new()
            },
            Part {
                name: "wing".into(), variable: "wing".into(), parent_variable: "body".into(),
                offset: [0.0, -2.0, 0.0], rotation: [0.0, 0.0, 0.2],
                cubes: vec![Cube { x:-1.0,y:-1.0,z:-1.0,dx:2.0,dy:2.0,dz:2.0,uv_x:32,uv_y:0,mirror:true,inflate:0.0,name:"wing_cube".into() }],
                parent: Some("body".into()),children:Vec::new(),source_index:1,source_name:"wing".into(),
                render_instance_index:0,render_instance_spec:Value::Null,origin:[0.0,24.0,0.0],group_uuid:String::new()
            }
        ], Vec::new());
        model.render_runtime_rotations.push(json!({"axis":"Y","degrees":true,"speed":2.0,"parts":["body"]}));
        model.blockbench_animations = vec![json!({
            "name":"animation.model.walk","loop":"loop","length":1.0,
            "animators":{"bone1":{"name":"wing","type":"bone","keyframes":[
                {"channel":"rotation","time":0.0,"data_points":[{"x":0.0,"y":0.0,"z":0.0}]},
                {"channel":"rotation","time":1.0,"data_points":[{"x":1.0,"y":0.0,"z":0.0}]},
                {"channel":"position","time":0.0,"data_points":[{"x":0.0,"y":2.0,"z":0.0}]}
            ]}}
        })];
        model
    }

    #[test]
    fn armor_slot_inference_uses_name_tokens_instead_of_substrings() {
        let mut parsed = model();
        parsed.parts[0].name = "charm".into();
        parsed.parts[0].variable = "charm".into();
        parsed.parts[0].source_name = "charm".into();
        let by_name: HashMap<String, usize> = parsed.parts.iter().enumerate()
            .map(|(index, part)| (part.name.clone(), index)).collect();
        assert_eq!(
            inferred_armor_slot_for_part(&parsed, 0, &by_name, &mut BTreeSet::new()),
            None,
            "an unrelated name containing 'arm' must not become chest armor"
        );

        parsed.parts[0].name = "leftArm".into();
        parsed.parts[0].variable = "leftArm".into();
        parsed.parts[0].source_name = "leftArm".into();
        let by_name: HashMap<String, usize> = parsed.parts.iter().enumerate()
            .map(|(index, part)| (part.name.clone(), index)).collect();
        assert_eq!(
            inferred_armor_slot_for_part(&parsed, 0, &by_name, &mut BTreeSet::new()),
            Some("CHEST"),
            "camel-case limb names must still be recognized"
        );

        parsed.parts[0].name = "filtrationMask".into();
        parsed.parts[0].variable = "filtrationMask".into();
        parsed.parts[0].source_name = "filtrationMask".into();
        let by_name: HashMap<String, usize> = parsed.parts.iter().enumerate()
            .map(|(index, part)| (part.name.clone(), index)).collect();
        assert_eq!(
            inferred_armor_slot_for_part(&parsed, 0, &by_name, &mut BTreeSet::new()),
            Some("HEAD")
        );
    }

    #[test]
    fn emits_mojmap_geometry_hierarchy_and_render_runtime() {
        let source = generate_mojmap_model_java(&model(), "ModelWing", "demo_mod").unwrap();
        assert!(source.contains("extends EntityModel<T>"));
        assert!(source.contains("ResourceLocation.fromNamespaceAndPath(\"demo_mod\", \"model_wing\")"));
        assert!(source.contains("addOrReplaceChild(\"wing\""));
        assert!(source.contains("new CubeDeformation(0.25F)"));
        assert!(source.contains(".mirror()"));
        assert!(source.contains("PartPose.offsetAndRotation"));
        assert!(source.contains("Axis.YP.rotationDegrees(this.bridgeAgeInTicks * 2.0F)"));
        assert!(source.contains("this.body.render(poseStack"));
    }

    #[test]
    fn reconstructs_and_emits_the_real_lost_infinity_bionic_armor_model() {
        let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/lost-infinity-1.12.2");
        let model_path = fixture.join(
            "xol/lostinfinity/item/armor/model/ModelArmorBionicVeggitron.class"
        );
        let parsed = parse_model_source_with_args(&model_path, &[])
            .expect("the compiled Lost Infinity armor model should parse");
        assert!(!parsed.parts.is_empty(), "the compiled armor model should contain geometry");

        let generated = generate_neoforge_armor_model_sources(
            &parsed, "ConvertedModelArmorBionicVeggitron", "lostinfinity", "com.example.lostinfinity"
        ).expect("the compiled Lost Infinity armor model should generate NeoForge Java");
        assert!(generated.source.contains("public void setArmorSlot(EquipmentSlot equipmentSlot)"));
        assert!(generated.source.contains("addOrReplaceChild("));
    }

    #[test]
    fn emits_custom_armor_model_with_equipment_slot_visibility_hook() {
        let generated = generate_neoforge_armor_model_sources(
            &model(), "ConvertedModelArmorWing", "demo_mod", "demo.mod"
        ).unwrap();
        assert!(generated.source.contains("import net.minecraft.world.entity.EquipmentSlot;"));
        assert!(generated.source.contains("public void setArmorSlot(EquipmentSlot equipmentSlot)"));
        assert!(generated.source.contains("HumanoidArmorLayer controls visibility on the seven vanilla anchor parts."));
        assert!(generated.source.contains("Keep nested custom geometry visible; filtering it again here hides shared-set helmets."));
        assert!(generated.source.contains("bridgeHeadAnchor"));
        assert!(generated.source.contains("PartDefinition bridgeBodyAnchor"));
        assert!(!generated.source.contains("this.body.visible = equipmentSlot"));
        assert!(!generated.source.contains("this.body.skipDraw = equipmentSlot"));
    }

    #[test]
    fn normalizes_inherited_biped_arm_pivots_when_attaching_to_humanoid_anchors() {
        let mut parsed = model();
        let mut arm = parsed.parts[0].clone();
        arm.name = "right_arm".into();
        arm.variable = "rightArm".into();
        arm.parent_variable = "root".into();
        arm.parent = None;
        arm.children.clear();
        arm.offset = [-5.0, 3.0, 0.0];
        arm.source_name = "right_arm".into();
        arm.source_index = parsed.parts.len();
        parsed.parts.push(arm);

        let generated = generate_neoforge_armor_model_sources(
            &parsed, "ConvertedArmorWithInheritedArm", "demo_mod", "demo.mod"
        ).unwrap();
        assert!(generated.source.contains(
            "PartDefinition rightArm = bridgeRightArmAnchor.addOrReplaceChild(\"right_arm\""
        ));
        assert!(generated.source.contains(
            "PartPose.offset(0.0F, 1.0F, 0.0F)"
        ), "the custom +1 Y adjustment must remain after subtracting the vanilla arm pivot");
    }

    #[test]
    fn detaches_named_head_armor_parts_from_torso_parents_and_anchors_them_to_head() {
        let mut model = model();
        let mut mask = model.parts[1].clone();
        mask.name = "filtration_mask".into();
        mask.variable = "filtrationMask".into();
        mask.source_name = "filtration_mask".into();
        mask.parent = Some("body".into());
        mask.parent_variable = "body".into();
        model.parts[1] = mask;

        let generated = generate_neoforge_armor_model_sources_for_slot(
            &model,
            "ConvertedFiltrationMask",
            "demo_mod",
            "demo.mod",
            Some("helmet"),
        ).unwrap();

        assert!(generated.source.contains("PartDefinition filtrationMask = bridgeHeadAnchor.addOrReplaceChild"));
        assert!(generated.source.contains("this.filtrationMask = root.getChild(\"head\").getChild(\"filtration_mask\")"));
        assert!(generated.source.contains("HumanoidArmorLayer controls visibility on the seven vanilla anchor parts."));
        assert!(!generated.source.contains("this.body.visible = equipmentSlot"));
        assert!(!generated.source.contains("this.filtrationMask.visible = equipmentSlot"));
        assert!(generated.source.contains("this.filtrationMask.resetPose();"));
        assert!(generated.source.contains("this.body.resetPose();"));
        assert!(generated.source.contains("extends HierarchicalModel<T>"));
    }

    #[test]
    fn converts_blockbench_clips_to_split_animation_definitions_and_cloned_bones() {
        let mut model = model();
        let mut clone = model.parts[1].clone();
        clone.name = "wing_2".into();
        clone.variable = "wing_2".into();
        clone.render_instance_index = 1;
        model.parts.push(clone);

        let generated = generate_animation_definition_java(&model, "ModelWing").unwrap().unwrap();
        assert!(generated.source.contains("ModelWingWalk"));
        assert!(generated.source.contains("AnimationDefinition.Builder.withLength(1.0F).looping()"));
        assert!(generated.source.contains(".addAnimation(\"wing\""));
        assert!(generated.source.contains(".addAnimation(\"wing_2\""));
        assert!(generated.source.contains("KeyframeAnimations.degreeVec"));
        // The returned fluent Builder chain must be terminated before the
        // generated helper method closes; otherwise javac reports '; expected'.
        assert!(generated.source.contains("AnimationChannel.Interpolations.LINEAR)));\n\t}"));
        assert!(generated.source.contains("KeyframeAnimations.posVec"));
        assert_eq!(generated.records.len(), 1);
        assert_eq!(generated.records[0].channel_count, 4);
    }

    #[test]
    fn generates_native_hierarchical_entity_model_and_connects_animation_clips() {
        let generated = generate_neoforge_entity_model_sources(
            &model(),
            "ConvertedWingModel",
            "demo_mod",
            "demo",
        ).unwrap();
        assert!(generated.source.contains("package demo.client.model;"));
        assert!(generated.source.contains("extends HierarchicalModel<T>"));
        assert!(generated.source.contains("public ModelPart root()"));
        assert!(generated.source.contains("ModelPart::resetPose"));
        assert!(generated.source.contains("geom.PartPose"));
        assert!(generated.source.contains("int packedColor)"));
        assert!(generated.source.contains("this.body.render(poseStack, vertexConsumer, packedLight, packedOverlay, packedColor)"));
        assert!(!generated.source.contains("float red, float green, float blue, float alpha"));
        assert!(generated.source.contains("KeyframeAnimations.animate(this, ConvertedWingModelAnimation."));
        assert!(generated.source.contains("(long) (limbSwing * 50.0F)"));
        assert!(generated.source.contains("import demo.client.model.animation.*;"));
        let animation = generated.animation_source.expect("animation class should be generated");
        assert!(animation.contains("package demo.client.model.animation;"));
        assert!(animation.contains("public class ConvertedWingModelAnimation"));
        assert_eq!(generated.animation_records.len(), 1);
        assert_eq!(generated.part_count, 2);
        assert_eq!(generated.cube_count, 2);
    }

    #[test]
    fn explicit_once_setting_overrides_cycle_name_and_preserves_clip() {
        let mut model = model();
        model.blockbench_animations[0]["loop"] = serde_json::json!(false);
        let generated = generate_neoforge_entity_model_sources(
            &model, "ConvertedWingModel", "demo_mod", "demo"
        ).unwrap();

        assert!(!generated.animation_source.unwrap().contains(".looping()"));
        assert!(!generated.source.contains("KeyframeAnimations.animate(this, ConvertedWingModelAnimation.ConvertedWingModelWalk"));
        assert!(generated.animation_records[0].walking);
        assert!(!generated.animation_records[0].looping);
    }

    #[test]
    fn infers_looping_for_cycle_names_but_not_one_shot_or_substring_matches() {
        let mut model = model();
        model.blockbench_animations[0]["name"] = serde_json::json!("animation.model.runCycle");
        model.blockbench_animations[0].as_object_mut().unwrap().remove("loop");
        let looped = generate_animation_definition_java(&model, "ModelWing").unwrap().unwrap();
        assert!(looped.source.contains(".withLength(1.0F).looping()"));

        model.blockbench_animations[0]["name"] = serde_json::json!("animation.model.white");
        let not_guessed = generate_animation_definition_java(&model, "ModelWing").unwrap().unwrap();
        assert!(!not_guessed.source.contains(".looping()"));
    }

    #[test]
    fn generates_static_entity_model_without_any_animation_driver() {
        let mut parsed = model();
        parsed.render_runtime_rotations.push(serde_json::json!({
            "axis": "Y", "degrees": true, "speed": 90.0, "parts": ["body"]
        }));
        let generated = generate_neoforge_static_entity_model_sources(
            &parsed, "ConvertedPickupCube", "demo_mod", "demo"
        ).unwrap();

        assert!(generated.animation_source.is_none());
        assert!(generated.animation_records.is_empty());
        assert!(!generated.source.contains("KeyframeAnimations.animate"));
        assert!(!generated.source.contains("bridgeAgeInTicks *"));
        assert!(generated.source.contains("ModelPart::resetPose"));
    }

    #[test]
    fn emits_one_shot_animation_definitions_without_autoplaying_them() {
        let mut model = model();
        model.blockbench_animations.push(json!({
            "name":"animation.model.attack",
            "loop":false,
            "length":0.35,
            "animators":{"bone1":{"name":"wing","type":"bone","keyframes":[
                {"channel":"rotation","time":0.0,"data_points":[{"x":0.0,"y":0.0,"z":0.0}]},
                {"channel":"rotation","time":0.35,"data_points":[{"x":35.0,"y":0.0,"z":0.0}]}
            ]}}
        }));
        let generated = generate_neoforge_entity_model_sources(
            &model, "ConvertedWingModel", "demo_mod", "demo"
        ).unwrap();
        assert_eq!(generated.animation_records.len(), 2);
        assert!(generated.animation_source.unwrap().contains("ConvertedWingModelAttack"));
        assert!(!generated.source.contains("ConvertedWingModelAnimation.ConvertedWingModelAttack"));
        assert!(generated.source.contains("ConvertedWingModelAnimation.ConvertedWingModelWalk"));
    }

    #[test]
    fn exports_workspace_staging_paths_from_java_source() {
        let root = tempdir().unwrap();
        let source = root.path().join("ModelExport.java");
        fs::write(&source, r#"
            public class ModelExport {
                public static LayerDefinition createBodyLayer() {
                    MeshDefinition mesh = new MeshDefinition();
                    PartDefinition root = mesh.getRoot();
                    root.addOrReplaceChild("body",
                        CubeListBuilder.create().texOffs(0, 0).addBox(-1, -1, -1, 2, 2, 2),
                        PartPose.ZERO);
                    return LayerDefinition.create(mesh, 64, 64);
                }
            }
        "#).unwrap();
        let out = root.path().join("workspace");
        let result = export_model_sources(&source, &out, "demo", None, "neoforge-1.21.1", false).unwrap();
        assert!(result.model_path.ends_with("models/mojmap-1.21.x/ModelExport.java"));
        assert!(result.model_path.is_file());
        assert_eq!(result.part_count, 1);
        assert_eq!(result.cube_count, 1);
    }
}

#[cfg(test)]
mod procedural_motion_tests {
    use super::*;

    fn part(name: &str, parent: Option<&str>) -> Part {
        serde_json::from_value(serde_json::json!({
            "name": name, "variable": name, "parent_variable": "", "parent": parent,
        })).unwrap()
    }

    #[test]
    fn tokens_and_roles_follow_legacy_naming() {
        assert_eq!(motion_tokens("LLegFront2"), vec!["l", "leg", "front", "2"]);
        assert_eq!(motion_role(&motion_tokens("RightWing")), Some(MotionRole::Wing));
        assert_eq!(motion_role(&motion_tokens("armorPlate")), None);
        assert_eq!(motion_side(&motion_tokens("RLeg")), -1);
        assert_eq!(motion_role(&motion_tokens("Head2")), Some(MotionRole::Head));
        assert_eq!(motion_role(&motion_tokens("RightKnife")), Some(MotionRole::Arm));
    }

    #[test]
    fn role_detection_uses_variable_and_source_name_aliases() {
        let mut head = part("part_0", None);
        head.variable = "head".into();
        head.source_name = "head_1".into();
        let mut knife = part("part_1", Some("head"));
        knife.variable = "knifeHandLeft".into();
        knife.source_name = "leftKnife".into();
        let model: ParsedModel = serde_json::from_value(serde_json::json!({
            "class_name": "ModelTest", "texture_width": 64, "texture_height": 32,
            "parts": [head, knife],
        })).unwrap();
        let java = procedural_motion_java(&model, true, false);
        assert!(java.contains("\"part_0\"") && java.contains("netHeadYaw"), "{java}");
        assert!(java.contains("\"part_1\"") && java.contains("limbSwing"), "{java}");
    }

    #[test]
    fn bind_pose_models_get_generic_motion() {
        let parts = vec![part("Head", None), part("Jaw", Some("Head")), part("HeadTop", Some("Head")),
            part("LeftLeg", None), part("RightLeg", None), part("LeftLegLower", Some("LeftLeg")),
            part("Tail1", None), part("Tail2", Some("Tail1")), part("LeftWing", None)];
        let model: ParsedModel = serde_json::from_value(serde_json::json!({
            "class_name": "ModelTest", "texture_width": 64, "texture_height": 32, "parts": parts,
        })).unwrap();
        let java = procedural_motion_java(&model, true, true);
        assert_eq!(java.matches("netHeadYaw").count(), 1, "{java}");
        assert_eq!(java.matches("limbSwing * 0.6662F").count(), 3, "two legs + root tail: {java}");
        assert!(java.contains("\"LeftLeg\").ifPresent(part -> part.xRot += Mth.cos(limbSwing * 0.6662F + (float) Math.PI)"));
        assert!(!java.contains("LeftLegLower"));
        assert!(java.contains("\"Tail2\"") && java.contains("\"LeftWing\""));
        assert!(procedural_motion_java(&model, false, false).matches("ifPresent").count() == 1, "only head look when clips cover motion");
    }
}

/// Block-model workspace helpers retained under the MCreator target namespace.
pub use super::blocks::model_bridge as block_model_bridge;
