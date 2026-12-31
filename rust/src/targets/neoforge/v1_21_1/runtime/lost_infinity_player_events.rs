//! Lost Infinity player events (miraged items, void rescue, Power Puncher dash).

use std::fs;
use std::path::Path;

const TEMPLATE: &str = include_str!("lost_infinity_player_events.java.tmpl");

pub fn generate_lost_infinity_player_events_java(package: &str, mod_id: &str) -> String {
    TEMPLATE.replace("@@PACKAGE@@", package).replace("@@MODID@@", mod_id)
}

pub fn write_lost_infinity_player_events_java(
    output_root: &Path, package: &str, mod_id: &str,
) -> anyhow::Result<Vec<String>> {
    let path = package.replace('.', "/");
    let root = output_root.join("src/main/java").join(&path).join("combat");
    fs::create_dir_all(&root)?;
    fs::write(root.join("LegacyPlayerEvents.java"), generate_lost_infinity_player_events_java(package, mod_id))?;
    Ok(vec![format!("src/main/java/{path}/combat/LegacyPlayerEvents.java")])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn template_substitutes_all_placeholders() {
        let java = generate_lost_infinity_player_events_java("com.example", "example");
        assert!(!java.contains("@@"));
        assert!(java.contains("package com.example.combat;"));
        assert!(java.contains("InfinityMiraged"));
    }
}
