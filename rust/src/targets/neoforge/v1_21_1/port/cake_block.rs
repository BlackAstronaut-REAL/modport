//! Generic cake-style blocks: a legacy block whose bounding box shrinks by `(1 + slice * 2) / 16` per bite is
//! ported as one `LegacyCakeBlock` (six slices). The matching item places it, and the block has no item of its own.
//! Eating food slices and repairing held tools (the legacy "eat" handler editing the held item's damage) both come
//! from the source text.

use regex::Regex;
use serde_json::Value;

use super::records::{BlockRecord, ItemRecord};

pub(super) fn is_cake_source(source_text: &str, superclass: &str) -> bool {
    if superclass.rsplit(['.', '/']).next() == Some("BlockCake") { return true; }
    crate::parsing::regex_cache::cached_regex(r"\(\s*1\s*\+\s*\w+\s*\*\s*2\s*\)\s*/\s*16").unwrap().is_match(source_text)
        && crate::parsing::regex_cache::cached_regex(r"func_149727_a|func_149699_a").unwrap().is_match(source_text)
}

fn stem(id: &str, suffix: &str) -> String {
    id.strip_suffix(suffix).unwrap_or(id).to_owned()
}

/// Item that places this block: same id stem (`x_pizzablock` / `x_pizzaitem`) and a placement routine in its source.
fn matching_item<'a>(block: &BlockRecord, items: &'a [ItemRecord]) -> Option<&'a ItemRecord> {
    let block_stem = stem(&block.id, "block");
    items.iter().find(|item| {
        let item_stem = stem(&item.id, "item");
        item_stem == block_stem && (item.source_text.contains("func_147465_d") || item.source_text.contains("func_77648_a"))
    })
}

/// Marks cake blocks with the item that places them and the behaviour found in their source.
pub(super) fn link_cake_blocks(blocks: &mut [BlockRecord], items: &[ItemRecord]) {
    let food = crate::parsing::regex_cache::cached_regex(r"func_75122_a\(\s*(\d+)\s*,\s*([0-9.]+)F?\s*\)").unwrap();
    let repairs = crate::parsing::regex_cache::cached_regex(r"func_77964_b|setItemDamage").unwrap();
    for block in blocks.iter_mut().filter(|block| block.shape == "cake") {
        let item_id = matching_item(block, items).map(|item| item.id.clone());
        let mut nutrition = 0;
        let mut saturation = 0.0;
        if let Some(capture) = food.captures(&block.source_text) {
            nutrition = capture[1].parse().unwrap_or(0);
            saturation = capture[2].parse().unwrap_or(0.0);
        }
        let repair = nutrition == 0 && repairs.is_match(&block.source_text);
        block.properties.insert("custom_drop_empty".to_owned(), Value::Bool(true));
        block.properties.insert("cake_nutrition".to_owned(), Value::from(nutrition));
        block.properties.insert("cake_saturation".to_owned(), Value::from(saturation));
        block.properties.insert("cake_repairs".to_owned(), Value::Bool(repair));
        if let Some(item_id) = item_id {
            block.properties.insert("cake_item".to_owned(), Value::String(item_id));
        }
    }
}

/// Registry id of the item that places the block, when the block has no block item of its own.
pub(super) fn placing_item_id(block: &BlockRecord) -> Option<&str> {
    if block.shape != "cake" { return None; }
    block.properties.get("cake_item").and_then(Value::as_str)
}

/// Texture prefix of the legacy per-face textures (`pizza` for `pizza_top.png`), from the `@icon` hint or the id.
pub(super) fn texture_prefix(block: &BlockRecord) -> String {
    if let Some(index) = block.source_text.find("// @icon:") {
        let hint = block.source_text[index + 9..].lines().next().unwrap_or("").trim();
        let hint = hint.rsplit(':').next().unwrap_or(hint);
        if !hint.is_empty() { return hint.to_owned(); }
    }
    stem(&block.id, "block")
}

