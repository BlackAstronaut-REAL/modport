//! NeoForge 1.21.1 legacy potion effect registration and icon resources.

use anyhow::Result;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

use crate::conversion::combat::plan::NativeLegacyPotionEffect;

pub fn legacy_effect_java_field_name(field_name: &str, registry_name: &str) -> String {
    let value = if field_name.trim().is_empty() { registry_name } else { field_name };
    let mut name = String::new();
    let mut previous_lower_or_digit = false;
    for ch in value.chars() {
        if ch.is_ascii_alphanumeric() {
            if ch.is_ascii_uppercase() && previous_lower_or_digit && !name.is_empty()
                && !name.ends_with('_') {
                name.push('_');
            }
            name.push(ch.to_ascii_uppercase());
            previous_lower_or_digit = ch.is_ascii_lowercase() || ch.is_ascii_digit();
        } else {
            if !name.is_empty() && !name.ends_with('_') { name.push('_'); }
            previous_lower_or_digit = false;
        }
    }
    let name = name.trim_matches('_');
    let name = if name.is_empty() || name.as_bytes()[0].is_ascii_digit() {
        format!("N_{name}")
    } else {
        name.to_owned()
    };
    format!("EFFECT_{name}")
}

pub fn generate_legacy_mob_effect_java(package: &str) -> String {
    format!(r#"package {package}.effect;

import java.util.Set;
import net.minecraft.world.effect.MobEffect;
import net.minecraft.world.effect.MobEffectCategory;
import net.minecraft.world.effect.MobEffectInstance;
import net.neoforged.neoforge.common.EffectCure;

/** Holds the metadata exposed by legacy Potion subclasses. */
public final class LegacyMobEffect extends MobEffect {{
    private final boolean negativeLostEffect;

    public LegacyMobEffect(boolean negativeLostEffect, int liquidColor) {{
        // Legacy PotionBasic always called Potion(false, color) and kept its own bad-effect flag, so that
        // flag decides whether the effect is shown (and tooltipped) as harmful.
        super(negativeLostEffect ? MobEffectCategory.HARMFUL : MobEffectCategory.BENEFICIAL, liquidColor);
        this.negativeLostEffect = negativeLostEffect;
    }}

    public boolean negativeLostEffect() {{
        return this.negativeLostEffect;
    }}

    @Override
    public void fillEffectCures(Set<EffectCure> cures, MobEffectInstance effectInstance) {{
        // PotionBasic.getCurativeItems() returned an empty list.
    }}
}}
"#)
}

pub fn generate_legacy_potion_effect_registry_java(
    package: &str,
    mod_id: &str,
    effects: &[NativeLegacyPotionEffect],
) -> String {
    // Multiple source fields may alias the same registry entry. Register each
    // ID once, then expose the additional Java fields as Holder aliases.
    let mut registered = BTreeMap::<String, String>::new();
    let registrations = effects.iter().map(|effect| {
        let field = legacy_effect_java_field_name(&effect.field_name, &effect.registry_name);
        if let Some(existing_field) = registered.get(&effect.registry_name) {
            format!("    public static final Holder<MobEffect> {field} = {existing_field};")
        } else {
            registered.insert(effect.registry_name.clone(), field.clone());
            format!(
                "    public static final Holder<MobEffect> {field} =\n        EFFECTS.register(\"{}\", () -> new LegacyMobEffect({}, {}));",
                effect.registry_name,
                effect.negative_lost_effect,
                effect.liquid_color
            )
        }
    }).collect::<Vec<_>>().join("\n");
    format!(r#"package {package}.registry;

import {package}.effect.LegacyMobEffect;
import net.minecraft.core.registries.Registries;
import net.minecraft.world.effect.MobEffect;
import net.neoforged.bus.api.IEventBus;
import net.minecraft.core.Holder;
import net.neoforged.neoforge.registries.DeferredRegister;

/** Registrations reconstructed from legacy static Potion fields. */
public final class ModEffects {{
    public static final DeferredRegister<MobEffect> EFFECTS =
        DeferredRegister.create(Registries.MOB_EFFECT, "{mod_id}");

{registrations}

    private ModEffects() {{}}

    public static void register(IEventBus modEventBus) {{
        EFFECTS.register(modEventBus);
    }}
}}
"#)
}

fn decode_png_rgba(path: &Path) -> Result<(u32, u32, Vec<u8>)> {
    let file = fs::File::open(path)?;
    let mut decoder = png::Decoder::new(std::io::BufReader::new(file));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info()?;
    let mut buffer = vec![0; reader.output_buffer_size()];
    let frame = reader.next_frame(&mut buffer)?;
    let pixels = &buffer[..frame.buffer_size()];
    let mut rgba = Vec::with_capacity((frame.width * frame.height * 4) as usize);
    match frame.color_type {
        png::ColorType::Rgba => rgba.extend_from_slice(pixels),
        png::ColorType::Rgb => {
            for pixel in pixels.chunks_exact(3) {
                rgba.extend_from_slice(&[pixel[0], pixel[1], pixel[2], 255]);
            }
        }
        png::ColorType::GrayscaleAlpha => {
            for pixel in pixels.chunks_exact(2) {
                rgba.extend_from_slice(&[pixel[0], pixel[0], pixel[0], pixel[1]]);
            }
        }
        png::ColorType::Grayscale => {
            for value in pixels {
                rgba.extend_from_slice(&[*value, *value, *value, 255]);
            }
        }
        _ => anyhow::bail!("Unsupported potion icon atlas color type"),
    }
    Ok((frame.width, frame.height, rgba))
}

fn locate_legacy_potion_icon_atlas(resources_root: &Path, textures: &Path, page: usize) -> Option<PathBuf> {
    let exact = if page == 0 {
        textures.join("gui/potion_icons.png")
    } else {
        textures.join("gui/potion_icons2.png")
    };
    if exact.is_file() { return Some(exact); }

    let assets = resources_root.join("assets");
    if !assets.is_dir() { return None; }
    let mut candidates = WalkDir::new(&assets).follow_links(false).into_iter()
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_type().is_file()
            && entry.path().extension().is_some_and(|extension| extension.eq_ignore_ascii_case("png")))
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
            let compact = name.chars().filter(|ch| ch.is_ascii_alphanumeric()).collect::<String>();
            compact.contains("potionicon").then(|| entry.into_path())
        })
        .collect::<Vec<_>>();
    candidates.sort();
    if page == 0 {
        candidates.iter().find(|path| {
            let name = path.file_stem().unwrap_or_default().to_string_lossy().to_ascii_lowercase();
            !name.ends_with('2') && !name.ends_with("_02")
        }).cloned().or_else(|| candidates.first().cloned())
    } else {
        candidates.iter().find(|path| {
            let name = path.file_stem().unwrap_or_default().to_string_lossy().to_ascii_lowercase();
            name.ends_with('2') || name.ends_with("_02")
        }).cloned()
    }
}

