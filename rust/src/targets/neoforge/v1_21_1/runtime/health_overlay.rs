//! NeoForge 1.21.1 GUI-layer emission and resource copying for health overlays.

use std::fs;
use std::path::PathBuf;
use walkdir::WalkDir;

use crate::conversion::combat::health_overlay::NativeHealthOverlayPlan;

/// Copy a recovered HUD atlas into the target mod namespace used by the generated GUI layer.
pub fn copy_health_overlay_texture(
    roots: &[PathBuf],
    resources_root: &std::path::Path,
    mod_id: &str,
    plan: &NativeHealthOverlayPlan,
) -> anyhow::Result<Option<String>> {
    let Some(texture_path) = plan.texture_path.as_deref() else { return Ok(None); };
    let relative = std::path::Path::new(texture_path);
    if relative.is_absolute() || relative.components().any(|part| {
        matches!(part, std::path::Component::ParentDir | std::path::Component::RootDir | std::path::Component::Prefix(_))
    }) {
        anyhow::bail!("Recovered HUD texture path is not a safe relative resource path: {texture_path}");
    }

    let normalized = texture_path.replace('\\', "/").trim_start_matches('/').to_owned();
    let destination = resources_root.join("assets").join(mod_id).join(relative);
    if destination.is_file() {
        return Ok(Some(format!("assets/{mod_id}/{normalized}")));
    }

    let wanted = normalized.to_ascii_lowercase();
    let mut source = None;
    'roots: for root in roots {
        for entry in WalkDir::new(root).follow_links(false).into_iter().filter_map(Result::ok) {
            if !entry.file_type().is_file() { continue; }
            let path = entry.path().to_string_lossy().replace('\\', "/").to_ascii_lowercase();
            if path.ends_with(&wanted) {
                source = Some(entry.path().to_path_buf());
                break 'roots;
            }
        }
    }
    let Some(source) = source else { return Ok(None); };

    if let Some(parent) = destination.parent() { fs::create_dir_all(parent)?; }
    fs::copy(source, &destination)?;
    Ok(Some(format!("assets/{mod_id}/{normalized}")))
}