pub(super) fn cake_factory(package: &str, mod_id: &str, properties: &str, block: &BlockRecord) -> String {
    let nutrition = block.properties.get("cake_nutrition").and_then(Value::as_i64).unwrap_or(0);
    let saturation = block.properties.get("cake_saturation").and_then(Value::as_f64).unwrap_or(0.0);
    let repairs = block.properties.get("cake_repairs").and_then(Value::as_bool).unwrap_or(false);
    let item = placing_item_id(block).unwrap_or(&block.id);
    format!("new {package}.block.LegacyCakeBlock({properties}, {nutrition}, {saturation:?}F, {repairs}, \"{mod_id}\", \"{item}\")")
}

pub(super) fn legacy_cake_block_java(package: &str) -> String {
    r#"package {package}.block;

import net.minecraft.core.BlockPos;
import net.minecraft.core.Direction;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.InteractionResult;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.level.BlockGetter;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.LevelAccessor;
import net.minecraft.world.level.LevelReader;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.state.BlockBehaviour;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.block.state.StateDefinition;
import net.minecraft.world.level.block.state.properties.IntegerProperty;
import net.minecraft.world.phys.BlockHitResult;
import net.minecraft.world.phys.shapes.CollisionContext;
import net.minecraft.world.phys.shapes.VoxelShape;

/** A legacy six-slice cake: edible (food slices) or a repair kit (each slice mends the held damaged item). */
public class LegacyCakeBlock extends Block {
    public static final IntegerProperty BITES = IntegerProperty.create("bites", 0, 5);
    private final int nutrition;
    private final float saturation;
    private final boolean repairs;
    private final ResourceLocation pickItem;

    public LegacyCakeBlock(BlockBehaviour.Properties properties, int nutrition, float saturation, boolean repairs, String modId, String pickItem) {
        super(properties);
        this.nutrition = nutrition;
        this.saturation = saturation;
        this.repairs = repairs;
        this.pickItem = ResourceLocation.fromNamespaceAndPath(modId, pickItem);
        this.registerDefaultState(this.stateDefinition.any().setValue(BITES, 0));
    }

    @Override
    protected void createBlockStateDefinition(StateDefinition.Builder<Block, BlockState> builder) {
        builder.add(BITES);
    }

    @Override
    protected VoxelShape getShape(BlockState state, BlockGetter level, BlockPos pos, CollisionContext context) {
        return Block.box(1 + state.getValue(BITES) * 2, 0.0D, 1.0D, 15.0D, 4.0D, 15.0D);
    }

    @Override
    public ItemStack getCloneItemStack(LevelReader level, BlockPos pos, BlockState state) {
        return new ItemStack(BuiltInRegistries.ITEM.get(this.pickItem));
    }

    @Override
    protected boolean canSurvive(BlockState state, LevelReader level, BlockPos pos) {
        return level.getBlockState(pos.below()).isSolid();
    }

    @Override
    protected BlockState updateShape(BlockState state, Direction direction, BlockState neighbor, LevelAccessor level, BlockPos pos, BlockPos neighborPos) {
        return direction == Direction.DOWN && !state.canSurvive(level, pos) ? net.minecraft.world.level.block.Blocks.AIR.defaultBlockState() : state;
    }

    @Override
    protected InteractionResult useWithoutItem(BlockState state, Level level, BlockPos pos, Player player, BlockHitResult hit) {
        if (this.repairs) {
            ItemStack held = player.getMainHandItem();
            if (held.getCount() != 1 || !held.isDamageableItem() || held.getDamageValue() <= 0) return InteractionResult.PASS;
            if (!level.isClientSide) {
                int step = Math.max(1, held.getMaxDamage() / 6);
                held.setDamageValue(Math.max(0, held.getDamageValue() - step));
                this.takeSlice(state, level, pos);
            }
            return InteractionResult.sidedSuccess(level.isClientSide);
        }
        if (this.nutrition <= 0 || !player.canEat(false)) return InteractionResult.PASS;
        if (!level.isClientSide) {
            player.getFoodData().eat(this.nutrition, this.saturation);
            this.takeSlice(state, level, pos);
        }
        return InteractionResult.sidedSuccess(level.isClientSide);
    }

    private void takeSlice(BlockState state, Level level, BlockPos pos) {
        int bites = state.getValue(BITES) + 1;
        if (bites >= 6) {
            level.removeBlock(pos, false);
        } else {
            level.setBlock(pos, state.setValue(BITES, bites), 3);
        }
    }
}
"#.replace("{package}", package)
}
