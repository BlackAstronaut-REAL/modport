//! Mob potion effects from decompiled 1.7.10 sources: on-hit effects in `attackEntityAsMob` (`func_70652_k`)
//! and area effects released when the mob is killed inside `attackEntityFrom` (`func_70097_a`, e.g. the Stink Bug).
//!
//! Only statements of a recognised shape are carried over: a `nextInt(N) == K` roll (or none) guarding
//! `target.addEffect(new PotionEffect(Potion.X, duration, amplifier))` where the duration is a literal or
//! `local * literal` with the local's first literal assignment. Anything else is skipped, not guessed.

use std::{collections::BTreeMap, fs, path::{Path, PathBuf}};

use anyhow::Result;
use regex::Regex;

const EFFECTS: &[(&str, &str)] = &[
    ("field_76424_c", "MOVEMENT_SPEED"), ("field_76421_d", "MOVEMENT_SLOWDOWN"), ("field_76422_e", "DIG_SPEED"),
    ("field_76419_f", "DIG_SLOWDOWN"), ("field_76420_g", "DAMAGE_BOOST"), ("field_76430_j", "JUMP"),
    ("field_76431_k", "CONFUSION"), ("field_76428_l", "REGENERATION"), ("field_76429_m", "DAMAGE_RESISTANCE"),
    ("field_76426_n", "FIRE_RESISTANCE"), ("field_76427_o", "WATER_BREATHING"), ("field_76441_p", "INVISIBILITY"),
    ("field_76440_q", "BLINDNESS"), ("field_76439_r", "NIGHT_VISION"), ("field_76438_s", "HUNGER"),
    ("field_76437_t", "WEAKNESS"), ("field_76436_u", "POISON"), ("field_82731_v", "WITHER"),
    ("field_76434_w", "HEALTH_BOOST"), ("field_76444_x", "ABSORPTION"),
];

fn matching_close(text: &str, open: usize) -> Option<usize> {
    let mut depth = 0i32;
    for (i, c) in text[open..].char_indices() {
        match c { '{' => depth += 1, '}' => { depth -= 1; if depth == 0 { return Some(open + i); } } _ => {} }
    }
    None
}

fn effect_constant(field: &str) -> Option<&'static str> {
    EFFECTS.iter().find(|(f, _)| *f == field).map(|(_, n)| *n)
}

