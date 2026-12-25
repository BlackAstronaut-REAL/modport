//! OreSpawn Firefly: gives the mob a dim glow by carrying a `minecraft:light` block along with it.

use anyhow::Result;
use std::fs;
use std::path::Path;

const CODE: &str = r#"
    private net.minecraft.core.BlockPos glowPos;

    @Override
    public void aiStep() {
        super.aiStep();
        if (this.level().isClientSide) return;
        net.minecraft.core.BlockPos pos = this.blockPosition();
        if (pos.equals(this.glowPos)) return;
        this.clearGlow();
        if (this.level().getBlockState(pos).isAir()) {
            this.level().setBlock(pos, net.minecraft.world.level.block.Blocks.LIGHT.defaultBlockState().setValue(net.minecraft.world.level.block.LightBlock.LEVEL, 7), 2);
            this.glowPos = pos;
        }
    }

    private void clearGlow() {
        if (this.glowPos != null && this.level().getBlockState(this.glowPos).is(net.minecraft.world.level.block.Blocks.LIGHT)) {
            this.level().setBlock(this.glowPos, net.minecraft.world.level.block.Blocks.AIR.defaultBlockState(), 2);
        }
        this.glowPos = null;
    }

    @Override
    public void remove(net.minecraft.world.entity.Entity.RemovalReason reason) {
        if (!this.level().isClientSide) this.clearGlow();
        super.remove(reason);
    }
"#;

pub fn write(output_root: &Path, package: &str, mod_id: &str) -> Result<usize> {
    if !(mod_id.eq_ignore_ascii_case("orespawn") || package.to_ascii_lowercase().contains("orespawn")) { return Ok(0); }
    let path = output_root.join("src/main/java").join(package.replace('.', "/")).join("entity/ConvertedFirefly.java");
    let Ok(mut java) = fs::read_to_string(&path) else { return Ok(0) };
    if java.contains("glowPos") { return Ok(0); }
    let Some(close) = java.rfind('}') else { return Ok(0) };
    java.insert_str(close, CODE);
    fs::write(&path, java)?;
    Ok(1)
}
