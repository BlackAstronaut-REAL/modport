//! Lost Infinity status-effect behaviours (blood toxin, planesplit, nitrous, plague, ...).

use std::fs;
use std::path::Path;

const TEMPLATE: &str = include_str!("lost_infinity_effects.java.tmpl");

pub fn generate_lost_infinity_effects_java(package: &str, mod_id: &str) -> String {
    TEMPLATE.replace("@@PACKAGE@@", package).replace("@@MODID@@", mod_id)
}

pub fn write_lost_infinity_effects_java(
    output_root: &Path, package: &str, mod_id: &str,
) -> anyhow::Result<Vec<String>> {
    let path = package.replace('.', "/");
    let root = output_root.join("src/main/java").join(&path).join("combat");
    fs::create_dir_all(&root)?;
    fs::write(root.join("LegacyStatusEffects.java"), generate_lost_infinity_effects_java(package, mod_id))?;
    Ok(vec![format!("src/main/java/{path}/combat/LegacyStatusEffects.java")])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn template_substitutes_all_placeholders() {
        let java = generate_lost_infinity_effects_java("com.example", "example");
        assert!(!java.contains("@@"));
        assert!(java.contains("package com.example.combat;"));
        assert!(java.contains("effectInstance(entity, \"blood_toxin\")"));
        assert!(java.contains("effectInstance(entity, \"planesplit\")"));
        assert!(java.contains("getHolder(ResourceKey.create("));
        assert!(java.contains("private static void addEffect(LivingEntity entity, String path, int duration, int amplifier)"));
        assert!(java.contains("public static void applyTethered(LivingEntity entity, int duration)"));
        assert!(java.contains("addEffect(entity, \"tethered\", duration, 0);"));
        assert!(!java.contains("ModEffects.EFFECT_"));
        assert!(java.contains("shouldBlockInteraction(Player player, ItemStack heldStack)"));
        assert!(java.contains("event.setCancellationResult(InteractionResult.FAIL);"));
        assert!(java.contains("event.setCanceled(true);"));
        assert!(!java.contains("event.isCancelable()"));
        let miasma_start = java.find("private static void miasma").unwrap();
        let miasma_end = java[miasma_start..].find("\n    }").unwrap() + miasma_start;
        let miasma = &java[miasma_start..miasma_end];
        assert!(miasma.contains("mob.setTarget(nearest)"));
        assert!(miasma.contains("LegacyParticleRegistry.MIASMA.get()"));
        assert!(miasma.contains("5, 4.0D, 1.0D, 4.0D, 0.0D"));
        assert!(miasma.contains("mind_control_potion"));
        assert!(miasma.contains("SoundSource.PLAYERS, 1.5F"));
        assert!(miasma.contains("0.7F + entity.getRandom().nextFloat() * 0.6F"));
        assert!(miasma.contains("mob.getBoundingBox().inflate(radius)"));
        // Unleashing is emitted by the shared projectile/item pipeline, not
        // this status-effect event adapter. Keep this generator's responsibility
        // focused on Miasma rather than asserting unrelated projectile code here.
        assert!(!java.contains("private static void unleashing"));
    }
}
