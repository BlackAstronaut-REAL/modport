//! MCreator model and animation export. Source model parsing remains shared through the common model and Java parsing modules.

use anyhow::{bail, Context, Result};
use serde::Serialize;
use serde_json::Value;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
pub use crate::targets::neoforge::v1_21_1::models::{
    generate_neoforge_armor_model_sources, generate_neoforge_armor_model_sources_for_slot,
    generate_neoforge_entity_model_sources, generate_neoforge_entity_model_sources_with_motion,
    generate_neoforge_static_entity_model_sources, generate_mojmap_model_java,
    inferred_armor_slot_for_part, NeoForgeEntityModelExport, GeneratedAnimationJava,
};
pub(crate) use crate::targets::neoforge::v1_21_1::models::{
    motion_role, motion_side, motion_tokens, procedural_motion_java, MotionRole,
};
pub(crate) use crate::targets::neoforge::v1_21_1::models::{
    animation_is_idle, animation_is_walking, generate_animation_definition_java,
};


use crate::bytecode::parse_any_model_class;
use crate::model::{expand_render_instances, ParsedModel, Part};
use crate::models::java::{java_float, java_identifier, java_string, part_identifiers};
use crate::targets::neoforge::v1_21_1::models::generate_animation_definition_java;
use crate::source::parse_java_model;

pub use crate::models::java::McreatorAnimationRecord;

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
