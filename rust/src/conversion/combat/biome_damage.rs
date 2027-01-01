//! Source and compiled recovery for biome damage-class restrictions and custom damage ids.

use regex::Regex;
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use walkdir::WalkDir;

use crate::bytecode::ClassFile;
use crate::conversion::combat::bytecode::compiled_method_strings;
use crate::conversion::combat::plan::{NativeBiomeDamageClassPlan, NativeDamageTypePlan};

pub(crate) fn collect_custom_damage_types(roots: &[std::path::PathBuf]) -> Vec<NativeDamageTypePlan> {
    let class_decl = crate::parsing::regex_cache::cached_regex(r"(?is)\bclass\s+([A-Za-z_$][A-Za-z0-9_$]*)\s+extends\s+DamageSource\b").unwrap();
    let dynamic_id = crate::parsing::regex_cache::cached_regex(r#"(?is)super\s*\(\s*["']([^"']*\.)["']\s*\+\s*[A-Za-z_$][A-Za-z0-9_$]*\s*\)"#).unwrap();
    let base_message = crate::parsing::regex_cache::cached_regex(r#"(?is)\bbaseMsg\s*=\s*["']([^"']+)["']"#).unwrap();
    let player_suffix = crate::parsing::regex_cache::cached_regex(r#"(?is)baseMsg\s*\+\s*["']([^"']*)["']"#).unwrap();
    let mut files = Vec::new();
    for root in roots {
        for entry in walkdir::WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if entry.file_type().is_file()
                && entry.path().extension().is_some_and(|extension| extension.to_string_lossy().eq_ignore_ascii_case("java"))
            {
                if let Ok(source) = fs::read_to_string(entry.path()) {
                    files.push((entry.path().to_path_buf(), source));
                }
            }
        }
    }

    let mut results = Vec::new();
    for (path, source) in &files {
        let Some(class_match) = class_decl.captures(source) else { continue; };
        if dynamic_id.captures(source).is_none() { continue; }
        let class_name = class_match.get(1).map(|value| value.as_str()).unwrap_or("CustomDamageSource");
        let base = base_message.captures(source)
            .and_then(|capture| capture.get(1))
            .map(|value| value.as_str().replace("%l$s", "%1$s"))
            .unwrap_or_else(|| "%1$s was killed by a custom damage source".to_owned());
        let suffix = player_suffix.captures(source)
            .and_then(|capture| capture.get(1))
            .map(|value| value.as_str().to_owned())
            .unwrap_or_else(|| ", caused by %2$s".to_owned());
        let player = format!("{base}{suffix}");

        let instantiation = crate::parsing::regex_cache::cached_regex(&format!(
            r#"(?is)new\s+{}\s*\(\s*["']([A-Za-z0-9_.-]+)["']"#,
            regex::escape(class_name)
        )).unwrap();
        for (_, caller) in &files {
            for capture in instantiation.captures_iter(caller) {
                let Some(id) = capture.get(1).map(|value| value.as_str()) else { continue; };
                let path_id = id.rsplit('.').next().unwrap_or(id).to_ascii_lowercase();
                if path_id.is_empty() || !path_id.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' || ch == '/') {
                    continue;
                }
                if results.iter().any(|entry: &NativeDamageTypePlan| entry.registry_name == path_id) { continue; }
                results.push(NativeDamageTypePlan {
                    registry_name: path_id,
                    source_class: class_name.to_owned(),
                    base_message: base.clone(),
                    player_message: player.clone(),
                });
            }
        }
        let _ = path;
    }
    results.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    results
}

/// Recover biome damage allowlists from source-backed `allowedTypes()` methods.
pub fn discover_biome_damage_classes(
    roots: &[std::path::PathBuf],
    biomes: &[crate::source::forge::common::worldgen::biomes::LegacyBiome],
) -> Vec<NativeBiomeDamageClassPlan> {
    let method = crate::parsing::regex_cache::cached_regex(r"(?is)\ballowedTypes\s*\([^)]*\)\s*\{([^}]*)\}").unwrap();
    let returned_string = crate::parsing::regex_cache::cached_regex(r#"(?is)\breturn\s+["']([^"']+)["']"#).unwrap();
    let mut plans = Vec::new();

    for root in roots {
        for entry in walkdir::WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
            if !entry.file_type().is_file()
                || !entry.path().extension().is_some_and(|extension| extension.to_string_lossy().eq_ignore_ascii_case("java"))
            { continue; }
            let Some(class_name) = entry.path().file_stem().and_then(|name| name.to_str()) else { continue; };
            let Some(biome) = biomes.iter().find(|biome| biome.class_name == class_name) else { continue; };
            let Ok(source) = fs::read_to_string(entry.path()) else { continue; };
            let Some(body) = method.captures(&source).and_then(|capture| capture.get(1)) else { continue; };

            let mut allowed_classes = returned_string.captures_iter(body.as_str())
                .filter_map(|capture| capture.get(1))
                .map(|value| value.as_str().trim().to_owned())
                .filter(|value| !value.is_empty())
                .collect::<Vec<_>>();
            allowed_classes.sort();
            allowed_classes.dedup();
            if allowed_classes.is_empty() { continue; }

            plans.push(NativeBiomeDamageClassPlan {
                biome_slug: biome.slug.clone(),
                source_class: class_name.to_owned(),
                allowed_classes,
            });
        }
    }

    plans.sort_by(|left, right| left.biome_slug.cmp(&right.biome_slug));
    plans.dedup_by(|left, right| left.biome_slug == right.biome_slug);
    plans
}

/// Recover biome damage allowlists from compiled return-value methods.
pub fn discover_compiled_biome_damage_classes(
    class_files: &BTreeMap<String, PathBuf>,
    biomes: &[crate::source::forge::common::worldgen::biomes::LegacyBiome],
) -> Vec<NativeBiomeDamageClassPlan> {
    let mut parsed = Vec::new();
    for path in class_files.values() {
        let Ok(bytes) = fs::read(path) else { continue; };
        let Ok(class) = ClassFile::parse(&bytes) else { continue; };
        let Some(name) = class.this_name().map(str::to_owned) else { continue; };
        parsed.push((name, path.clone(), class));
    }

    let mut plans = Vec::new();
    for biome in biomes {
        let Some((name, _, class)) = parsed.iter().find(|(name, _, _)| {
            name.rsplit('/').next() == Some(biome.class_name.as_str())
        }) else { continue; };

        let mut allowed_classes = Vec::new();
        for method in &class.methods {
            let lower_name = method.name.to_ascii_lowercase();
            let semantic_name = matches!(
                lower_name.as_str(),
                "allowedtypes" | "getallowedtypes" | "getalloweddamageTypes"
                    | "getalloweddamagetypes" | "damageclasses" | "getdamageclasses"
            ) || ((lower_name.contains("damage") || lower_name.contains("type"))
                && (method.descriptor.contains("Ljava/util/Set;")
                    || method.descriptor.contains("Ljava/util/List;")
                    || method.descriptor.contains("[Ljava/lang/String;")));
            if !semantic_name { continue; }

            for value in compiled_method_strings(class, method) {
                allowed_classes.extend(value.split([',', ';', '|'])
                    .map(str::trim)
                    .filter(|part| !part.is_empty())
                    .map(str::to_owned));
            }
        }

        allowed_classes.sort();
        allowed_classes.dedup();
        if allowed_classes.is_empty() { continue; }
        plans.push(NativeBiomeDamageClassPlan {
            biome_slug: biome.slug.clone(),
            source_class: name.rsplit('/').next().unwrap_or(name).to_owned(),
            allowed_classes,
        });
    }

    plans.sort_by(|left, right| left.biome_slug.cmp(&right.biome_slug));
    plans.dedup_by(|left, right| left.biome_slug == right.biome_slug);
    plans
}

pub(crate) fn snake_case_damage_identifier(value: &str) -> String {
    let simple = value.rsplit('/').next().unwrap_or(value);
    let simple = simple.strip_suffix("Source").unwrap_or(simple);
    let mut result = String::new();
    let chars: Vec<char> = simple.chars().collect();
    for (index, ch) in chars.iter().copied().enumerate() {
        if ch.is_ascii_alphanumeric() {
            if ch.is_ascii_uppercase() && index > 0 {
                let previous = chars[index - 1];
                let next_is_lower = chars.get(index + 1).is_some_and(|next| next.is_ascii_lowercase());
                if (previous.is_ascii_lowercase() || previous.is_ascii_digit())
                    || (previous.is_ascii_uppercase() && next_is_lower)
                {
                    if !result.ends_with('_') { result.push('_'); }
                }
            }
            result.push(ch.to_ascii_lowercase());
        } else if !result.is_empty() && !result.ends_with('_') {
            result.push('_');
        }
    }
    result.trim_matches('_').to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn recovers_biome_damage_allowlists_without_mod_specific_names() {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("AquaticBiome.java"), r#"
            class AquaticBiome extends Biome {
                public String allowedTypes() { return "Aquatic"; }
            }
        "#).unwrap();
        let biomes = vec![crate::source::forge::common::worldgen::biomes::LegacyBiome {
            slug: "coastal_wastes".to_owned(),
            class_name: "AquaticBiome".to_owned(),
            display_name: "Coastal Wastes".to_owned(),
            temperature: 0.7,
            rainfall: 0.2,
        }];
        let plans = discover_biome_damage_classes(&[dir.path().to_path_buf()], &biomes);
        assert_eq!(plans.len(), 1);
        assert_eq!(plans[0].biome_slug, "coastal_wastes");
        assert_eq!(plans[0].allowed_classes, vec!["Aquatic"]);
    }
}
