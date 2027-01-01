//! Thrown-projectile behaviour from decompiled 1.7.10 `onImpact` (`func_70184_a`) bodies.
//!
//! The generic port makes projectiles that look like ender pearls and do nothing on impact. This pass gives each
//! launcher's projectile its own item (so it renders as itself), reads the rock type per rock item, and injects
//! `onHitEntity` damage, burning, potion effects, knockback and explosions read from the original hit code.
//! Bodies with no recoverable damage value are left alone rather than guessed.

use std::{collections::BTreeMap, fs, path::{Path, PathBuf}};

use anyhow::Result;
use regex::Regex;

const POTIONS: &[(&str, &str)] = &[
    ("field_76421_d", "slowness"), ("field_76436_u", "poison"), ("field_76437_t", "weakness"), ("field_76440_q", "blindness"),
];

fn matching_close(text: &str, open: usize) -> Option<usize> {
    let mut depth = 0i32;
    for (i, c) in text[open..].char_indices() {
        match c { '{' => depth += 1, '}' => { depth -= 1; if depth == 0 { return Some(open + i); } } _ => {} }
    }
    None
}

fn body_of(text: &str, sig: &Regex) -> Option<String> {
    let m = sig.find(text)?;
    let open = m.end() - 1;
    Some(text[open + 1..matching_close(text, open)?].to_owned())
}

/// Java statements applying one hit's effects to `target`; `None` when no damage value was recovered.
fn effects(block: &str, stats: &BTreeMap<String, String>, base: Option<f32>) -> Option<String> {
    let dmg_re = crate::parsing::regex_cache::cached_regex(r"func_70097_a\([^;]*?,\s*(?:\(float\))?\s*([\d.]+)F?\)").ok()?;
    let stat_re = crate::parsing::regex_cache::cached_regex(r"func_70097_a\([^;]*?,\s*\(float\)OreSpawnMain\.(\w+)\.damage\)").ok()?;
    let damage = if let Some(c) = dmg_re.captures(block) { c[1].parse::<f32>().ok() }
        else if let Some(c) = stat_re.captures(block) { stats.get(&c[1]).and_then(|v| v.parse::<f32>().ok()) }
        else { None }.or(base)?;
    let mut code = format!("        target.hurt(this.damageSources().thrown(this, owner), {damage:?}F);\n");
    if let Some(c) = crate::parsing::regex_cache::cached_regex(r"func_70015_d\((\d+)\)").ok()?.captures(block) {
        code.push_str(&format!("        target.igniteForSeconds({}F);\n", &c[1]));
    }
    let ks = crate::parsing::regex_cache::cached_regex(r"double ks = (?:\(double\))?([\d.]+)F?;").ok()?.captures(block).and_then(|c| c[1].parse::<f64>().ok());
    let inair = crate::parsing::regex_cache::cached_regex(r"double inair = (?:\(double\))?([\d.]+)F?;").ok()?.captures(block).and_then(|c| c[1].parse::<f64>().ok());
    if let (Some(ks), Some(inair)) = (ks, inair) {
        code.push_str(&format!(
            "        if (owner != null) {{\n            double angle = Math.atan2(target.getZ() - owner.getZ(), target.getX() - owner.getX());\n            target.push(Math.cos(angle) * {ks:?}D, {inair:?}D, Math.sin(angle) * {ks:?}D);\n        }}\n"
        ));
    }
    let potion = crate::parsing::regex_cache::cached_regex(r"Potion\.(field_\w+)\.field_76415_H,\s*(\d+)(?:\s*\+\s*\d+\s*\*\s*[^,]+)?,\s*(\d+)").ok()?;
    for c in potion.captures_iter(block) {
        if let Some((_, name)) = POTIONS.iter().find(|(srg, _)| *srg == &c[1]) {
            code.push_str(&format!(
                "        if (target instanceof net.minecraft.world.entity.LivingEntity living) living.addEffect(new net.minecraft.world.effect.MobEffectInstance(net.minecraft.world.effect.MobEffects.{}, {}, {}));\n",
                match *name { "slowness" => "MOVEMENT_SLOWDOWN", "poison" => "POISON", "weakness" => "WEAKNESS", _ => "BLINDNESS" }, &c[2], &c[3]
            ));
        }
    }
    if let Some(c) = crate::parsing::regex_cache::cached_regex(r"func_72885_a\([^;]*?,\s*([\d.]+)F,").ok()?.captures(block) {
        code.push_str(&format!(
            "        this.level().explode(null, target.getX(), target.getY() + 0.25D, target.getZ(), {}F, net.minecraft.world.level.Level.ExplosionInteraction.MOB);\n", &c[1]
        ));
    }
    Some(code)
}

