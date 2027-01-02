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

    #[test]
    fn creative_charge_is_unlimited_per_stack_and_restores_its_previous_value() {
        let java = generate_lost_infinity_player_events_java("com.example", "example");

        assert!(java.contains(
            "\"sword_of_reverberance\", new Object[] {\"sword_charge\", 0, 250}"
        ), "Sword of Reverberance must use its source-defined 250-charge maximum");
        assert!(java.contains("CREATIVE_CHARGE_BACKUP_PREFIX + key"));
        assert!(java.contains("tag.putBoolean(presentKey, tag.contains(key))"));
        assert!(java.contains("tag.putFloat(backupKey, tag.getFloat(key))"));
        assert!(java.contains("tag.putInt(backupKey, tag.getInt(key))"));
        assert!(java.contains("tag.remove(key)"),
            "charge keys that were originally absent must be removed again on mode exit");
        assert!(java.contains("tag.remove(backupKey)"));
        assert!(java.contains("tag.remove(presentKey)"));
        assert!(java.contains("onCreativeChargeUse(PlayerInteractEvent.RightClickItem event)"));
        assert!(java.contains("onCreativeChargeAttack(AttackEntityEvent event)"));
        assert!(java.contains("syncCreativeChargeInventory(player)"));
        assert!(!java.contains("tickCount % 2 == 0"),
            "charge should be restored/refilled on every server player tick");
    }
}
