//! NeoForge humanoid armor model generation and anchor alignment.

use anyhow::{bail, Context, Result};
use serde_json::Value;
use std::collections::{BTreeSet, HashMap};
use crate::model::{ParsedModel, Part};
use crate::models::java::{java_float, java_string, part_identifiers};
use super::entity::{generate_neoforge_entity_model_sources, NeoForgeEntityModelExport};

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

/// Resolve legacy ModelBiped limb fields even when the class file uses SRG
/// names rather than readable MCP names. These aliases are especially
/// important for armor: an unrecognized leg falls back to the body anchor,
/// visually collapsing both legs into the center of the model.
fn humanoid_limb_anchor(slot: &str, variable: &str, part_name: &str, source_name: &str) -> Option<&'static str> {
    let names = [variable, part_name, source_name].join(" ").to_ascii_lowercase();
    let left = names.contains("left") || names.contains("lef")
        || names.contains("field_178724_i") || names.contains("field_78113_g")
        || names.contains("field_178722_k") || names.contains("field_78124_i");
    let right = names.contains("right") || names.contains("rig")
        || names.contains("field_178723_h") || names.contains("field_78112_f")
        || names.contains("field_178721_j") || names.contains("field_78123_h");
    let arm = names.contains("arm") || names.contains("shoulder")
        || names.contains("field_178723_h") || names.contains("field_78112_f")
        || names.contains("field_178724_i") || names.contains("field_78113_g");
    let leg = names.contains("leg") || names.contains("foot") || names.contains("boot")
        || names.contains("field_178721_j") || names.contains("field_78123_h")
        || names.contains("field_178722_k") || names.contains("field_78124_i");
    match slot {
        "CHEST" if arm && left => Some("left_arm"),
        "CHEST" if arm && right => Some("right_arm"),
        "LEGS" if leg && left => Some("left_leg"),
        "LEGS" if leg && right => Some("right_leg"),
        "FEET" if left => Some("left_leg"),
        "FEET" if right => Some("right_leg"),
        _ => None,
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
        if slot == "HEAD" { return Some("head"); }
        humanoid_limb_anchor(slot, &part.variable, &part.name, &part.source_name)
            .or_else(|| match slot {
                "CHEST" | "LEGS" | "FEET" => Some("body"),
                _ => None,
            })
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




#[cfg(test)]
mod tests {
    use super::humanoid_limb_anchor;

    #[test]
    fn legacy_srg_leg_fields_keep_left_and_right_armor_geometry_separate() {
        assert_eq!(humanoid_limb_anchor("LEGS", "field_178721_j", "field_178721_j", ""), Some("right_leg"));
        assert_eq!(humanoid_limb_anchor("LEGS", "field_178722_k", "field_178722_k", ""), Some("left_leg"));
        assert_eq!(humanoid_limb_anchor("LEGS", "field_78123_h", "field_78123_h", ""), Some("right_leg"));
        assert_eq!(humanoid_limb_anchor("LEGS", "field_78124_i", "field_78124_i", ""), Some("left_leg"));
    }

    #[test]
    fn readable_and_inherited_limb_names_keep_their_humanoid_anchors() {
        assert_eq!(humanoid_limb_anchor("LEGS", "bipedRightLeg", "right_leg", ""), Some("right_leg"));
        assert_eq!(humanoid_limb_anchor("LEGS", "bipedLeftLeg", "left_leg", ""), Some("left_leg"));
        assert_eq!(humanoid_limb_anchor("CHEST", "field_178723_h", "", ""), Some("right_arm"));
        assert_eq!(humanoid_limb_anchor("CHEST", "field_178724_i", "", ""), Some("left_arm"));
    }
}
