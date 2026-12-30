//! Lost Infinity armor-set runtime: the shared "Armored" bonus (step height, flight, hunger,
//! debuff cleanse) and each set's bonus that is not a recovered max-health aura.

use std::fs;
use std::path::Path;

use crate::conversion::combat::plan::NativeLegacyPotionEffect;

/// Registry entries required by the shared Lost Infinity armor runtime. These
/// are supplied as fallbacks only when source discovery did not recover them.
pub fn with_required_runtime_effects(
    effects: &[NativeLegacyPotionEffect],
) -> Vec<NativeLegacyPotionEffect> {
    let mut result = effects.to_vec();
    let mut constants = result.iter()
        .map(|effect| crate::targets::neoforge::v1_21_1::runtime::potion_effects::legacy_effect_java_field_name(
            &effect.field_name, &effect.registry_name
        ))
        .collect::<std::collections::BTreeSet<_>>();

    let required = [
        ("NULLIFIED", "nullified", true, 0x76528a),
        ("ARMORED", "armored", false, 0x79a9a0),
        ("SHATTERED", "shattered", true, 0x9a5961),
        ("BLIGHTED", "blighted", true, 0x6f5c88),
        ("VULNERABILITY", "vulnerability", true, 0xb87955),
    ];
    for (field_name, registry_name, negative_lost_effect, liquid_color) in required {
        let constant = format!("EFFECT_{field_name}");
        if constants.insert(constant) {
            result.push(NativeLegacyPotionEffect {
                field_name: field_name.to_owned(),
                registry_name: registry_name.to_owned(),
                negative_lost_effect,
                liquid_color,
                icon_x: 0,
                // Force the atlas lookup out of range so the effect gets a distinct generated fallback icon.
                icon_y: 1_000,
            });
        }
    }
    result
}

const SETS: &[&str] = &[
    "vampyreon", "vampyreon_prime", "graviterium", "plasmythic", "spectros", "spectros_prime",
    "vitraliton", "vitraliton_prime", "blightcyst", "blightcyst_prime", "bionic_veggitron",
];

fn sets_expression() -> String {
    SETS.iter().map(|name| format!("        new SetDef(\"{name}\", {})", name.ends_with("_prime")))
        .collect::<Vec<_>>().join(",\n")
}

pub fn generate_legacy_armor_sets_java(package: &str, mod_id: &str) -> String {
    TEMPLATE.replace("@@PACKAGE@@", package).replace("@@MODID@@", mod_id)
        .replace("@@SETS@@", &sets_expression())
}

pub fn write_legacy_armor_sets_java(
    output_root: &Path, package: &str, mod_id: &str
) -> anyhow::Result<Vec<String>> {
    let path = package.replace('.', "/");
    let root = output_root.join("src/main/java").join(&path).join("combat");
    fs::create_dir_all(&root)?;
    fs::write(root.join("LegacyArmorSets.java"), generate_legacy_armor_sets_java(package, mod_id))?;
    Ok(vec![format!("src/main/java/{path}/combat/LegacyArmorSets.java")])
}

const TEMPLATE: &str = include_str!("legacy_armor_sets.java.tmpl");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supplies_all_effect_registry_dependencies_when_legacy_effect_discovery_is_empty() {
        let effects = with_required_runtime_effects(&[]);
        let fields = effects.iter()
            .map(|effect| crate::targets::neoforge::v1_21_1::runtime::potion_effects::legacy_effect_java_field_name(
                &effect.field_name, &effect.registry_name
            ))
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(effects.len(), 5);
        assert!(effects.iter().all(|effect| effect.icon_y == 1_000));
        for field in [
            "EFFECT_NULLIFIED", "EFFECT_ARMORED", "EFFECT_SHATTERED",
            "EFFECT_BLIGHTED", "EFFECT_VULNERABILITY",
        ] {
            assert!(fields.contains(field), "missing {field}");
        }
        let supplied = vec![NativeLegacyPotionEffect {
            field_name: "NULLIFIED".to_owned(),
            registry_name: "nullified".to_owned(),
            negative_lost_effect: true,
            liquid_color: 0x76528a,
            icon_x: 0,
            icon_y: 0,
        }];
        assert_eq!(with_required_runtime_effects(&supplied).len(), 5);
    }

    #[test]
    fn template_is_fully_substituted() {
        let java = generate_legacy_armor_sets_java("com.example", "example");
        assert!(!java.contains("@@"));
        assert!(java.contains("new SetDef(\"vampyreon_prime\", true)"));
        assert!(java.contains("package com.example.combat;"));
    }
}
