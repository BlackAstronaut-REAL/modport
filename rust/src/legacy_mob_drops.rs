//! Mob death drops from decompiled 1.7.10 `dropFewItems` (`func_70628_a`) bodies.
//!
//! Loops, `nextInt` chances, `switch` tables and random enchantments are all plain Java, so the body is carried over
//! as Java: item expressions become registry-id lookups through a generated `LegacyDrops` helper and the random source
//! becomes the mob's own. Bodies that use anything else (other entity state, helpers) are skipped, not guessed.

use std::{collections::BTreeMap, fs, path::{Path, PathBuf}};

use anyhow::Result;
use regex::Regex;

use crate::legacy_recipes::{build_resolver, registration_texts, Resolver};

const ENCHANTMENTS: &[(&str, &str)] = &[
    ("field_77332_c", "protection"), ("field_77329_d", "fire_protection"), ("field_77330_e", "feather_falling"),
    ("field_77327_f", "blast_protection"), ("field_77328_g", "projectile_protection"), ("field_77340_h", "respiration"),
    ("field_77341_i", "aqua_affinity"), ("field_77338_j", "sharpness"), ("field_77339_k", "smite"),
    ("field_77336_l", "bane_of_arthropods"), ("field_77337_m", "knockback"), ("field_77334_n", "fire_aspect"),
    ("field_77335_o", "looting"), ("field_77349_p", "efficiency"), ("field_77348_q", "silk_touch"),
    ("field_77347_r", "unbreaking"), ("field_77346_s", "fortune"), ("field_77345_t", "power"),
    ("field_77344_u", "punch"), ("field_77343_v", "flame"), ("field_77342_w", "infinity"),
];

fn matching_close(text: &str, open: usize, open_ch: char, close_ch: char) -> Option<usize> {
    let mut depth = 0i32;
    for (i, c) in text[open..].char_indices() {
        if c == open_ch { depth += 1; } else if c == close_ch { depth -= 1; if depth == 0 { return Some(open + i); } }
    }
    None
}

fn split_args(args: &str) -> Vec<String> {
    let (mut out, mut depth, mut start) = (Vec::new(), 0i32, 0usize);
    for (i, c) in args.char_indices() {
        match c { '(' | '{' | '[' => depth += 1, ')' | '}' | ']' => depth -= 1,
            ',' if depth == 0 => { out.push(args[start..i].trim().to_owned()); start = i + 1; } _ => {} }
    }
    out.push(args[start..].trim().to_owned());
    out
}

fn convert(body: &str, resolver: &Resolver, tameable: bool) -> Option<String> {
    let mut text = body.replace("this.field_70170_p.field_73012_v", "this.getRandom()").replace("this.field_70146_Z", "this.getRandom()")
        .replace("this.func_70631_g_()", "this.isBaby()");
    if tameable { text = text.replace("this.func_70909_n()", "this.isTame()"); }
    let super_call = Regex::new(r"super\.func_70628_a\([^)]*\)\s*;").ok()?;
    text = super_call.replace_all(&text, "").into_owned();
    for needle in ["this.dropItemRand(", "this.func_145779_a("] {
        while let Some(pos) = text.find(needle) {
            let open = pos + needle.len() - 1;
            let close = matching_close(&text, open, '(', ')')?;
            let args = split_args(&text[open + 1..close]);
            if args.len() != 2 { return None; }
            let Some((id, _, tag)) = resolver.resolve(&args[0]) else {
                if std::env::var_os("MODPORT_DROP_DEBUG").is_some() { eprintln!("DROP-WHY unresolved item {}", args[0]); }
                return None;
            };
            if tag { return None; }
            let replacement = format!("LegacyDrops.drop(this, \"{id}\", {})", args[1]);
            text.replace_range(pos..=close, &replacement);
        }
    }
    let enchant = Regex::new(r"(\w+)\.func_77966_a\(Enchantment\.(field_\w+),").ok()?;
    let mut failed = false;
    text = enchant.replace_all(&text, |c: &regex::Captures| {
        match ENCHANTMENTS.iter().find(|(srg, _)| *srg == &c[2]) {
            Some((_, name)) => format!("LegacyDrops.enchant(this, {}, \"{name}\",", &c[1]),
            None => { failed = true; String::new() }
        }
    }).into_owned();
    if failed { return None; }
    text = Regex::new(r"\bItemStack\b").ok()?.replace_all(&text, "net.minecraft.world.item.ItemStack").into_owned();
    let residue = Regex::new(r"\bEntity[A-Z]\w*|\bItem\b|\b(?:field|func)_\d+|OreSpawnMain|\bItems\.|\bBlocks\.|Enchantment\.|new ItemStack|this\.(?:[a-zA-Z]\w*)").ok()?;
    if let Some(m) = residue.find_iter(&text).find(|m| m.as_str() != "this.getRandom") {
        if std::env::var_os("MODPORT_DROP_DEBUG").is_some() { eprintln!("DROP-WHY residue {}", m.as_str()); }
        return None;
    }
    Some(text)
}

