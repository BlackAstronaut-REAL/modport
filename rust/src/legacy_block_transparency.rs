//! Block models whose textures contain transparent pixels get a cutout (or translucent) render type;
//! in the solid layer the hidden RGB values under transparent pixels show up as stray textures.

use anyhow::Result;
use serde_json::{json, Value};
use std::fs;
use std::path::Path;

/// (transparent pixels, semi-transparent pixels)
fn alpha_counts(path: &Path) -> (usize, usize) {
    let Ok(file) = fs::File::open(path) else { return (0, 0) };
    let Ok(mut reader) = png::Decoder::new(file).read_info() else { return (0, 0) };
    let mut buffer = vec![0; reader.output_buffer_size()];
    let Ok(info) = reader.next_frame(&mut buffer) else { return (0, 0) };
    let (stride, at) = match (info.color_type, info.bit_depth) {
        (png::ColorType::Rgba, png::BitDepth::Eight) => (4, 3),
        (png::ColorType::GrayscaleAlpha, png::BitDepth::Eight) => (2, 1),
        _ => return (0, 0),
    };
    let data = &buffer[..info.buffer_size()];
    (data.chunks(stride).filter(|p| p[at] == 0).count(), data.chunks(stride).filter(|p| p[at] > 0 && p[at] < 255).count())
}

pub fn write(output_root: &Path) -> Result<usize> {
    let assets = output_root.join("src/main/resources/assets");
    let Ok(namespaces) = fs::read_dir(&assets) else { return Ok(0) };
    let mut patched = 0usize;
    for ns in namespaces.flatten() {
        let models = ns.path().join("models/block");
        let Ok(entries) = fs::read_dir(&models) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") { continue }
            let Ok(text) = fs::read_to_string(&path) else { continue };
            let Ok(mut model) = serde_json::from_str::<Value>(&text) else { continue };
            if model.get("render_type").is_some() { continue }
            let Some(textures) = model.get("textures").and_then(Value::as_object) else { continue };
            let (mut clear, mut semi) = (0usize, 0usize);
            for value in textures.values().filter_map(Value::as_str) {
                if value.starts_with('#') { continue }
                let (namespace, rel) = value.split_once(':').unwrap_or(("minecraft", value));
                if namespace == "minecraft" { continue }
                let (c, s) = alpha_counts(&assets.join(namespace).join("textures").join(format!("{rel}.png")));
                clear += c; semi += s;
            }
            let render_type = if semi > 8 { "minecraft:translucent" } else if clear > 0 || semi > 0 { "minecraft:cutout" } else { continue };
            model["render_type"] = json!(render_type);
            fs::write(&path, serde_json::to_string_pretty(&model)?)?;
            patched += 1;
        }
    }
    Ok(patched)
}