struct Found { chance: Option<(u32, u32)>, effect: &'static str, duration: i64, amplifier: i64 }

/// Resolves `600`, `var2 * 20` or `var2` to ticks using the local's first literal assignment before `at`.
fn duration(expr: &str, body: &str, at: usize) -> Option<i64> {
    let expr = expr.trim();
    if let Ok(v) = expr.parse::<i64>() { return Some(v); }
    let mut parts = expr.split('*').map(str::trim);
    let (first, second) = (parts.next()?, parts.next());
    if parts.next().is_some() { return None; }
    let local = |name: &str| -> Option<i64> {
        let re = crate::parsing::regex_cache::cached_regex(&format!(r"(?:int|var)\s+{}\s*=\s*(\d+)\s*;", regex::escape(name))).ok()?;
        re.captures(&body[..at]).and_then(|c| c[1].parse().ok())
    };
    let value = |t: &str| t.parse::<i64>().ok().or_else(|| local(t));
    let a = value(first)?;
    match second { Some(s) => Some(a * value(s)?), None => Some(a) }
}

/// Effects applied to `target_var` in `body`, with an optional `nextInt` guard.
fn scan_effects(body: &str, target_var: &str) -> Vec<Found> {
    let stmt = crate::parsing::regex_cache::cached_regex(&format!(
        r"(?:\(\(EntityLivingBase\){t}\)|{t})\.func_70690_d\(new PotionEffect\(Potion\.(\w+)\.field_76415_H,\s*([^,;]+?),\s*(\d+)\)\);",
        t = regex::escape(target_var)
    )).unwrap();
    let guard = crate::parsing::regex_cache::cached_regex(r"if\s*\((?:[^{};]*?&&\s*)?this\.field_70170_p\.field_73012_v\.nextInt\((\d+)\)\s*==\s*(\d+)(?:\s*&&\s*[\w.]+\s*!=\s*null)?\)\s*\{?\s*$").unwrap();
    let null_guard = crate::parsing::regex_cache::cached_regex(r"if\s*\(\s*[\w.]+\s*!=\s*null\s*\)\s*\{?\s*$").unwrap();
    let mut out = Vec::new();
    for c in stmt.captures_iter(body) {
        let m = c.get(0).unwrap();
        let Some(effect) = effect_constant(&c[1]) else { continue };
        let Some(duration) = duration(&c[2], body, m.start()) else { continue };
        let before = &body[m.start().saturating_sub(160)..m.start()];
        let before_stmt = before.rsplit(|ch| ch == ';' || ch == '}').next().unwrap_or(before);
        let chance = if null_guard.is_match(before_stmt) { None } else if before_stmt.contains("if") {
            match guard.captures(before_stmt) { Some(g) => Some((g[1].parse().unwrap_or(1), g[2].parse().unwrap_or(0))), None => continue }
        } else { None };
        out.push(Found { chance, effect, duration, amplifier: c[3].parse().unwrap_or(0) });
    }
    out
}

fn effect_java(found: &Found, target: &str) -> String {
    let apply = format!("{target}.addEffect(new net.minecraft.world.effect.MobEffectInstance(net.minecraft.world.effect.MobEffects.{}, {}, {}));",
        found.effect, found.duration, found.amplifier);
    match found.chance {
        Some((n, k)) => format!("        if (this.getRandom().nextInt({n}) == {k}) {apply}\n"),
        None => format!("        {apply}\n"),
    }
}

fn insert_before_class_end(java: &mut String, code: &str) -> bool {
    let Some(close) = java.rfind('}') else { return false };
    java.insert_str(close, code);
    true
}

pub fn write(output_root: &Path, package: &str, java_files: &BTreeMap<String, PathBuf>) -> Result<(usize, usize)> {
    let entity_dir = output_root.join("src/main/java").join(package.replace('.', "/")).join("entity");
    let hit_sig = crate::parsing::regex_cache::cached_regex(r"boolean\s+func_70652_k\(Entity\s+(\w+)\)\s*\{")?;
    let hurt_sig = crate::parsing::regex_cache::cached_regex(r"boolean\s+func_70097_a\(DamageSource\s+\w+,\s*float\s+\w+\)\s*\{")?;
    let area = crate::parsing::regex_cache::cached_regex(
        r"func_72330_a\(this\.field_70165_t\s*-\s*\(double\)([\d.]+)F?,\s*this\.field_70163_u\s*-\s*\(double\)([\d.]+)F?,\s*this\.field_70161_v\s*-\s*\(double\)([\d.]+)F?,\s*this\.field_70165_t\s*\+\s*\(double\)([\d.]+)F?,\s*this\.field_70163_u\s*\+\s*\(double\)([\d.]+)F?,\s*this\.field_70161_v\s*\+\s*\(double\)([\d.]+)F?\)"
    )?;
    let lightning_immune = crate::parsing::regex_cache::cached_regex(r"void\s+func_70077_a\(EntityLightningBolt\s+\w+\)\s*\{\s*\}")?;
    let (mut written, mut skipped) = (0usize, 0usize);
    for (class, path) in java_files {
        let target = entity_dir.join(format!("Converted{class}.java"));
        let (Ok(source), Ok(mut java)) = (fs::read_to_string(path), fs::read_to_string(&target)) else { continue };
        let mut additions = String::new();

        if !java.contains("doHurtTarget(") {
            if let Some(m) = hit_sig.captures(&source) {
                let start = m.get(0).unwrap().end() - 1;
                if let Some(end) = matching_close(&source, start) {
                    let body = &source[start..=end];
                    let found = scan_effects(body, &m[1]);
                    if !found.is_empty() {
                        let lines: String = found.iter().map(|f| effect_java(f, "legacyLiving")).collect();
                        additions.push_str(&format!(
                            "\n    @Override\n    public boolean doHurtTarget(net.minecraft.world.entity.Entity legacyTarget) {{\n        boolean legacyHit = super.doHurtTarget(legacyTarget);\n        if (legacyHit && legacyTarget instanceof net.minecraft.world.entity.LivingEntity legacyLiving) {{\n{lines}        }}\n        return legacyHit;\n    }}\n"
                        ));
                    }
                }
            }
        }

        if !java.contains("void die(") {
            if let Some(m) = hurt_sig.find(&source) {
                let start = m.end() - 1;
                if let Some(end) = matching_close(&source, start) {
                    let body = &source[start..=end];
                    let death_part = body.find("func_110143_aJ() <= 0.0F").map(|i| &body[i..]);
                    if let (Some(part), true) = (death_part, area.is_match(body)) {
                        let c = area.captures(part).or_else(|| area.captures(body)).unwrap();
                        let found = scan_effects(part, "var3");
                        if !found.is_empty() {
                            let lines: String = found.iter().map(|f| effect_java(f, "legacyVictim")).collect();
                            additions.push_str(&format!(
                                "\n    @Override\n    public void die(net.minecraft.world.damagesource.DamageSource legacySource) {{\n        super.die(legacySource);\n        if (this.level().isClientSide()) return;\n        net.minecraft.world.phys.AABB legacyBox = new net.minecraft.world.phys.AABB(this.getX() - {}D, this.getY() - {}D, this.getZ() - {}D, this.getX() + {}D, this.getY() + {}D, this.getZ() + {}D);\n        for (net.minecraft.world.entity.LivingEntity legacyVictim : this.level().getEntitiesOfClass(net.minecraft.world.entity.LivingEntity.class, legacyBox)) {{\n            if (legacyVictim == this) continue;\n{lines}        }}\n    }}\n",
                                &c[1], &c[2], &c[3], &c[4], &c[5], &c[6]
                            ));
                        }
                    }
                }
            }
        }

        if !java.contains("thunderHit(") && lightning_immune.is_match(&source) {
            additions.push_str("\n    @Override\n    public void thunderHit(net.minecraft.server.level.ServerLevel legacyLevel, net.minecraft.world.entity.LightningBolt legacyBolt) {\n        // Legacy source overrides onStruckByLightning with an empty body: immune to lightning.\n    }\n");
        }

        if additions.is_empty() { continue; }
        if insert_before_class_end(&mut java, &additions) { fs::write(&target, java)?; written += 1; } else { skipped += 1; }
    }
    Ok((written, skipped))
}