/// Emit the source-recovered current/max-health HUD as a NeoForge 1.21.1 GUI layer.
pub fn generate_health_overlay_java(package: &str, mod_id: &str, plan: &NativeHealthOverlayPlan) -> String {
    let atlas_enabled = plan.texture_path.is_some()
        && plan.digit_start_u.is_some()
        && plan.separator_u.is_some()
        && plan.compact_suffix_u.is_some();
    let atlas_import = if atlas_enabled { "import net.minecraft.resources.ResourceLocation;\n" } else { "" };
    let value_width = if atlas_enabled {
        format!("value.replace(\".\", \"\").length() * {}", plan.cell_width)
    } else {
        "minecraft.font.width(value)".to_owned()
    };
    let atlas_code = if atlas_enabled {
        format!(r#"    private static final ResourceLocation TEXTURE = ResourceLocation.fromNamespaceAndPath("{mod_id}", "{texture}");
    private static final int DIGIT_START_U = {digit_start};
    private static final int DIGIT_STEP = {digit_step};
    private static final int DECIMAL_U = {decimal_u};
    private static final int SEPARATOR_U = {separator_u};
    private static final int COMPACT_SUFFIX_U = {suffix_u};
    private static final int CELL_WIDTH = {cell_width};
    private static final int CELL_HEIGHT = {cell_height};
    private static final int TEXTURE_WIDTH = {texture_width};
    private static final int TEXTURE_HEIGHT = {texture_height};
    private static final int ANIMATION_FRAMES = {frames};
    private static final int ANIMATION_INTERVAL_FRAMES = {interval};
    private static int renderFrames;
    private static int animationOffset;

    private static int spriteU(char glyph) {{
        if (glyph >= '0' && glyph <= '9') return DIGIT_START_U + (glyph - '0') * DIGIT_STEP;
        return switch (glyph) {{
            case '.' -> DECIMAL_U;
            case '/' -> SEPARATOR_U;
            case 'k' -> COMPACT_SUFFIX_U;
            default -> -1;
        }};
    }}

    private static void drawHealth(GuiGraphics graphics, String value, int x, int y) {{
        if (renderFrames++ % ANIMATION_INTERVAL_FRAMES == 0) {{
            animationOffset++;
            int cycle = value.length() * ANIMATION_FRAMES + ANIMATION_FRAMES;
            if (animationOffset >= cycle) animationOffset = 0;
        }}
        int cursor = 0;
        for (int index = 0; index < value.length(); index++) {{
            char glyph = value.charAt(index);
            int u = spriteU(glyph);
            if (u >= 0) {{
                int v = Math.floorDiv(animationOffset, ANIMATION_FRAMES) == index
                    ? CELL_HEIGHT * (animationOffset % ANIMATION_FRAMES) : 0;
                graphics.blit(TEXTURE, x + cursor, y, u, v, CELL_WIDTH, CELL_HEIGHT, TEXTURE_WIDTH, TEXTURE_HEIGHT);
            }}
            cursor += glyph == '.' ? Math.max(1, CELL_WIDTH / 3) : CELL_WIDTH;
        }}
        graphics.blit(TEXTURE, x - CELL_WIDTH - 2, y, 0, 0, CELL_WIDTH, CELL_HEIGHT, TEXTURE_WIDTH, TEXTURE_HEIGHT);
    }}
"#,
            texture=plan.texture_path.as_deref().unwrap_or("textures/gui/health.png"),
            digit_start=plan.digit_start_u.unwrap_or(0),
            digit_step=plan.digit_step,
            decimal_u=plan.decimal_u.unwrap_or(0),
            separator_u=plan.separator_u.unwrap_or(0),
            suffix_u=plan.compact_suffix_u.unwrap_or(0),
            cell_width=plan.cell_width,
            cell_height=plan.cell_height,
            texture_width=plan.texture_width,
            texture_height=plan.texture_height,
            frames=plan.animation_frames.max(1),
            interval=plan.animation_interval_frames.max(1),
        )
    } else {
        r#"    private static void drawHealth(GuiGraphics graphics, String value, int x, int y) {
        graphics.drawString(Minecraft.getInstance().font, value, x, y, 0xFFFFFF, true);
    }
"#.to_owned()
    };

    format!(r#"package {package}.client;

import net.minecraft.client.DeltaTracker;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.world.entity.player.Player;
import net.neoforged.api.distmarker.Dist;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.client.event.RegisterGuiLayersEvent;
{atlas_import}
@EventBusSubscriber(modid = "{mod_id}", bus = EventBusSubscriber.Bus.MOD, value = Dist.CLIENT)
public final class HealthValueOverlay {{
    private static final int COMPACT_THRESHOLD = {threshold};
    private HealthValueOverlay() {{}}

    @SubscribeEvent
    public static void registerGuiLayers(RegisterGuiLayersEvent event) {{
        event.registerAboveAll(net.minecraft.resources.ResourceLocation.fromNamespaceAndPath("{mod_id}", "health_counter"), HealthValueOverlay::render);
    }}

    private static void render(GuiGraphics graphics, DeltaTracker deltaTracker) {{
        Minecraft minecraft = Minecraft.getInstance();
        Player player = minecraft.player;
        if (player == null || minecraft.screen != null) return;

        String current = formatHealth(Math.round(player.getHealth()));
        String maximum = formatHealth(Math.round(player.getMaxHealth()));
        String value = current + "/" + maximum;
        int width = {value_width};
        int x = (minecraft.getWindow().getGuiScaledWidth() / 2 - 91) / 2 - width / 2 + {x_offset};
        int y = minecraft.getWindow().getGuiScaledHeight() - 13 + {y_offset};
        drawHealth(graphics, value, x, y);
    }}

    private static String formatHealth(int health) {{
        if (health > COMPACT_THRESHOLD) {{
            float compact = Math.round(health / 100.0F) / 10.0F;
            return compact + "k";
        }}
        return Integer.toString(health);
    }}

{atlas_code}}}
"#,
        package=package,
        mod_id=mod_id,
        atlas_import=atlas_import,
        threshold=plan.compact_threshold,
        x_offset=plan.x_offset,
        y_offset=plan.y_offset,
        value_width=value_width,
        atlas_code=atlas_code,
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn generated_overlay_registers_only_on_the_client_mod_bus() {
        let plan = NativeHealthOverlayPlan {
            source_class: "NumericVitals".to_owned(),
            source_path: "NumericVitals.java".to_owned(),
            texture_path: None,
            digit_start_u: None,
            digit_step: 9,
            decimal_u: None,
            separator_u: None,
            compact_suffix_u: None,
            cell_width: 9,
            cell_height: 9,
            texture_width: 256,
            texture_height: 256,
            animation_frames: 1,
            animation_interval_frames: 1,
            compact_threshold: 1000,
            x_offset: 0,
            y_offset: 0,
        };
        let java = generate_health_overlay_java("com.example.ported", "ported", &plan);
        assert!(java.contains("@EventBusSubscriber(modid = \"ported\""));
        assert!(java.contains("bus = EventBusSubscriber.Bus.MOD"));
        assert!(java.contains("value = Dist.CLIENT"));
        assert!(java.contains("@SubscribeEvent"));
        assert!(java.contains("RegisterGuiLayersEvent event"));
        assert!(java.contains("int width = minecraft.font.width(value);"));
        assert!(java.contains("graphics.drawString(Minecraft.getInstance().font, value, x, y, 0xFFFFFF, true);"));
    }

    #[test]
    fn atlas_backed_overlay_emits_the_recovered_glyph_dimensions() {
        let plan = NativeHealthOverlayPlan {
            source_class: "HudRenderer".to_owned(),
            source_path: "HudRenderer.class".to_owned(),
            texture_path: Some("textures/gui/vitals.png".to_owned()),
            digit_start_u: Some(10),
            digit_step: 9,
            decimal_u: Some(118),
            separator_u: Some(109),
            compact_suffix_u: Some(100),
            cell_width: 9,
            cell_height: 9,
            texture_width: 256,
            texture_height: 256,
            animation_frames: 4,
            animation_interval_frames: 5,
            compact_threshold: 1000,
            x_offset: 2,
            y_offset: -3,
        };
        let java = generate_health_overlay_java("com.example.ported", "ported", &plan);
        assert!(java.contains("private static final int CELL_WIDTH = 9;"));
        assert!(java.contains("private static final int CELL_HEIGHT = 9;"));
        assert!(java.contains("int width = value.replace(\".\", \"\").length() * 9;"));
        assert!(java.contains("graphics.blit(TEXTURE"));
    }

    #[test]
    fn copies_health_overlay_texture_into_target_namespace() {
        let source_root = tempdir().unwrap();
        let resources_root = tempdir().unwrap();
        let source_texture = source_root.path()
            .join("assets/lostinfinity/textures/gui/healthicon.png");
        fs::create_dir_all(source_texture.parent().unwrap()).unwrap();
        fs::write(&source_texture, b"health atlas").unwrap();
        let plan = NativeHealthOverlayPlan {
            source_class: "HealthValueGUI".to_owned(),
            source_path: "HealthValueGUI.class".to_owned(),
            texture_path: Some("textures/gui/healthicon.png".to_owned()),
            digit_start_u: Some(10),
            digit_step: 9,
            decimal_u: Some(118),
            separator_u: Some(109),
            compact_suffix_u: Some(100),
            cell_width: 9,
            cell_height: 9,
            texture_width: 256,
            texture_height: 256,
            animation_frames: 4,
            animation_interval_frames: 5,
            compact_threshold: 1000,
            x_offset: 0,
            y_offset: 0,
        };
        let path = copy_health_overlay_texture(
            &[source_root.path().to_path_buf()],
            resources_root.path(),
            "ported",
            &plan,
        ).unwrap().unwrap();
        assert_eq!(path, "assets/ported/textures/gui/healthicon.png");
        assert_eq!(
            fs::read(resources_root.path().join(&path)).unwrap(),
            b"health atlas"
        );
    }
}