fn write_effect_fallback_icon(path: &Path, liquid_color: i32) -> Result<()> {
    let width = 18u32;
    let height = 18u32;
    let color = liquid_color as u32;
    let (red, green, blue) = (((color >> 16) & 0xff) as u8, ((color >> 8) & 0xff) as u8, (color & 0xff) as u8);
    let mut pixels = vec![0u8; (width * height * 4) as usize];
    let inside = |x: i32, y: i32| {
        (2..=5).contains(&y) && (7..=10).contains(&x)
            || y == 6 && (6..=11).contains(&x)
            || (7..=15).contains(&y) && (4..=13).contains(&x)
            || y == 16 && (5..=12).contains(&x)
    };
    for y in 0..height as i32 {
        for x in 0..width as i32 {
            if !inside(x, y) { continue; }
            let edge = !inside(x - 1, y) || !inside(x + 1, y)
                || !inside(x, y - 1) || !inside(x, y + 1);
            let highlight = x == 5 && (9..=13).contains(&y);
            let shade = if edge { 70u8 } else if highlight { 1u8 } else { 0u8 };
            let offset = ((y as u32 * width + x as u32) * 4) as usize;
            pixels[offset] = red.saturating_sub(shade);
            pixels[offset + 1] = green.saturating_sub(shade);
            pixels[offset + 2] = blue.saturating_sub(shade);
            pixels[offset + 3] = if edge { 255 } else { 235 };
        }
    }
    // A narrow pale glass rim and neck make the fallback legible at inventory size.
    for x in 6..=11 {
        let offset = ((6 * width + x) * 4) as usize;
        pixels[offset..offset + 4].copy_from_slice(&[210, 225, 235, 255]);
    }
    for y in 2..=4 {
        let offset = ((y * width + 8) * 4) as usize;
        pixels[offset..offset + 4].copy_from_slice(&[220, 235, 245, 255]);
    }
    if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
    let file = fs::File::create(path)?;
    let mut encoder = png::Encoder::new(file, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(&pixels)?;
    Ok(())
}

pub fn write_legacy_potion_effect_icons(
    resources_root: &Path,
    mod_id: &str,
    effects: &[NativeLegacyPotionEffect],
) -> Result<Vec<String>> {
    let textures = resources_root.join("assets").join(mod_id).join("textures");
    let mut decoded = BTreeMap::<usize, (u32, u32, Vec<u8>)>::new();
    let mut generated = Vec::new();

    let mut seen_registry_names = std::collections::BTreeSet::new();
    for effect in effects {
        // Alias fields share the same underlying icon resource; keep the first
        // recovered definition so a synthetic alias cannot overwrite its icon.
        if !seen_registry_names.insert(effect.registry_name.as_str()) { continue; }
        let page = effect.icon_x.div_euclid(24);
        let page = if (0..=1).contains(&page) { page as usize } else { 0 };
        if !decoded.contains_key(&page) {
            if let Some(atlas_path) = locate_legacy_potion_icon_atlas(resources_root, &textures, page) {
                if let Ok(atlas) = decode_png_rgba(&atlas_path) {
                    decoded.insert(page, atlas);
                }
            }
        }

        let destination = textures.join("mob_effect").join(format!("{}.png", effect.registry_name));
        let mut wrote_atlas_icon = false;
        if let Some((width, height, pixels)) = decoded.get(&page) {
            // Legacy Potion stores the icon index in an eight-column, 18px sprite
            // grid. PotionBasic selects a separate atlas every 24 entries.
            let local_x = effect.icon_x.rem_euclid(24);
            let sprite_column = local_x.rem_euclid(8) as u32;
            let sprite_row = (local_x.div_euclid(8) + effect.icon_y) as u32;
            let source_x = sprite_column * 18;
            // Vanilla's status icon grid starts 198px down its texture; legacy mods keep that layout, so use
            // it whenever the atlas has artwork there, and the top of the image otherwise.
            let grid_top = if *height > 198 + 18 && pixels[((198 * *width) * 4) as usize..].chunks_exact(4).any(|pixel| pixel[3] > 0) { 198 } else { 0 };
            let source_y = grid_top + sprite_row * 18;
            if source_x + 18 <= *width && source_y + 18 <= *height {
                let mut icon = Vec::with_capacity(18 * 18 * 4);
                for row in 0..18u32 {
                    let start = (((source_y + row) * *width + source_x) * 4) as usize;
                    let end = start + 18 * 4;
                    icon.extend_from_slice(&pixels[start..end]);
                }
                if let Some(parent) = destination.parent() { fs::create_dir_all(parent)?; }
                let file = fs::File::create(&destination)?;
                let mut encoder = png::Encoder::new(file, 18, 18);
                encoder.set_color(png::ColorType::Rgba);
                encoder.set_depth(png::BitDepth::Eight);
                let mut writer = encoder.write_header()?;
                writer.write_image_data(&icon)?;
                wrote_atlas_icon = true;
            }
        }
        if !wrote_atlas_icon {
            // Missing/misplaced legacy atlases must not leave registered effects
            // with a missing texture in the status-effect HUD.
            write_effect_fallback_icon(&destination, effect.liquid_color)?;
        }
        generated.push(format!(
            "assets/{mod_id}/textures/mob_effect/{}.png", effect.registry_name
        ));
    }
    generated.sort();
    generated.dedup();
    Ok(generated)
}

/// Mean color of the opaque pixels of an effect icon, as a packed RGB int.
fn icon_average_color(path: &Path) -> Option<i32> {
    let (_, _, rgba) = decode_png_rgba(path).ok()?;
    let (mut r, mut g, mut b, mut n) = (0u64, 0u64, 0u64, 0u64);
    for pixel in rgba.chunks_exact(4).filter(|pixel| pixel[3] > 128) {
        r += pixel[0] as u64; g += pixel[1] as u64; b += pixel[2] as u64; n += 1;
    }
    if n == 0 { return None; }
    Some((((r / n) as i32) << 16) | (((g / n) as i32) << 8) | (b / n) as i32)
}

pub fn write_legacy_potion_effects(
    output_root: &Path,
    resources_root: &Path,
    package: &str,
    mod_id: &str,
    effects: &[NativeLegacyPotionEffect],
) -> Result<(Vec<String>, Vec<String>)> {
    if effects.is_empty() { return Ok((Vec::new(), Vec::new())); }
    let java_root = output_root.join("src/main/java").join(package.replace('.', "/"));
    let effect_root = java_root.join("effect");
    let registry_root = java_root.join("registry");
    fs::create_dir_all(&effect_root)?;
    fs::create_dir_all(&registry_root)?;
    fs::write(effect_root.join("LegacyMobEffect.java"), generate_legacy_mob_effect_java(package))?;
    // Icons first: when every effect shares one placeholder liquid color, each effect takes its icon's average color.
    let generated_resources = write_legacy_potion_effect_icons(resources_root, mod_id, effects)?;
    let mut colored = effects.to_vec();
    if colored.len() > 1 && colored.iter().all(|effect| effect.liquid_color == colored[0].liquid_color) {
        for effect in &mut colored {
            let icon = resources_root.join("assets").join(mod_id).join("textures/mob_effect").join(format!("{}.png", effect.registry_name));
            if let Some(color) = icon_average_color(&icon) { effect.liquid_color = color; }
        }
    }
    fs::write(
        registry_root.join("ModEffects.java"),
        generate_legacy_potion_effect_registry_java(package, mod_id, &colored),
    )?;

    let entrypoint = java_root.join("NeoForgeMod.java");
    if entrypoint.is_file() {
        let mut source = fs::read_to_string(&entrypoint)?;
        let import = format!("import {package}.registry.ModEffects;\n");
        if !source.contains(&import) {
            let package_line = format!("package {package};\n");
            source = source.replacen(&package_line, &format!("{package_line}\n{import}"), 1);
        }
        if !source.contains("ModEffects.register(modEventBus);") {
            let constructor = crate::parsing::regex_cache::cached_regex(r"public NeoForgeMod\([^)]*\) \{")?
                .find(&source)
                .ok_or_else(|| anyhow::anyhow!("Could not locate NeoForgeMod constructor for custom effect registration"))?;
            source.insert_str(constructor.end(), "\n        ModEffects.register(modEventBus);");
        }
        fs::write(&entrypoint, source)?;
    }

    Ok((
        vec![
            format!("src/main/java/{}/effect/LegacyMobEffect.java", package.replace('.', "/")),
            format!("src/main/java/{}/registry/ModEffects.java", package.replace('.', "/")),
        ],
        generated_resources,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn write_test_icon_atlas(path: &Path, blue: u8) {
        if let Some(parent) = path.parent() { fs::create_dir_all(parent).unwrap(); }
        let mut pixels = Vec::with_capacity(256 * 256 * 4);
        for y in 0..256u32 {
            for x in 0..256u32 {
                let alpha = if y >= 198 { 255 } else { 0 };
                pixels.extend_from_slice(&[x as u8, y as u8, blue, alpha]);
            }
        }
        let file = fs::File::create(path).unwrap();
        let mut encoder = png::Encoder::new(file, 256, 256);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().unwrap();
        writer.write_image_data(&pixels).unwrap();
    }


    #[test]
    fn registry_generation_aliases_duplicate_ids_instead_of_registering_them_twice() {
        let effects = vec![
            NativeLegacyPotionEffect {
                field_name: "SOURCE_NULLIFIED".to_owned(),
                registry_name: "nullified".to_owned(),
                negative_lost_effect: true,
                liquid_color: 0x76528a,
                icon_x: 0,
                icon_y: 0,
            },
            NativeLegacyPotionEffect {
                field_name: "NULLIFIED".to_owned(),
                registry_name: "nullified".to_owned(),
                negative_lost_effect: true,
                liquid_color: 0x76528a,
                icon_x: 0,
                icon_y: 0,
            },
        ];
        let java = generate_legacy_potion_effect_registry_java("com.example", "example", &effects);
        assert_eq!(java.matches("EFFECTS.register(\"nullified\"").count(), 1);
        assert!(java.contains("EFFECT_NULLIFIED = EFFECT_SOURCE_NULLIFIED;"));
    }

    #[test]
    fn creates_effect_icons_when_the_legacy_atlas_is_missing_or_misplaced() {
        let temp = tempdir().unwrap();
        let resources_root = temp.path().join("src/main/resources");
        let effects = vec![
            NativeLegacyPotionEffect {
                field_name: "UNMAPPED".to_owned(),
                registry_name: "unmapped_effect".to_owned(),
                negative_lost_effect: true,
                liquid_color: 0x36a8d9,
                icon_x: 0,
                icon_y: 0,
            },
            NativeLegacyPotionEffect {
                field_name: "OUT_OF_ATLAS".to_owned(),
                registry_name: "out_of_atlas".to_owned(),
                negative_lost_effect: false,
                liquid_color: 0x36a8d9,
                icon_x: 24,
                icon_y: 20,
            },
        ];
        let generated = write_legacy_potion_effect_icons(&resources_root, "ported", &effects).unwrap();
        assert_eq!(generated.len(), 2);
        let (_, _, pixels) = decode_png_rgba(
            &resources_root.join("assets/ported/textures/mob_effect/unmapped_effect.png")
        ).unwrap();
        assert_eq!(&pixels[0..4], &[0, 0, 0, 0]);
        assert!(pixels.chunks_exact(4).any(|pixel| pixel[3] != 0));
        assert!(resources_root.join("assets/ported/textures/mob_effect/out_of_atlas.png").is_file());
    }

    #[test]
    fn writes_legacy_potion_registry_and_hooks_neoforge_entrypoint_idempotently() {
        let temp = tempdir().unwrap();
        let java_root = temp.path().join("src/main/java/com/example");
        let resources_root = temp.path().join("src/main/resources");
        let atlas_root = resources_root.join("assets/ported/textures/gui");
        fs::create_dir_all(&java_root).unwrap();
        write_test_icon_atlas(&atlas_root.join("potion_icons.png"), 10);
        write_test_icon_atlas(&atlas_root.join("potion_icons2.png"), 20);
        fs::write(
            java_root.join("NeoForgeMod.java"),
            "package com.example;\n\nimport net.neoforged.bus.api.IEventBus;\n\npublic class NeoForgeMod {\n    public NeoForgeMod(IEventBus modEventBus) {\n    }\n}\n",
        ).unwrap();
        let effects = vec![
            NativeLegacyPotionEffect {
                field_name: "BLOOD_TOXIN".to_owned(),
                registry_name: "blood_toxin".to_owned(),
                negative_lost_effect: true,
                liquid_color: 16_711_757,
                icon_x: 22,
                icon_y: 0,
            },
            NativeLegacyPotionEffect {
                field_name: "DISTORTION".to_owned(),
                registry_name: "distortion".to_owned(),
                negative_lost_effect: true,
                liquid_color: 16_711_757,
                icon_x: 24,
                icon_y: 0,
            },
        ];
        let (generated, generated_resources) = write_legacy_potion_effects(
            temp.path(), &resources_root, "com.example", "ported", &effects
        ).unwrap();
        assert_eq!(generated.len(), 2);
        assert_eq!(generated_resources.len(), 2);
        let blood_icon = resources_root.join("assets/ported/textures/mob_effect/blood_toxin.png");
        let (_, _, blood_pixels) = decode_png_rgba(&blood_icon).unwrap();
        assert_eq!(&blood_pixels[0..4], &[108, 234, 10, 255]);
        let distortion_icon = resources_root.join("assets/ported/textures/mob_effect/distortion.png");
        let (_, _, distortion_pixels) = decode_png_rgba(&distortion_icon).unwrap();
        assert_eq!(&distortion_pixels[0..4], &[0, 198, 20, 255]);
        assert!(temp.path().join("src/main/java/com/example/effect/LegacyMobEffect.java").is_file());
        let registry = fs::read_to_string(
            temp.path().join("src/main/java/com/example/registry/ModEffects.java")
        ).unwrap();
        assert!(registry.contains("EFFECTS.register(\"blood_toxin\""));
        assert!(registry.contains("Holder<MobEffect> EFFECT_BLOOD_TOXIN"));
        let entrypoint = java_root.join("NeoForgeMod.java");
        let source = fs::read_to_string(&entrypoint).unwrap();
        assert!(source.contains("import com.example.registry.ModEffects;"));
        assert!(source.contains("ModEffects.register(modEventBus);"));

        // Re-running the writer must not duplicate the entrypoint registration.
        let (java_files, resource_files) = write_legacy_potion_effects(
            temp.path(), &resources_root, "com.example", "ported", &effects
        ).unwrap();
        assert_eq!(java_files.len(), 2);
        assert_eq!(resource_files.len(), 2);
        let source = fs::read_to_string(entrypoint).unwrap();
        assert_eq!(source.matches("ModEffects.register(modEventBus);").count(), 1);
        assert_eq!(source.matches("import com.example.registry.ModEffects;").count(), 1);
    }

}