pub fn write(output_root: &Path, package: &str, mod_id: &str, java_files: &BTreeMap<String, PathBuf>) -> Result<(usize, usize)> {
    let texts = registration_texts(java_files);
    let resolver = build_resolver(&texts, output_root, mod_id)?;
    let debug = std::env::var_os("MODPORT_DROP_DEBUG").is_some();
    let package_path = package.replace('.', "/");
    let entity_dir = output_root.join("src/main/java").join(&package_path).join("entity");
    let sig = Regex::new(r"void\s+func_70628_a\(boolean\s+(\w+),\s*int\s+(\w+)\)\s*\{")?;
    let (mut written, mut skipped) = (0usize, 0usize);
    for (class, path) in java_files {
        let target = entity_dir.join(format!("Converted{class}.java"));
        let (Ok(source), Ok(mut java)) = (fs::read_to_string(path), fs::read_to_string(&target)) else { continue };
        let Some(m) = sig.captures(&source) else { continue };
        if java.contains("dropCustomDeathLoot") { continue; }
        let start = m.get(0).unwrap().end() - 1;
        let Some(end) = matching_close(&source, start, '{', '}') else { continue };
        let Some(body) = convert(&source[start + 1..end], &resolver, java.contains("extends TamableAnimal")) else {
            if debug { eprintln!("DROP-SKIP {class}"); }
            skipped += 1;
            continue;
        };
        let method = format!(
            "\n    @Override\n    protected void dropCustomDeathLoot(net.minecraft.server.level.ServerLevel legacyLevel, net.minecraft.world.damagesource.DamageSource legacySource, boolean recentlyHit) {{\n        super.dropCustomDeathLoot(legacyLevel, legacySource, recentlyHit);\n        final boolean {} = recentlyHit;\n        final int {} = 0;\n        LegacyDrops.begin();\n{}\n        LegacyDrops.flush(this);\n    }}\n",
            &m[1], &m[2], body
        );
        let Some(close) = java.rfind('}') else { continue };
        java.insert_str(close, &method);
        java = java.replacen("\npublic final class", &format!("\nimport {package}.registry.LegacyDrops;\n\npublic final class"), 1);
        fs::write(&target, java)?;
        written += 1;
    }
    if written > 0 {
        let registry = output_root.join("src/main/java").join(&package_path).join("registry");
        fs::create_dir_all(&registry)?;
        fs::write(registry.join("LegacyDrops.java"), helper_java(package))?;
    }
    Ok((written, skipped))
}

fn helper_java(package: &str) -> String {
    format!(r#"package {package}.registry;

import java.util.ArrayList;
import java.util.List;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.ResourceKey;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.entity.Mob;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;

/** Runtime support for mob drops carried over from 1.7.10 `dropFewItems` code. */
public final class LegacyDrops {{
    private static final List<ItemStack> PENDING = new ArrayList<>();

    private LegacyDrops() {{}}

    public static void begin() {{
        PENDING.clear();
    }}

    public static ItemStack drop(Mob mob, String id, int count) {{
        Item item = BuiltInRegistries.ITEM.get(ResourceLocation.parse(id));
        ItemStack stack = new ItemStack(item, Math.max(count, 0));
        if (!stack.isEmpty()) PENDING.add(stack);
        return stack;
    }}

    public static void enchant(Mob mob, ItemStack stack, String id, int level) {{
        if (stack == null || stack.isEmpty()) return;
        mob.level().registryAccess().registryOrThrow(Registries.ENCHANTMENT)
            .getHolder(ResourceKey.create(Registries.ENCHANTMENT, ResourceLocation.withDefaultNamespace(id)))
            .ifPresent(holder -> stack.enchant(holder, Math.max(level, 1)));
    }}

    /** Spawns the collected stacks after the body finished, so enchantments are applied before clients see them. */
    public static void flush(Mob mob) {{
        List<ItemStack> stacks = new ArrayList<>(PENDING);
        PENDING.clear();
        for (ItemStack stack : stacks) mob.spawnAtLocation(stack);
    }}
}}
"#)
}