/// Whole-impact side effects (explosion, lightning) recovered from `onImpact`, run for entity and block hits alike.
fn impact_extras(body: &str) -> String {
    let mut code = String::new();
    let explode = crate::parsing::regex_cache::cached_regex(r"func_72876_a\([^;]*?,\s*([\d.]+)F,[^;]*;").ok();
    if let Some(c) = explode.as_ref().and_then(|re| re.captures(body)) {
        let at = c.get(0).unwrap().start();
        // The statement guarding the call: gate on the upgraded flag when it keys off `is_special`.
        let guard = body[..at].rsplit('\n').nth(1).unwrap_or("");
        let upgraded_only = guard.contains("is_special") && !guard.contains("is_acid");
        let cond = if upgraded_only { "this.getUpgraded()" } else { "true" };
        code.push_str(&format!(
            "        if ({cond}) {{\n            boolean grief = this.level().getGameRules().getBoolean(net.minecraft.world.level.GameRules.RULE_MOBGRIEFING);\n            this.level().explode(this, this.getX(), this.getY(), this.getZ(), {}F, grief ? net.minecraft.world.level.Level.ExplosionInteraction.MOB : net.minecraft.world.level.Level.ExplosionInteraction.NONE);\n        }}\n", &c[1]
        ));
    }
    if body.contains("new EntityLightningBolt") {
        code.push_str("        net.minecraft.world.entity.LightningBolt bolt = net.minecraft.world.entity.EntityType.LIGHTNING_BOLT.create(this.level());\n        if (bolt != null) {\n            bolt.moveTo(this.getX(), this.getY() + 1.0D, this.getZ());\n            this.level().addFreshEntity(bolt);\n        }\n");
    }
    code
}

pub fn write(output_root: &Path, package: &str, _mod_id: &str, java_files: &BTreeMap<String, PathBuf>) -> Result<(usize, usize)> {
    let package_path = package.replace('.', "/");
    let java_root = output_root.join("src/main/java").join(&package_path);
    let sig = crate::parsing::regex_cache::cached_regex(r"void\s+func_70184_a\(MovingObjectPosition\s+\w+\)\s*\{")?;
    let rock_if = crate::parsing::regex_cache::cached_regex(r"if \(this\.rock_type == (\d+)[^{]*\{")?;

    // Weapon stats (`x_stats = this.get_weaponstats(config, weapons, "Name", harvest, uses, efficiency, DAMAGE, ...)`).
    let mut stats = BTreeMap::new();
    if let Some(main) = java_files.get("OreSpawnMain").and_then(|p| fs::read_to_string(p).ok()) {
        let re = crate::parsing::regex_cache::cached_regex(r#"(\w+_stats)\s*=\s*this\.get_weaponstats\([^,]+,[^,]+,\s*"[^"]+",\s*\d+,\s*\d+,\s*\d+,\s*(\d+),"#)?;
        for c in re.captures_iter(&main) { stats.insert(c[1].to_owned(), c[2].to_owned()); }
    }

    let (mut done, mut skipped) = (0usize, 0usize);
    let entity_dir = java_root.join("entity");
    let Ok(read_dir) = fs::read_dir(&entity_dir) else { return Ok((0, 0)) };
    for entry in read_dir.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(class) = name.strip_prefix("ConvertedProjectile").and_then(|n| n.strip_suffix(".java")) else { continue };
        let (Some(src_path), Ok(mut java)) = (java_files.get(class), fs::read_to_string(entry.path())) else { continue };
        if java.contains("AbstractArrow") || java.contains("onHitEntity") || class.contains("Cage") { continue; }
        let Ok(source) = fs::read_to_string(src_path) else { continue };
        let Some(body) = body_of(&source, &sig) else { continue };

        let hit_code = if body.contains("rock_type ==") {
            let mut cases = String::new();
            for c in rock_if.captures_iter(&body) {
                let open = c.get(0).unwrap().end() - 1;
                let Some(close) = matching_close(&body, open) else { continue };
                if let Some(code) = effects(&body[open + 1..close], &stats, None) {
                    cases.push_str(&format!("            case {}: {{\n{}                break;\n            }}\n", &c[1], code));
                }
            }
            if cases.is_empty() { None } else { Some(format!("        switch (this.getWeaponForm()) {{\n{cases}            default: break;\n        }}\n")) }
        } else {
            let base = crate::parsing::regex_cache::cached_regex(r"float \w+ = ([\d.]+)F;")?.captures(&body).and_then(|c| c[1].parse::<f32>().ok());
            effects(&body, &stats, base)
        };
        let extras = impact_extras(&body);
        let hit_code = hit_code.or_else(|| (!extras.is_empty()).then(String::new));
        let Some(hit_code) = hit_code else {
            if std::env::var_os("MODPORT_PROJECTILE_DEBUG").is_some() { eprintln!("PROJECTILE-SKIP {class}"); }
            skipped += 1;
            continue;
        };
        let methods = projectile_hit_methods(&hit_code, &extras, !has_existing_on_hit(&java));
        let Some(close) = java.rfind('}') else { continue };
        java.insert_str(close, &methods);
        fs::write(entry.path(), java)?;
        done += 1;
    }

    // Launchers: render the thrown projectile as the launcher's own item; rocks carry their rock type.
    let rock_types = rock_item_types(java_files);
    if let Ok(read_dir) = fs::read_dir(java_root.join("item")) {
        for entry in read_dir.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if !name.starts_with("ProjectileLauncherOrespawn") { continue; }
            let Ok(mut java) = fs::read_to_string(entry.path()) else { continue };
            if java.contains("projectile.setItem(") || !java.contains("projectile.shootFromRotation(") { continue; }
            let leaf = name.trim_start_matches("ProjectileLauncherOrespawn").trim_end_matches(".java").to_ascii_lowercase();
            let mut extra = String::from("projectile.setItem(stack.copyWithCount(1));\n                ");
            if let Some(kind) = rock_types.get(&leaf) {
                if java.contains("ConvertedProjectileEntityThrownRock") { extra.push_str(&format!("projectile.setWeaponForm({kind});\n                ")); }
            }
            java = java.replacen("projectile.shootFromRotation(", &format!("{extra}projectile.shootFromRotation("), 1);
            fs::write(entry.path(), java)?;
        }
    }
    Ok((done, skipped))
}


