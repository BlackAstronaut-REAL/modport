use regex::Regex;
use std::collections::BTreeMap;
use crate::conversion::combat::plan::NativeEquipmentReductionPlan;
use crate::conversion::combat::plan::NativeHeldItemReductionInput;
use crate::conversion::combat::plan::NativeNullableProjectileReactionRule;

fn method_body(source: &str, method_name: &str) -> Option<String> {
    let pattern = crate::parsing::regex_cache::cached_regex(&format!(
        r"(?is)\b{}\s*\([^)]*\)\s*\{{",
        regex::escape(method_name)
    )).ok()?;
    let matched = pattern.find(source)?;
    let open = matched.end().checked_sub(1)?;
    crate::source::java::extract_balanced(source, open, '{', '}')
        .ok().map(|(body, _)| body)
}

/// Recovers the common IMaxNullable radial projectile callback without depending
/// on a mod identifier or item/projectile class name.
pub fn discover_nullable_projectile_reactions(
    items: &[NativeHeldItemReductionInput],
    entity_class_to_registry_name: &BTreeMap<String, String>,
) -> (Vec<NativeNullableProjectileReactionRule>, Vec<String>) {
    let implements_nullable =
        crate::parsing::regex_cache::cached_regex(r"(?is)\bimplements\b[^;{]*\bIMaxNullable\b").unwrap();
    let projectile_constructor =
        crate::parsing::regex_cache::cached_regex(r"(?is)\bnew\s+([A-Za-z_$][A-Za-z0-9_$.]*)\s*\(").unwrap();
    let radius_pattern =
        crate::parsing::regex_cache::cached_regex(r"(?is)\bradius\s*=\s*(?:\(\s*double\s*\)\s*)?([0-9]+(?:\.[0-9]+)?)").unwrap();
    let angle_step_pattern = crate::parsing::regex_cache::cached_regex(r"(?is)Math\.PI\s*/\s*([0-9]+(?:\.[0-9]+)?)").unwrap();
    let angle_max_pattern = crate::parsing::regex_cache::cached_regex(r"(?is)Math\.PI\s*\*\s*([0-9]+(?:\.[0-9]+)?)").unwrap();
    let velocity_pattern = crate::parsing::regex_cache::cached_regex(
        r"(?is)calculateVelocity\s*\(\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\*\s*(?:\(\s*double\s*\)\s*)?([0-9]+(?:\.[0-9]+)?)\s*[fFdD]?\s*,\s*(?:\(\s*double\s*\)\s*)?(-?(?:[0-9]+(?:\.[0-9]+)?|\.[0-9]+))\s*[fFdD]?\s*,\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\*\s*(?:\(\s*double\s*\)\s*)?([0-9]+(?:\.[0-9]+)?)"
    ).unwrap();
    let cooldown_pattern = crate::parsing::regex_cache::cached_regex(r"(?is)\breturn\s+([0-9]+)\s*;").unwrap();
    let timestamp_pattern = crate::parsing::regex_cache::cached_regex(
        r#"(?is)(?:putLong|func_74772_a)\s*\(\s*"([^"]+)"\s*,\s*System\.currentTimeMillis\s*\(\s*\)\s*\)"#
    ).unwrap();
    let height_pattern = crate::parsing::regex_cache::cached_regex(
        r"(?is)\by0\s*=\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\+\s*(?:\(\s*double\s*\)\s*)?([0-9]+(?:\.[0-9]+)?)"
    ).unwrap();

    let mut rules = Vec::new();
    let mut warnings = Vec::new();

    for item in items {
        let filtered = crate::conversion::items::lore::filter_legacy_registry_variant(
            &item.source_text, &item.registry_name
        ).unwrap_or_else(|| item.source_text.clone());
        let source = crate::source::java::strip_java_comments(&filtered);
        if source.trim().is_empty() || !implements_nullable.is_match(&source) {
            continue;
        }

        let Some(body) = method_body(&source, "nullableReaction") else {
            warnings.push(format!(
                "{} implements IMaxNullable but nullableReaction could not be located.",
                item.class_name
            ));
            continue;
        };
        if !body.contains("Math.cos")
            || !body.contains("Math.sin")
            || !body.contains("calculateVelocity")
            || !crate::parsing::regex_cache::cached_regex(r"(?is)\breturn\s+0\.0F?\s*;").unwrap().is_match(&body)
        {
            continue;
        }

        let Some(projectile_class) = projectile_constructor.captures(&body)
            .and_then(|capture| capture.get(1))
            .map(|value| value.as_str().rsplit('.').next().unwrap_or(value.as_str()).to_owned())
        else {
            continue;
        };
        let Some(projectile_registry_name) =
            entity_class_to_registry_name.get(&projectile_class).cloned()
        else {
            warnings.push(format!(
                "{} nullable projectile callback creates {}, which has no matching registered entity.",
                item.class_name, projectile_class
            ));
            continue;
        };

        let Some(radius) = radius_pattern.captures(&body)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<f32>().ok())
            .filter(|value| value.is_finite() && *value > 0.0 && *value <= 128.0)
        else {
            warnings.push(format!("{} nullable projectile radius could not be recovered.", item.class_name));
            continue;
        };
        let Some(angle_step_divisor) = angle_step_pattern.captures(&body)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<f32>().ok())
            .filter(|value| value.is_finite() && *value > 0.0 && *value <= 360.0)
        else {
            warnings.push(format!("{} nullable projectile angular step could not be recovered.", item.class_name));
            continue;
        };
        let Some(maximum_angle_multiplier) = angle_max_pattern.captures(&body)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<f32>().ok())
            .filter(|value| value.is_finite() && *value > 0.0 && *value <= 16.0)
        else {
            warnings.push(format!("{} nullable projectile angular sweep could not be recovered.", item.class_name));
            continue;
        };
        let angle_step = std::f32::consts::PI / angle_step_divisor;
        let maximum_angle = std::f32::consts::PI * maximum_angle_multiplier;
        let Some(velocity) = velocity_pattern.captures(&body) else {
            warnings.push(format!("{} nullable projectile velocity could not be recovered.", item.class_name));
            continue;
        };
        let velocity_x = velocity.get(1).and_then(|value| value.as_str().parse::<f32>().ok()).unwrap_or(0.0);
        let vertical_velocity = velocity.get(2).and_then(|value| value.as_str().parse::<f32>().ok()).unwrap_or(0.0);
        let velocity_z = velocity.get(3).and_then(|value| value.as_str().parse::<f32>().ok()).unwrap_or(0.0);
        if !velocity_x.is_finite()
            || !velocity_z.is_finite()
            || (velocity_x - velocity_z).abs() > 0.0001
            || !vertical_velocity.is_finite()
            || velocity_x <= 0.0
            || velocity_x > 4.0
        {
            warnings.push(format!("{} nullable projectile velocity is asymmetric or outside the supported range.", item.class_name));
            continue;
        }

        let cooldown_body = method_body(&source, "getCooldown").unwrap_or_default();
        let Some(cooldown_millis) = cooldown_pattern.captures(&cooldown_body)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<u64>().ok())
            .filter(|value| *value > 0 && *value <= 86_400_000)
        else {
            warnings.push(format!("{} nullable projectile cooldown could not be recovered.", item.class_name));
            continue;
        };
        let Some(cooldown_tag) = timestamp_pattern.captures(&body)
            .and_then(|capture| capture.get(1))
            .map(|value| value.as_str().to_owned())
        else {
            warnings.push(format!("{} nullable projectile callback has no timestamp tag.", item.class_name));
            continue;
        };
        let spawn_y_offset = height_pattern.captures(&body)
            .and_then(|capture| capture.get(1))
            .and_then(|value| value.as_str().parse::<f32>().ok())
            .filter(|value| value.is_finite() && *value >= 0.0 && *value <= 16.0)
            .unwrap_or(1.0);

        rules.push(NativeNullableProjectileReactionRule {
            registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name)
                .trim().to_ascii_lowercase(),
            projectile_registry_name,
            radius,
            velocity_scale: velocity_x,
            vertical_velocity,
            angle_step,
            maximum_angle,
            spawn_y_offset,
            cooldown_tag,
            cooldown_millis,
        });
    }

    rules.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    rules.dedup_by(|left, right| left.registry_name == right.registry_name);
    warnings.sort();
    warnings.dedup();
    (rules, warnings)
}

