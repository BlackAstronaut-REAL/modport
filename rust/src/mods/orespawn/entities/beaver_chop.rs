//! Beaver: the original periodically scans for nearby wood, walks to it, fells the whole connected
//! tree, heals itself and plays the chainsaw sound. Adds that as a goal on the converted Beaver.

use anyhow::Result;
use std::fs;
use std::path::Path;

pub fn write(output_root: &Path, package: &str, has_beaver_source: bool) -> Result<usize> {
    if !has_beaver_source { return Ok(0) }
    let dir = output_root.join("src/main/java").join(package.replace('.', "/")).join("entity");
    let beaver = dir.join("ConvertedBeaver.java");
    let Ok(source) = fs::read_to_string(&beaver) else { return Ok(0) };
    if source.contains("BeaverChopGoal") { return Ok(0) }
    let marker = "this.goalSelector.addGoal(0, new net.minecraft.world.entity.ai.goal.FloatGoal(this));";
    if !source.contains(marker) { return Ok(0) }
    fs::write(&beaver, source.replacen(marker, &format!("{marker}\n        this.goalSelector.addGoal(3, new BeaverChopGoal(this));"), 1))?;
    let java = format!(r#"package {package}.entity;

import net.minecraft.core.BlockPos;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.sounds.SoundEvent;
import net.minecraft.sounds.SoundSource;
import net.minecraft.tags.BlockTags;
import net.minecraft.world.entity.ai.goal.Goal;
import net.minecraft.world.entity.Mob;
import net.minecraft.world.level.GameRules;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.state.BlockState;

/** Finds the closest wood within 10 blocks, walks to it and fells the connected tree. */
public class BeaverChopGoal extends Goal {{
    private static final SoundEvent CHAINSAW = SoundEvent.createVariableRangeEvent(ResourceLocation.parse("orespawn:chainsaw"));
    private final Mob mob;
    private BlockPos target;

    public BeaverChopGoal(Mob mob) {{
        this.mob = mob;
    }}

    private static boolean isWood(BlockState state) {{
        if (state.is(BlockTags.LOGS) || state.is(BlockTags.FENCES) || state.is(BlockTags.FENCE_GATES) || state.is(BlockTags.ALL_SIGNS)) return true;
        String path = BuiltInRegistries.BLOCK.getKey(state.getBlock()).getPath();
        return path.contains("skytreelog") || path.contains("duplicatortreelog");
    }}

    @Override
    public boolean canUse() {{
        var random = this.mob.getRandom();
        boolean hurt = random.nextInt(30) == 0 && this.mob.getHealth() < this.mob.getMaxHealth();
        if (!(hurt || random.nextInt(350) == 1)) return false;
        BlockPos origin = this.mob.blockPosition().above();
        int best = Integer.MAX_VALUE;
        BlockPos found = null;
        for (int dx = -10; dx <= 10; dx++) for (int dy = -2; dy <= 2; dy++) for (int dz = -10; dz <= 10; dz++) {{
            int d = dx * dx + dy * dy + dz * dz;
            if (d >= best) continue;
            BlockPos pos = origin.offset(dx, dy, dz);
            if (isWood(this.mob.level().getBlockState(pos))) {{ best = d; found = pos; }}
        }}
        this.target = found;
        return found != null;
    }}

    @Override
    public boolean canContinueToUse() {{
        return this.target != null && !this.mob.getNavigation().isDone() && this.mob.distanceToSqr(this.target.getCenter()) > 12.0D;
    }}

    @Override
    public void start() {{
        this.mob.getNavigation().moveTo(this.target.getX() + 0.5D, this.target.getY(), this.target.getZ() + 0.5D, 1.0D);
    }}

    @Override
    public void stop() {{
        if (this.target != null && this.mob.distanceToSqr(this.target.getCenter()) <= 12.0D + 4.0D) fell();
        this.target = null;
    }}

    private void fell() {{
        var level = this.mob.level();
        if (level.isClientSide) return;
        if (level.getGameRules().getBoolean(GameRules.RULE_MOBGRIEFING) && isWood(level.getBlockState(this.target))) {{
            java.util.ArrayDeque<BlockPos> queue = new java.util.ArrayDeque<>();
            java.util.HashSet<BlockPos> seen = new java.util.HashSet<>();
            queue.add(this.target);
            seen.add(this.target);
            int broken = 0;
            while (!queue.isEmpty() && broken < 200) {{
                BlockPos pos = queue.poll();
                if (!isWood(level.getBlockState(pos))) continue;
                level.destroyBlock(pos, true, this.mob);
                broken++;
                for (BlockPos n : BlockPos.betweenClosed(pos.offset(-1, -1, -1), pos.offset(1, 1, 1))) {{
                    BlockPos next = n.immutable();
                    if (seen.add(next)) queue.add(next);
                }}
            }}
        }}
        this.mob.heal(1.0F);
        level.playSound(null, this.mob.getX(), this.mob.getY(), this.mob.getZ(), CHAINSAW, SoundSource.NEUTRAL, 1.0F, level.random.nextFloat() * 0.2F + 0.9F);
    }}
}}
"#);
    fs::write(dir.join("BeaverChopGoal.java"), java)?;
    Ok(1)
}