/// Source-backed projectile classes may already provide their own collision handler
/// (for example, fireballs with custom explosions). Do not inject a second onHit override.
fn has_existing_on_hit(java: &str) -> bool {
    crate::parsing::regex_cache::cached_regex(
        r"(?m)\b(?:public|protected|private)\s+void\s+onHit\s*\(\s*(?:net\.minecraft\.world\.phys\.)?HitResult\b"
    )
    .is_ok_and(|signature| signature.is_match(java))
}

/// Append legacy hit damage for entity hits, adding the generic block-hit cleanup only
/// when the translated source class does not already own that override.
fn projectile_hit_methods(hit_code: &str, extras: &str, include_block_hit_override: bool) -> String {
    let mut methods = format!(
        "\n    @Override\n    protected void onHitEntity(net.minecraft.world.phys.EntityHitResult result) {{\n        super.onHitEntity(result);\n        if (this.level().isClientSide()) return;\n        net.minecraft.world.entity.Entity target = result.getEntity();\n        net.minecraft.world.entity.Entity owner = this.getOwner();\n        if (target == owner) return;\n{hit_code}    }}\n"
    );
    if include_block_hit_override {
        methods.push_str(&format!(
            "\n    @Override\n    protected void onHit(net.minecraft.world.phys.HitResult result) {{\n        super.onHit(result);\n        if (this.level().isClientSide()) return;\n{extras}        this.discard();\n    }}\n"
        ));
    }
    methods
}

/// lowercased item path leaf (`redrock`) -> rock type, from `ItemRock`'s `this == OreSpawnMain.MyX` chain.
fn rock_item_types(java_files: &BTreeMap<String, PathBuf>) -> BTreeMap<String, i64> {
    let mut out = BTreeMap::new();
    let (Some(rock), Some(main)) = (java_files.get("ItemRock"), java_files.get("OreSpawnMain")) else { return out };
    let (Ok(rock), Ok(main)) = (fs::read_to_string(rock), fs::read_to_string(main)) else { return out };
    let reg = crate::parsing::regex_cache::cached_regex(r#"GameRegistry\.registerItem\((\w+),\s*"[^"]*?_?([A-Za-z0-9]+)""#).unwrap();
    let mut leaf_of = BTreeMap::new();
    for c in reg.captures_iter(&main) { leaf_of.insert(c[1].to_owned(), c[2].to_ascii_lowercase()); }
    let chain = crate::parsing::regex_cache::cached_regex(r"this == OreSpawnMain\.(\w+)\) \{\s*par2World\.func_72838_d\(new EntityThrownRock\([^,]+,[^,]+,\s*(\d+)\)").unwrap();
    for c in chain.captures_iter(&rock) {
        if let (Some(leaf), Ok(kind)) = (leaf_of.get(&c[1]), c[2].parse::<i64>()) { out.insert(leaf.clone(), kind); }
    }
    out
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_source_defined_projectile_on_hit_override() {
        let source = r#"
            @Override
            protected void onHit(net.minecraft.world.phys.HitResult result) {
                super.onHit(result);
                this.explode();
            }
        "#;
        assert!(has_existing_on_hit(source));

        let injected = projectile_hit_methods("        target.hurt(source, 1.0F);\n", "", false);
        assert!(injected.contains("protected void onHitEntity("));
        assert!(!injected.contains("protected void onHit("));
    }

    #[test]
    fn keeps_generic_block_hit_cleanup_when_source_has_no_override() {
        let generated = projectile_hit_methods("        target.hurt(source, 1.0F);\n", "", true);
        assert!(generated.contains("protected void onHitEntity("));
        assert!(generated.contains("protected void onHit(net.minecraft.world.phys.HitResult result)"));
        assert!(generated.contains("result) {\n"));
    }
}
