//! The Enchanted Golden Apple Cow shimmers like an enchanted item. The 1.21 cow renderer has no glint layer of its
//! own, so one is added to the generated renderer registration.

use anyhow::Result;
use std::fs;
use std::path::Path;

const LAYER: &str = r#" {
            {
                this.addLayer(new net.minecraft.client.renderer.entity.layers.RenderLayer<ConvertedEnchantedCow, net.minecraft.client.model.CowModel<ConvertedEnchantedCow>>(this) {
                    @Override
                    public void render(com.mojang.blaze3d.vertex.PoseStack pose, net.minecraft.client.renderer.MultiBufferSource buffer, int light, ConvertedEnchantedCow entity, float limbSwing, float limbSwingAmount, float partialTick, float ageInTicks, float netHeadYaw, float headPitch) {
                        this.getParentModel().renderToBuffer(pose, buffer.getBuffer(net.minecraft.client.renderer.RenderType.armorEntityGlint()), light, net.minecraft.client.renderer.texture.OverlayTexture.NO_OVERLAY, -1);
                    }
                });
            }
"#;

pub fn write(output_root: &Path, package: &str) -> Result<bool> {
    let path = output_root.join("src/main/java").join(package.replace('.', "/")).join("client/ModEntityRenderers.java");
    let Ok(mut java) = fs::read_to_string(&path) else { return Ok(false) };
    if java.contains("armorEntityGlint()), light") { return Ok(false); }
    let Some(start) = java.find("ModEntities.ENTITY_ENCHANTED_GOLDEN_APPLE_COW.get()") else { return Ok(false) };
    // The renderer is an anonymous MobRenderer subclass: its body opens at the first "{" after the constructor call.
    let Some(call) = java[start..].find("0.5F) {") else { return Ok(false) };
    let at = start + call + "0.5F)".len();
    java.replace_range(at..at + 2, LAYER.trim_end_matches('\n'));
    fs::write(&path, java)?;
    Ok(true)
}
