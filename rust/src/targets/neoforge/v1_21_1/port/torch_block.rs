//! Generic torch support: legacy `BlockTorch` subclasses become a single `LegacyTorchBlock` that can stand on a
//! block or hang on a wall (a `facing` state instead of vanilla's separate wall block), with the particles named in
//! the source's `randomDisplayTick`.

use regex::Regex;

/// Particle names passed to `World.spawnParticle` inside the legacy `randomDisplayTick`, in order, de-duplicated.
pub(super) fn torch_particle_names(source_text: &str) -> Vec<String> {
    let Some(start) = source_text.find("func_149734_b").or_else(|| source_text.find("randomDisplayTick")) else { return Vec::new() };
    let body = &source_text[start..];
    let end = body.find("\n   }\n").unwrap_or(body.len());
    let pattern = crate::parsing::regex_cache::cached_regex(r#"(?:func_72869_a|spawnParticle)\(\s*"([A-Za-z]+)""#).unwrap();
    let mut names: Vec<String> = Vec::new();
    for capture in pattern.captures_iter(&body[..end]) {
        let name = capture[1].to_owned();
        if !names.contains(&name) { names.push(name); }
    }
    if names.is_empty() { names.push("flame".to_owned()); }
    names
}

pub(super) fn torch_factory(package: &str, properties: &str, particles: &[String]) -> String {
    let list = particles.iter().map(|name| format!("\"{name}\"")).collect::<Vec<_>>().join(", ");
    format!("new {package}.block.LegacyTorchBlock({properties}, {list})")
}

pub(super) fn legacy_torch_block_java(package: &str) -> String {
    r#"package {package}.block;

import net.minecraft.core.BlockPos;
import net.minecraft.core.Direction;
import net.minecraft.core.particles.DustParticleOptions;
import net.minecraft.core.particles.ParticleOptions;
import net.minecraft.core.particles.ParticleTypes;
import net.minecraft.util.RandomSource;
import net.minecraft.world.item.context.BlockPlaceContext;
import net.minecraft.world.level.BlockGetter;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.LevelAccessor;
import net.minecraft.world.level.LevelReader;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.state.BlockBehaviour;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.block.state.StateDefinition;
import net.minecraft.world.level.block.state.properties.DirectionProperty;
import net.minecraft.world.phys.shapes.CollisionContext;
import net.minecraft.world.phys.shapes.VoxelShape;

import java.util.Map;

/** A legacy BlockTorch: stands on a block (facing=up) or hangs on a wall (facing=the side it points out of). */
public class LegacyTorchBlock extends Block {
    public static final DirectionProperty FACING = DirectionProperty.create("facing", direction -> direction != Direction.DOWN);
    private static final VoxelShape STANDING = Block.box(6.0D, 0.0D, 6.0D, 10.0D, 10.0D, 10.0D);
    private static final Map<Direction, VoxelShape> WALL = Map.of(
        Direction.NORTH, Block.box(5.5D, 3.0D, 11.0D, 10.5D, 13.0D, 16.0D),
        Direction.SOUTH, Block.box(5.5D, 3.0D, 0.0D, 10.5D, 13.0D, 5.0D),
        Direction.WEST, Block.box(11.0D, 3.0D, 5.5D, 16.0D, 13.0D, 10.5D),
        Direction.EAST, Block.box(0.0D, 3.0D, 5.5D, 5.0D, 13.0D, 10.5D));

    private final String[] particles;

    public LegacyTorchBlock(BlockBehaviour.Properties properties, String... particles) {
        super(properties);
        this.particles = particles;
        this.registerDefaultState(this.stateDefinition.any().setValue(FACING, Direction.UP));
    }

    @Override
    protected void createBlockStateDefinition(StateDefinition.Builder<Block, BlockState> builder) {
        builder.add(FACING);
    }

    @Override
    protected VoxelShape getShape(BlockState state, BlockGetter level, BlockPos pos, CollisionContext context) {
        Direction facing = state.getValue(FACING);
        return facing == Direction.UP ? STANDING : WALL.get(facing);
    }

    @Override
    protected boolean canSurvive(BlockState state, LevelReader level, BlockPos pos) {
        Direction facing = state.getValue(FACING);
        BlockPos support = pos.relative(facing.getOpposite());
        return level.getBlockState(support).isFaceSturdy(level, support, facing);
    }

    @Override
    public BlockState getStateForPlacement(BlockPlaceContext context) {
        BlockState clicked = this.defaultBlockState().setValue(FACING, context.getClickedFace() == Direction.DOWN ? Direction.UP : context.getClickedFace());
        if (context.getClickedFace() != Direction.DOWN && clicked.canSurvive(context.getLevel(), context.getClickedPos())) return clicked;
        for (Direction direction : context.getNearestLookingDirections()) {
            if (direction == Direction.UP) continue;
            Direction facing = direction == Direction.DOWN ? Direction.UP : direction.getOpposite();
            BlockState state = this.defaultBlockState().setValue(FACING, facing);
            if (state.canSurvive(context.getLevel(), context.getClickedPos())) return state;
        }
        return null;
    }

    @Override
    protected BlockState updateShape(BlockState state, Direction direction, BlockState neighbor, LevelAccessor level, BlockPos pos, BlockPos neighborPos) {
        return direction == state.getValue(FACING).getOpposite() && !state.canSurvive(level, pos) ? net.minecraft.world.level.block.Blocks.AIR.defaultBlockState() : state;
    }

    private static ParticleOptions particle(String name) {
        return switch (name) {
            case "smoke" -> ParticleTypes.SMOKE;
            case "largesmoke" -> ParticleTypes.LARGE_SMOKE;
            case "reddust" -> DustParticleOptions.REDSTONE;
            case "explode", "largeexplode" -> ParticleTypes.POOF;
            case "fireworksSpark" -> ParticleTypes.FIREWORK;
            case "crit", "magicCrit" -> ParticleTypes.CRIT;
            case "portal" -> ParticleTypes.PORTAL;
            case "heart" -> ParticleTypes.HEART;
            case "happyVillager" -> ParticleTypes.HAPPY_VILLAGER;
            case "witchMagic" -> ParticleTypes.WITCH;
            case "enchantmenttable" -> ParticleTypes.ENCHANT;
            case "note" -> ParticleTypes.NOTE;
            case "lava" -> ParticleTypes.LAVA;
            default -> ParticleTypes.FLAME;
        };
    }

    @Override
    public void animateTick(BlockState state, Level level, BlockPos pos, RandomSource random) {
        Direction facing = state.getValue(FACING);
        double x = pos.getX() + 0.5D;
        double y = pos.getY() + 0.7D;
        double z = pos.getZ() + 0.5D;
        if (facing != Direction.UP) {
            Direction away = facing.getOpposite();
            x += 0.27D * away.getStepX();
            y += 0.22D;
            z += 0.27D * away.getStepZ();
        }
        for (String name : particles) {
            double spread = name.equals("fireworksSpark") ? 0.05D : 0.0D;
            level.addParticle(particle(name), x, y, z, (random.nextDouble() - 0.5D) * spread, (random.nextDouble() - 0.5D) * spread, (random.nextDouble() - 0.5D) * spread);
        }
    }
}
"#.replace("{package}", package)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_particles_from_random_display_tick() {
        let source = "   public void func_149734_b(World w) {\n      w.func_72869_a(\"smoke\", 1, 2, 3, 0, 0, 0);\n      w.func_72869_a(\"flame\", 1, 2, 3, 0, 0, 0);\n      w.func_72869_a(\"smoke\", 1, 2, 3, 0, 0, 0);\n   }\n   public void other() { w.func_72869_a(\"heart\", 1); }\n";
        assert_eq!(torch_particle_names(source), vec!["smoke".to_owned(), "flame".to_owned()]);
    }
}
