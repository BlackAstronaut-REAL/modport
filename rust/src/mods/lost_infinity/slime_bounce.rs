//! Deviant Slime / Magma Cube / Slime Strider families. The originals switch gravity off in the constructor and
//! then drive everything from `onLivingUpdate`: a periodic upward push, their own per-tick gravity, and a hitbox
//! that pulses with `setSize(scl, scl)`. The generic port only kept the constructor values (a permanently
//! floating mob with its largest hitbox), so this re-applies that per-tick behaviour.

use anyhow::Result;
use std::{fs, path::Path};

struct Bouncer {
    class: &'static str,
    /// Java expression for the bounce period in ticks (`mut` is the mutation stage).
    period: &'static str,
    /// Java expression for the vertical impulse, or empty for no periodic bounce.
    push: &'static str,
    /// Java expression for the downward pull per tick (1.12 motionY -= x), or empty to keep vanilla gravity.
    gravity: &'static str,
    /// Java expression for the pulsing scale `scl`.
    scale: &'static str,
    width: &'static str,
    height: &'static str,
}

const BOUNCERS: &[Bouncer] = &[
    Bouncer { class: "ConvertedEntityDeviantSlime", period: "40 - 8 * mut", push: "1.0D + 0.2D * mut",
        gravity: "0.08D + 0.03D * mut", scale: "2.5F + Mth.sin(this.tickCount * (0.1F + 0.1F * mut))", width: "scl", height: "scl" },
    Bouncer { class: "ConvertedEntityDeviantMagmacube", period: "40 - 8 * mut", push: "1.0D + 0.2D * mut",
        gravity: "0.08D + 0.03D * mut", scale: "2.5F + Mth.sin(this.tickCount * (0.1F + 0.1F * mut))", width: "scl", height: "scl" },
    Bouncer { class: "ConvertedEntityTitanMagmacube", period: "30", push: "2.0D",
        gravity: "0.25D", scale: "4.5F + Mth.sin(this.tickCount * 0.1F)", width: "scl", height: "scl" },
    Bouncer { class: "ConvertedEntityDeviantSlimeStrider", period: "", push: "",
        gravity: "", scale: "1.8F + 0.5F * Mth.sin(this.tickCount * 0.05F)", width: "1.1F + scl", height: "0.2F + scl" },
    Bouncer { class: "ConvertedEntitySlimeStrider", period: "", push: "",
        gravity: "", scale: "1.8F + 0.5F * Mth.sin(this.tickCount * 0.05F)", width: "1.1F + scl", height: "0.2F + scl" },
];

pub fn write(output_root: &Path, package: &str, _mod_id: &str) -> Result<usize> {
    let base = output_root.join("src/main/java").join(package.replace('.', "/")).join("entity");
    let mut patched = 0usize;
    for bouncer in BOUNCERS {
        let path = base.join(format!("{}.java", bouncer.class));
        let Ok(source) = fs::read_to_string(&path) else { continue };
        if source.contains("legacyPulseScale") { continue; }
        let Some(end) = source.rfind('}') else { continue };
        let mutation = if source.contains("getLegacyMutation()") { "this.getLegacyMutation()" } else { "0" };
        let mut members = String::new();
        members.push_str(&format!(r#"
    private float legacyPulseScale() {{
        int mut = {mutation};
        float scl = {scale};
        return scl;
    }}

    @Override
    public net.minecraft.world.entity.EntityDimensions getDimensions(net.minecraft.world.entity.Pose pose) {{
        int mut = {mutation};
        float scl = legacyPulseScale();
        return net.minecraft.world.entity.EntityDimensions.scalable({width}, {height});
    }}
"#, mutation = mutation, scale = bouncer.scale, width = bouncer.width, height = bouncer.height));
        if !bouncer.gravity.is_empty() {
            members.push_str(&format!(r#"
    @Override
    protected double getDefaultGravity() {{
        int mut = {mutation};
        return {gravity};
    }}
"#, mutation = mutation, gravity = bouncer.gravity));
        }
        let mut tick = format!(r#"        int legacyMut = {mutation};
        float legacyScl = legacyPulseScale();
        if (Math.abs(legacyScl - this.legacyLastPulse) > 0.02F) {{
            this.legacyLastPulse = legacyScl;
            this.refreshDimensions();
        }}
"#, mutation = mutation);
        if !bouncer.period.is_empty() {
            tick.push_str(&format!(r#"        if (!this.level().isClientSide() && this.tickCount % Math.max(1, {period}) == 0) {{
            this.push(0.0D, {push}, 0.0D);
            this.hasImpulse = true;
        }}
"#, period = bouncer.period.replace("mut", "legacyMut"), push = bouncer.push.replace("mut", "legacyMut")));
        }
        members.push_str("\n    private float legacyLastPulse = -1.0F;\n");
        let mut source = source;
        if let Some(at) = source.find("super.aiStep();\n") {
            let insert_at = at + "super.aiStep();\n".len();
            source.insert_str(insert_at, &tick);
        } else {
            members.push_str(&format!("\n    @Override\n    public void aiStep() {{\n        super.aiStep();\n{tick}    }}\n"));
        }
        let end = source.rfind('}').unwrap_or(end);
        let mut patched_source = source[..end].to_owned();
        patched_source.push_str(&members);
        patched_source.push_str("}\n");
        // The original disables vanilla gravity and applies its own in onLivingUpdate; restore normal gravity handling.
        patched_source = patched_source.replace("        this.setNoGravity(true);\n", "");
        fs::write(&path, patched_source)?;
        patched += 1;
    }
    Ok(patched)
}
