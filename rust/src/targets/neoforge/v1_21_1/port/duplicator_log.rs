//! Port of a legacy "duplicator tree" log: a randomly ticking block that grows a trunk, an apple-leaf crown, then
//! copies nearby blocks into free spots around the trunk (`Trees.DuplicatorTree` in the original).

pub(super) fn is_duplicator_source(source_text: &str) -> bool {
    source_text.contains("DuplicatorTree(")
}

pub(super) fn factory(package: &str, properties: &str, block_id: &str) -> String {
    let leaves = block_id.replace("duplicatorlog", "appleleaves");
    format!("new {package}.block.DuplicatorLogBlock({properties}, \"{leaves}\")")
}

pub(super) fn java(package: &str) -> String {
    r#"package {package}.block;

import net.minecraft.core.BlockPos;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.util.RandomSource;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.Blocks;
import net.minecraft.world.level.block.state.BlockBehaviour;
import net.minecraft.world.level.block.state.BlockState;

/** Randomly ticking log that grows a tree and then duplicates blocks around its trunk. */
public class DuplicatorLogBlock extends Block {
    private final ResourceLocation leavesId;

    public DuplicatorLogBlock(BlockBehaviour.Properties properties, String leavesPath) {
        super(properties);
        this.leavesId = ResourceLocation.fromNamespaceAndPath({package}.NeoForgeMod.MOD_ID, leavesPath);
    }

    @Override
    protected boolean isRandomlyTicking(BlockState state) {
        return true;
    }

    private static boolean soil(Block block) {
        return block == Blocks.GRASS_BLOCK || block == Blocks.DIRT || block == Blocks.FARMLAND;
    }

    private static Block at(ServerLevel level, int x, int y, int z) {
        return level.getBlockState(new BlockPos(x, y, z)).getBlock();
    }

    private static void put(ServerLevel level, int x, int y, int z, BlockState state) {
        level.setBlock(new BlockPos(x, y, z), state, 2);
    }

    @Override
    protected void randomTick(BlockState state, ServerLevel level, BlockPos pos, RandomSource random) {
        int x = pos.getX(), y = pos.getY(), z = pos.getZ();
        int realY;
        if (soil(at(level, x, y - 1, z))) realY = y - 1;
        else if (soil(at(level, x, y - 2, z))) realY = y - 2;
        else if (soil(at(level, x, y - 3, z))) realY = y - 3;
        else return;
        Block leaves = BuiltInRegistries.BLOCK.get(this.leavesId);
        BlockState trunk = this.defaultBlockState();
        BlockState crown = leaves.defaultBlockState();
        for (int step = 1; step <= 3; step++) {
            if (at(level, x, realY + step, z) != this) { put(level, x, realY + step, z, trunk); return; }
        }
        if (at(level, x, realY + 4, z) != leaves) { put(level, x, realY + 4, z, crown); return; }
        for (int i = -1; i <= 1; i++) {
            for (int j = -1; j <= 1; j++) {
                if ((i != 0 || j != 0) && at(level, x + i, realY + 3, z + j) != leaves) {
                    put(level, x + i, realY + 3, z + j, crown);
                    return;
                }
            }
        }
        Block copied = Blocks.AIR;
        for (int tries = 0; tries < 20 && (copied == Blocks.AIR || copied == this); tries++) {
            int dx = random.nextInt(5) - 2;
            int dz = random.nextInt(5) - 2;
            BlockState source = level.getBlockState(new BlockPos(x + dx, realY + 1, z + dz));
            copied = source.getBlock();
            if (copied != Blocks.AIR && copied != this) {
                for (int k = 0; k < 20; k++) {
                    int tx = random.nextInt(5) - 2;
                    int tz = random.nextInt(5) - 2;
                    if (at(level, x + tx, realY + 1, z + tz) == Blocks.AIR) {
                        put(level, x + tx, realY + 1, z + tz, source);
                        return;
                    }
                }
            }
        }
    }
}
"#.replace("{package}", package)
}
