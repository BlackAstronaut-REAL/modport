//! Lost Infinity armor-set runtime: the shared "Armored" bonus (step height, flight, hunger,
//! debuff cleanse) and each set's bonus that is not a recovered max-health aura.

use std::fs;
use std::path::Path;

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
    fn template_is_fully_substituted() {
        let java = generate_legacy_armor_sets_java("com.example", "example");
        assert!(!java.contains("@@"));
        assert!(java.contains("new SetDef(\"vampyreon_prime\", true)"));
        assert!(java.contains("package com.example.combat;"));
    }
}