pub fn merge_nullable_projectile_reactions(
    plan: Option<NativeEquipmentReductionPlan>,
    mut rules: Vec<NativeNullableProjectileReactionRule>,
) -> Option<NativeEquipmentReductionPlan> {
    if rules.is_empty() {
        return plan;
    }
    let mut plan = plan.unwrap_or_default();
    plan.nullable_projectile_reactions.append(&mut rules);
    plan.nullable_projectile_reactions.sort_by(|left, right| {
        left.registry_name.cmp(&right.registry_name)
    });
    plan.nullable_projectile_reactions.dedup_by(|left, right| {
        left.registry_name == right.registry_name
    });
    Some(plan)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::conversion::combat::plan::NativeHeldItemReductionInput;

    #[test]
    fn recovers_arc_style_nullable_radial_projectile_and_cooldown() {
        let item = NativeHeldItemReductionInput {
            registry_name: "arc_of_the_forbidden".into(),
            class_name: "ItemArcOfTheForbidden".into(),
            source_text: r#"
                class ItemArcOfTheForbidden implements IMaxNullable {
                    protected int getCooldown() { return 2000; }
                    public float nullableReaction(Player player, boolean main, float original,
                        float adjusted, ItemStack stack) {
                        if (this.showDurabilityBar(stack)) return adjusted;
                        double y0 = player.y + (double)1.0F;
                        double radius = (double)5.0F;
                        for (float angle = 0.0F; (double)angle <= (Math.PI * 2D);
                            angle = (float)((double)angle + (Math.PI / 8D))) {
                            EntityArcBlast shot = new EntityArcBlast(world, player);
                            double velocity_x = radius * Math.cos((double)angle);
                            double velocity_z = radius * Math.sin((double)angle);
                            shot.calculateVelocity(velocity_x * (double)0.25F, (double)0.1F,
                                velocity_z * (double)0.25F);
                        }
                        stack.getTagCompound().putLong("lastUse", System.currentTimeMillis());
                        return 0.0F;
                    }
                }
            "#.into(),
        };
        let entities = BTreeMap::from([("EntityArcBlast".into(), "arc_blast".into())]);
        let (rules, warnings) = discover_nullable_projectile_reactions(&[item], &entities);
        assert!(warnings.is_empty(), "{warnings:?}");
        assert_eq!(rules.len(), 1);
        let rule = &rules[0];
        assert_eq!(rule.registry_name, "arc_of_the_forbidden");
        assert_eq!(rule.projectile_registry_name, "arc_blast");
        assert_eq!(rule.cooldown_millis, 2_000);
        assert_eq!(rule.cooldown_tag, "lastUse");
        assert!((rule.angle_step - std::f32::consts::PI / 8.0).abs() < 0.00001);
        assert!((rule.maximum_angle - std::f32::consts::PI * 2.0).abs() < 0.00001);
        assert_eq!(rule.radius, 5.0);
        assert_eq!(rule.velocity_scale, 0.25);
        assert_eq!(rule.vertical_velocity, 0.1);
        assert_eq!(rule.spawn_y_offset, 1.0);
    }
}
