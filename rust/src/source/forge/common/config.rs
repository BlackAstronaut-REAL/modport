//! Legacy Forge `Configuration` recovery: literal `config.get(category, "Name", default).getInt()` calls in the
//! decompiled sources become a NeoForge `ModConfigSpec` (`LegacyConfig`), and `<Mob>Enable` switches gate natural
//! spawns of matching entities. Names built at runtime (`s + "_rate"`) are not literal and are not recovered.

use anyhow::{Context, Result};
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[derive(Debug, Clone, PartialEq)]
pub struct ConfigEntry {
    pub category: String,
    pub name: String,
    /// A Java literal for the default value, e.g. `1`, `true`, `"x"`, `2.5D`.
    pub default_java: String,
    pub kind: &'static str,
}

pub fn scan_config_entries(roots: &[PathBuf]) -> Vec<ConfigEntry> {
    let category = crate::parsing::regex_cache::cached_regex(r#"String\s+(\w+)\s*=\s*"([^"]*)"\s*;"#).unwrap();
    let call = crate::parsing::regex_cache::cached_regex(
        r#"config\.get\(\s*(\w+|"[^"]*")\s*,\s*"([^"]+)"\s*,\s*([^;]*?)\)\s*\.(getInt|getBoolean|getString|getDouble)\(\)"#,
    ).unwrap();
    let mut entries: Vec<ConfigEntry> = Vec::new();
    let mut seen = BTreeSet::new();
    for root in roots {
        for entry in WalkDir::new(root).into_iter().flatten() {
            if !entry.file_type().is_file() || entry.path().extension().and_then(|e| e.to_str()) != Some("java") { continue }
            let Ok(text) = fs::read_to_string(entry.path()) else { continue };
            if !text.contains("Configuration") || !text.contains("config.get(") { continue }
            let categories: BTreeMap<String, String> = category.captures_iter(&text)
                .map(|c| (c[1].to_owned(), c[2].to_owned())).collect();
            for capture in call.captures_iter(&text) {
                let raw_category = &capture[1];
                let category_name = if let Some(literal) = raw_category.strip_prefix('"') {
                    literal.trim_end_matches('"').to_owned()
                } else if let Some(name) = categories.get(raw_category) { name.clone() } else { continue };
                let default = capture[3].trim();
                let kind = match &capture[4] { "getInt" => "int", "getBoolean" => "boolean", "getString" => "string", _ => "double" };
                let Some(default_java) = literal_default(default, kind) else { continue };
                if !seen.insert((category_name.clone(), capture[2].to_owned())) { continue }
                entries.push(ConfigEntry { category: category_name, name: capture[2].to_owned(), default_java, kind });
            }
        }
    }
    entries
}

fn literal_default(text: &str, kind: &str) -> Option<String> {
    match kind {
        "int" => text.trim_end_matches(['L', 'l']).parse::<i64>().ok().filter(|v| i32::try_from(*v).is_ok()).map(|v| v.to_string()),
        "boolean" => matches!(text, "true" | "false").then(|| text.to_owned()),
        "string" => (text.starts_with('"') && text.ends_with('"') && text.len() >= 2 && !text[1..text.len() - 1].contains('"')).then(|| text.to_owned()),
        _ => text.trim_end_matches(['d', 'D', 'f', 'F']).parse::<f64>().ok().map(|v| format!("{v:?}D")),
    }
}

pub fn write_legacy_config(
    output_root: &Path, package: &str, mod_id: &str, entries: &[ConfigEntry],
) -> Result<Vec<String>> {
    if entries.is_empty() { return Ok(Vec::new()) }
    let mut definitions = String::new();
    let mut current: Option<&str> = None;
    let mut used = BTreeSet::new();
    for entry in entries {
        if current != Some(entry.category.as_str()) {
            if current.is_some() { definitions.push_str("        builder.pop();\n"); }
            definitions.push_str(&format!("        builder.push(\"{}\");\n", entry.category));
            current = Some(&entry.category);
        }
        let unique = used.insert(entry.name.clone());
        let java_type = match entry.kind { "int" => "Integer", "boolean" => "Boolean", "string" => "String", _ => "Double" };
        let define = if entry.kind == "int" {
            format!("builder.define(\"{}\", {})", entry.name, entry.default_java)
        } else {
            format!("builder.define(\"{}\", {})", entry.name, entry.default_java)
        };
        if unique {
            definitions.push_str(&format!("        VALUES.put(\"{}\", {define});\n", entry.name));
            let _ = java_type;
        } else {
            definitions.push_str(&format!("        {define};\n"));
        }
    }
    definitions.push_str("        builder.pop();\n");
    let flags: Vec<String> = entries.iter()
        .filter(|entry| entry.kind == "int" && entry.name.ends_with("Enable") && entry.name.len() > 6)
        .map(|entry| format!("        MOB_FLAGS.put(\"{}\", \"{}\");", entry.name[..entry.name.len() - 6].to_ascii_lowercase(), entry.name))
        .collect();
    let has_disable_all = entries.iter().any(|entry| entry.name == "AllMobsDisable");
    let java = format!(r#"package {package}.config;

import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.world.entity.MobSpawnType;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.common.ModConfigSpec;
import net.neoforged.neoforge.event.entity.living.FinalizeSpawnEvent;

import java.util.LinkedHashMap;
import java.util.Map;

/** Settings recovered from the legacy Forge configuration file; they appear in the mod's config screen and TOML. */
@EventBusSubscriber(modid = "{mod_id}")
public final class LegacyConfig {{
    public static final ModConfigSpec SPEC;
    private static final Map<String, ModConfigSpec.ConfigValue<?>> VALUES = new LinkedHashMap<>();
    private static final Map<String, String> MOB_FLAGS = new LinkedHashMap<>();

    static {{
        ModConfigSpec.Builder builder = new ModConfigSpec.Builder();
{definitions}        SPEC = builder.build();
{flags}
    }}

    private LegacyConfig() {{}}

    public static int getInt(String name, int fallback) {{
        try {{
            Object value = VALUES.get(name).get();
            return value instanceof Number number ? number.intValue() : fallback;
        }} catch (RuntimeException notLoaded) {{
            return fallback;
        }}
    }}

    public static boolean enabled(String name, boolean fallback) {{
        try {{
            Object value = VALUES.get(name).get();
            if (value instanceof Boolean flag) return flag;
            return value instanceof Number number ? number.intValue() != 0 : fallback;
        }} catch (RuntimeException notLoaded) {{
            return fallback;
        }}
    }}

    public static double getDouble(String name, double fallback) {{
        try {{
            Object value = VALUES.get(name).get();
            return value instanceof Number number ? number.doubleValue() : fallback;
        }} catch (RuntimeException notLoaded) {{
            return fallback;
        }}
    }}

    @SubscribeEvent
    public static void onFinalizeSpawn(FinalizeSpawnEvent event) {{
        MobSpawnType type = event.getSpawnType();
        if (type != MobSpawnType.NATURAL && type != MobSpawnType.CHUNK_GENERATION && type != MobSpawnType.PATROL) return;
        var id = BuiltInRegistries.ENTITY_TYPE.getKey(event.getEntity().getType());
        if (!"{mod_id}".equals(id.getNamespace())) return;
        if ({disable_all}) {{ event.setSpawnCancelled(true); return; }}
        String stem = id.getPath().replace("_", "");
        String flag = MOB_FLAGS.get(stem);
        if (flag != null && VALUES.containsKey(flag) && !enabled(flag, true)) event.setSpawnCancelled(true);
    }}
}}
"#,
        flags = if flags.is_empty() { String::new() } else { format!("{}\n", flags.join("\n")) },
        disable_all = if has_disable_all { "getInt(\"AllMobsDisable\", 0) != 0" } else { "false" });
    let root = output_root.join("src/main/java").join(package.replace('.', "/"));
    fs::create_dir_all(root.join("config"))?;
    fs::write(root.join("config/LegacyConfig.java"), java).context("writing LegacyConfig.java")?;
    let entry_path = root.join("NeoForgeMod.java");
    let mut entry = fs::read_to_string(&entry_path)?;
    let constructor = "public NeoForgeMod(IEventBus modEventBus) {";
    if !entry.contains("LegacyConfig.SPEC") && entry.contains(constructor) {
        entry = entry.replacen(constructor, &format!(
            "public NeoForgeMod(IEventBus modEventBus, net.neoforged.fml.ModContainer modContainer) {{\n        modContainer.registerConfig(net.neoforged.fml.config.ModConfig.Type.COMMON, {package}.config.LegacyConfig.SPEC);"), 1);
        fs::write(&entry_path, entry)?;
    }
    let rel = package.replace('.', "/");
    Ok(vec![format!("src/main/java/{rel}/config/LegacyConfig.java"), format!("src/main/java/{rel}/NeoForgeMod.java")])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recovers_literal_config_entries() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("Main.java"), r#"
import net.minecraftforge.common.config.Configuration;
class Main { void pre() {
  Configuration config = new Configuration(f);
  String mobs = "Mobs";
  A = config.get(mobs, "AEnable", 1).getInt();
  B = config.get(mobs, "Scale", 2.5).getDouble();
  C = config.get(mobs, s + "_x", 3).getInt();
  D = config.get("Tweaks", "Flag", true).getBoolean();
}}"#).unwrap();
        let entries = scan_config_entries(&[dir.path().to_path_buf()]);
        let names: Vec<_> = entries.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, vec!["AEnable", "Scale", "Flag"]);
        assert_eq!(entries[1].default_java, "2.5D");
    }
}
