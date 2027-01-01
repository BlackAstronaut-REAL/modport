//! Mob textures with real semi-transparent pixels (ghosts, glass-like parts) must render through the
//! translucent entity layer; the default cutout layer would make them fully opaque.

use anyhow::Result;
use regex::Regex;
use std::fs;
use std::path::Path;

fn semi_transparent_pixels(path: &Path) -> usize {
    let Ok(file) = fs::File::open(path) else { return 0 };
    let decoder = png::Decoder::new(file);
    let Ok(mut reader) = decoder.read_info() else { return 0 };
    let mut buffer = vec![0; reader.output_buffer_size()];
    let Ok(info) = reader.next_frame(&mut buffer) else { return 0 };
    let (stride, alpha_at) = match (info.color_type, info.bit_depth) {
        (png::ColorType::Rgba, png::BitDepth::Eight) => (4, 3),
        (png::ColorType::GrayscaleAlpha, png::BitDepth::Eight) => (2, 1),
        _ => return 0,
    };
    buffer[..info.buffer_size()].chunks(stride).filter(|px| px[alpha_at] > 0 && px[alpha_at] < 255).count()
}

pub fn write(output_root: &Path, package: &str) -> Result<usize> {
    let path = output_root.join("src/main/java").join(package.replace('.', "/")).join("client/ModEntityRenderers.java");
    let Ok(mut text) = fs::read_to_string(&path) else { return Ok(0) };
    let method = crate::parsing::regex_cache::cached_regex(r#"(public ResourceLocation getTextureLocation\((\w+) entity\) \{\s*return ResourceLocation\.fromNamespaceAndPath\("([^"]+)", "(textures/entity/[^"]+)"\);\s*\})"#)?;
    let assets = output_root.join("src/main/resources/assets");
    let mut count = 0usize;
    let rewritten = method.replace_all(&text, |c: &regex::Captures| {
        let texture = assets.join(&c[3]).join(&c[4]);
        if semi_transparent_pixels(&texture) < 50 { return c[0].to_owned(); }
        count += 1;
        format!("{}\n\n            @Override\n            protected net.minecraft.client.renderer.RenderType getRenderType({} entity, boolean bodyVisible, boolean translucent, boolean glowing) {{\n                return net.minecraft.client.renderer.RenderType.entityTranslucent(this.getTextureLocation(entity));\n            }}", &c[1], &c[2])
    }).into_owned();
    if count > 0 { text = rewritten; fs::write(&path, text)?; }
    Ok(count)
}
