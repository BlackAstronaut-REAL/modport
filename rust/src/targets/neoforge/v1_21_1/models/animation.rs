//! Mojmap model and animation Java generation.

use anyhow::{bail, Result};
use serde_json::Value;
use std::collections::{BTreeSet, HashMap, HashSet};
use crate::model::{ParsedModel, Part};
use crate::models::java::{java_float, java_identifier, java_string, part_identifiers, McreatorAnimationRecord};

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

pub(crate) fn animation_is_walking(name: &str) -> bool {
    animation_name_has_any_token(name, &["walk", "run"])
}

pub(crate) fn animation_is_idle(name: &str) -> bool {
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

// NeoForge 1.21.1 model emission lives in the target layer; re-export the historical API.
pub(crate) fn generate_animation_definition_java(model: &ParsedModel, class_name: &str) -> Result<Option<GeneratedAnimationJava>> {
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
// NeoForge armor/entity hierarchy and procedural-motion generators live in the target layer.

