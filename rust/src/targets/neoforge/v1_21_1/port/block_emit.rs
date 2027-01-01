//! NeoForge 1.21.1 block and block-entity Java emitters.
//!
//! Source block discovery and normalized block records remain in the parent
//! port pipeline; this module owns target registration and implementation Java.

use super::*;

pub(super) fn generate_block_entities_java(package: &str, block_entities: &[&NativeBlockEntityPlan]) -> String {
    let mut body = format!(r#"package {package}.registry;

import {package}.NeoForgeMod;
import {package}.blockentity.*;
import net.minecraft.core.registries.Registries;
import net.minecraft.world.level.block.entity.BlockEntityType;
import net.neoforged.bus.api.IEventBus;
import net.neoforged.neoforge.registries.DeferredHolder;
import net.neoforged.neoforge.registries.DeferredRegister;

public final class ModBlockEntities {{
    public static final DeferredRegister<BlockEntityType<?>> BLOCK_ENTITY_TYPES =
        DeferredRegister.create(Registries.BLOCK_ENTITY_TYPE, NeoForgeMod.MOD_ID);
"#);
    for entity in block_entities {
        let field = java_field_name(&entity.registry_name, "BLOCK_ENTITY");
        let block_fields = entity.associated_blocks.iter()
            .map(|block| format!("ModBlocks.{}.get()", java_field_name(block, "BLOCK")))
            .collect::<Vec<_>>().join(",\n            ");
        body.push_str(&format!(
            r#"    public static final DeferredHolder<BlockEntityType<?>, BlockEntityType<{class_name}>> {field} =
        BLOCK_ENTITY_TYPES.register("{id}", () -> BlockEntityType.Builder.of(
            (pos, state) -> new {class_name}(ModBlockEntities.{field}.get(), pos, state),
            {block_fields}
        ).build(null));
"#,
            class_name = entity.generated_class,
            id = entity.registry_name
        ));
    }
    body.push_str(r#"
    private ModBlockEntities() {}

    public static void register(IEventBus modEventBus) {
        BLOCK_ENTITY_TYPES.register(modEventBus);
    }
}
"#);
    body
}

pub(super) fn generate_block_entity_java(package: &str, mod_id: &str, entity: &NativeBlockEntityPlan) -> String {
    let mut state_field_declarations = String::new();
    let mut state_field_save = String::new();
    let mut state_field_load = String::new();
    for field in &entity.state_fields {
        let java_field = format!("legacy_{}", field.name);
        let nbt_key = serde_json::to_string(&field.nbt_key)
            .unwrap_or_else(|_| "\"legacy_state\"".to_owned());
        let (put, get) = match field.kind.as_str() {
            "boolean" => ("putBoolean", "getBoolean"),
            "long" => ("putLong", "getLong"),
            "float" => ("putFloat", "getFloat"),
            "double" => ("putDouble", "getDouble"),
            "String" => ("putString", "getString"),
            _ => ("putInt", "getInt"),
        };
        state_field_declarations.push_str(&format!(
            "    private {} {} = {};\n",
            field.kind, java_field, field.default_value
        ));
        if field.kind == "String" {
            state_field_save.push_str(&format!(
                "        tag.{put}({nbt_key}, this.{java_field} == null ? \"\" : this.{java_field});\n",
            ));
        } else {
            state_field_save.push_str(&format!(
                "        tag.{put}({nbt_key}, this.{java_field});\n",
            ));
        }
        state_field_load.push_str(&format!(
            "        if (tag.contains({nbt_key})) this.{java_field} = tag.{get}({nbt_key});\n",
        ));
    }
    let grid_sync = entity.integer_grid_sync.as_ref();
    let factory_menu_class = entity.gui.as_ref().map(generated_gui_menu_class).unwrap_or_default();
    let grid_implements = if grid_sync.is_some() { ", ModMenus.IntegerGridState" } else { "" };
    let grid_field_declaration = grid_sync.map(|sync| format!(
        "    private final int[] guiData = new int[{}];\n", sync.data_count
    )).unwrap_or_default();
    let grid_constructor_init = if grid_sync.is_some() {
        "        this.shuffleIntegerGrid();\n".to_owned()
    } else { String::new() };
    let grid_save = grid_sync.map(|_| "        tag.putIntArray(\"GuiData\", this.guiData);\n".to_owned()).unwrap_or_default();
    let grid_load = grid_sync.map(|sync| {
        let progress_field = entity.state_fields.iter()
            .find(|field| field.name == sync.progress_field_name)
            .map(|field| format!("        this.legacy_{} = this.guiData[{}];\n", field.name, sync.progress_field))
            .unwrap_or_default();
        format!(
            "        int[] savedGuiData = tag.getIntArray(\"GuiData\");\n        System.arraycopy(savedGuiData, 0, this.guiData, 0, Math.min(savedGuiData.length, this.guiData.length));\n{progress_field}"
        )
    }).unwrap_or_default();
    let grid_methods = grid_sync.map(|sync| {
        let progress_set = entity.state_fields.iter()
            .find(|field| field.name == sync.progress_field_name)
            .map(|field| format!("        if (index == {}) this.legacy_{} = value;\n", sync.progress_field, field.name))
            .unwrap_or_default();
        let progress_mirror = entity.state_fields.iter()
            .find(|field| field.name == sync.progress_field_name)
            .map(|field| format!("        this.legacy_{} = this.guiData[{}];\n", field.name, sync.progress_field))
            .unwrap_or_default();
        format!(
            r#"
    @Override
    public int get(int index) {{
        return index >= 0 && index < this.guiData.length ? this.guiData[index] : 0;
    }}

    @Override
    public void set(int index, int value) {{
        if (index < 0 || index >= this.guiData.length) return;
        this.guiData[index] = value;
{progress_set}        this.setChanged();
    }}

    @Override
    public int getCount() {{
        return this.guiData.length;
    }}

    @Override
    public boolean clickGridCell(int index) {{
        if (index < 0 || index >= {board_size}) return false;
        int currentShape = this.guiData[{board_start} + index];
        if (currentShape > 0 && currentShape < {positive_shape_max}) return false;
        int piece = this.guiData[{active_piece_field}];
        if (piece <= 0) return false;
        this.guiData[{board_start} + index] = piece;
        this.guiData[{active_piece_field}] = this.guiData[{next_piece_field}];
        this.guiData[{next_piece_field}] = java.util.concurrent.ThreadLocalRandom.current().nextInt({piece_min}, {piece_max});
        this.checkIntegerGridMatches();
        this.setChanged();
        return true;
    }}

    private void shuffleIntegerGrid() {{
        int weight;
        do {{
            weight = 0;
            for (int index = 0; index < {board_size}; index++) {{
                int shapeId = java.util.concurrent.ThreadLocalRandom.current().nextInt({board_min}, {board_max});
                this.guiData[{board_start} + index] = shapeId;
                weight += shapeId > 0 && shapeId < {positive_shape_max} ? 1 : -1;
            }}
        }} while (weight != {target_weight});
        this.guiData[{active_piece_field}] = java.util.concurrent.ThreadLocalRandom.current().nextInt({piece_min}, {piece_max});
        this.guiData[{next_piece_field}] = java.util.concurrent.ThreadLocalRandom.current().nextInt({piece_min}, {piece_max});
        this.guiData[{progress_field}] = 0;
{progress_mirror}    }}

    private void checkIntegerGridMatches() {{
        for (int row = 0; row < {rows} - 1; row++) {{
            for (int column = 0; column < {columns} - 1; column++) {{
                int index = row * {columns} + column;
                int current = this.guiData[{board_start} + index];
                int next = this.guiData[{board_start} + index + 1];
                int below = this.guiData[{board_start} + index + {columns}];
                int belowNext = this.guiData[{board_start} + index + {columns} + 1];
                if (current != 0 && current == next && current == below && current == belowNext) {{
                    int nextProgress = this.guiData[{progress_field}] + 1;
                    this.shuffleIntegerGrid();
                    this.guiData[{progress_field}] = nextProgress;
{progress_mirror}                    return;
                }}
            }}
        }}
        boolean allPlayable = true;
        for (int index = 0; index < {board_size}; index++) {{
            int shapeId = this.guiData[{board_start} + index];
            if (shapeId <= 0 || shapeId >= {positive_shape_max}) {{
                allPlayable = false;
                break;
            }}
        }}
        if (allPlayable) this.shuffleIntegerGrid();
    }}
"#,
            progress_set = progress_set,
            board_size = sync.board_rows * sync.board_columns,
            board_start = sync.board_field_start,
            positive_shape_max = sync.positive_shape_max_exclusive,
            active_piece_field = sync.next_piece_fields[0],
            next_piece_field = sync.next_piece_fields[1],
            piece_min = sync.random_piece_min,
            piece_max = sync.random_piece_max_exclusive,
            board_min = sync.random_board_min,
            board_max = sync.random_board_max_exclusive,
            target_weight = sync.target_board_weight,
            progress_field = sync.progress_field,
            progress_mirror = progress_mirror,
            rows = sync.board_rows,
            columns = sync.board_columns,
        )
    }).unwrap_or_default();
    let grid_completion_tick = grid_sync.and_then(|sync| sync.completion.as_ref().map(|completion| (sync, completion))).map(|(sync, completion)| {
        let accepted_first = completion.accepted_input_item_ids.iter()
            .map(|id| format!("inputA.is(ModItems.{}.get())", java_field_name(id, "ITEM")))
            .collect::<Vec<_>>().join(" || ");
        let accepted_second = completion.accepted_input_item_ids.iter()
            .map(|id| format!("inputB.is(ModItems.{}.get())", java_field_name(id, "ITEM")))
            .collect::<Vec<_>>().join(" || ");
        let output_field = java_field_name(&completion.output_item_id, "ITEM");
        let progress_mirror = entity.state_fields.iter()
            .find(|field| field.name == sync.progress_field_name)
            .map(|field| format!("                    this.legacy_{} = 0;\n", field.name))
            .unwrap_or_default();
        format!(
            r#"
            if (this.guiData[{progress_field}] >= {progress_goal}) {{
                ItemStack inputA = this.guiInventory.getItem({input_a_slot});
                ItemStack inputB = this.guiInventory.getItem({input_b_slot});
                ItemStack output = this.guiInventory.getItem({output_slot});
                boolean validInputs = ({accepted_first}) && ({accepted_second});
                boolean outputHasRoom = output.isEmpty()
                    || (output.is(ModItems.{output_field}.get()) && output.getCount() < output.getMaxStackSize());
                if (validInputs && outputHasRoom) {{
                    inputA.shrink(1);
                    inputB.shrink(1);
                    this.guiInventory.setItem({input_a_slot}, inputA.isEmpty() ? ItemStack.EMPTY : inputA);
                    this.guiInventory.setItem({input_b_slot}, inputB.isEmpty() ? ItemStack.EMPTY : inputB);
                    if (output.isEmpty()) this.guiInventory.setItem({output_slot}, new ItemStack(ModItems.{output_field}.get()));
                    else {{
                        output.grow(1);
                        this.guiInventory.setItem({output_slot}, output);
                    }}
                    this.guiData[{progress_field}] = 0;
{progress_mirror}                    this.setChanged();
                }}
            }}
"#,
            progress_field = sync.progress_field,
            progress_goal = completion.progress_goal,
            input_a_slot = completion.input_slots[0],
            input_b_slot = completion.input_slots[1],
            output_slot = completion.output_slot,
            accepted_first = accepted_first,
            accepted_second = accepted_second,
            output_field = output_field,
            progress_mirror = progress_mirror,
        )
    }).unwrap_or_default();
    let create_menu_call = if grid_sync.is_some() {
        format!("return new ModMenus.{menu_class}(containerId, playerInventory, this.guiInventory, access, this);", menu_class = factory_menu_class)
    } else {
        format!("return new ModMenus.{menu_class}(containerId, playerInventory, this.guiInventory, access);", menu_class = factory_menu_class)
    };
    if entity.gui.is_none() {
        return format!(r#"package {package}.blockentity;

import net.minecraft.core.BlockPos;
import net.minecraft.core.HolderLookup;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.world.level.block.entity.BlockEntity;
import net.minecraft.world.level.block.entity.BlockEntityType;
import net.minecraft.world.level.block.state.BlockState;

public final class {class_name} extends BlockEntity {{
{state_field_declarations}
    public {class_name}(BlockEntityType<?> type, BlockPos pos, BlockState state) {{
        super(type, pos, state);
{grid_constructor_init}    }}

    @Override
    protected void saveAdditional(CompoundTag tag, HolderLookup.Provider registries) {{
        super.saveAdditional(tag, registries);
{state_field_save}    }}

    @Override
    protected void loadAdditional(CompoundTag tag, HolderLookup.Provider registries) {{
        super.loadAdditional(tag, registries);
{state_field_load}    }}
}}
"#, class_name = entity.generated_class);
    }
    let gui = entity.gui.as_ref().expect("GUI checked above");
    let menu_class = generated_gui_menu_class(gui);
    let slot_count = generated_gui_slot_count(gui);
    let sequence_enabled = crate::conversion::blocks::gui::has_selection_sequence_buttons(gui);
    let sequence_implements = if sequence_enabled { ", ModSequenceMenuTarget" } else { "" };
    let sequence_fields = if sequence_enabled {
        r#"    private final int[] guiSequence = new int[9];
    private int guiSequenceSize = 0;
"#.to_owned()
    } else { String::new() };
    let sequence_save = if sequence_enabled {
        r#"        tag.putIntArray("GuiSequence", this.guiSequence);
        tag.putInt("GuiSequenceSize", this.guiSequenceSize);
"#.to_owned()
    } else { String::new() };
    let sequence_load = if sequence_enabled {
        r#"        java.util.Arrays.fill(this.guiSequence, 0);
        int[] savedSequence = tag.getIntArray("GuiSequence");
        System.arraycopy(savedSequence, 0, this.guiSequence, 0, Math.min(savedSequence.length, this.guiSequence.length));
        this.guiSequenceSize = Math.max(0, Math.min(tag.getInt("GuiSequenceSize"), this.guiSequence.length));
"#.to_owned()
    } else { String::new() };
    let sequence_methods = if sequence_enabled {
        r#"
    @Override
    public void addSequenceValue(int value) {
        if (value < 0 || value > 2 || this.guiSequenceSize >= this.guiSequence.length) return;
        this.guiSequence[this.guiSequenceSize++] = value;
        this.setChanged();
    }

    @Override
    public void resetSequence() {
        java.util.Arrays.fill(this.guiSequence, 0);
        this.guiSequenceSize = 0;
        this.setChanged();
    }
"#.to_owned()
    } else { String::new() };
    let sequence_tick = if sequence_enabled {
        r#"
            if (ModMachineRecipes.tickSequence("{machine_id}", this.guiInventory, this.guiSequence, this.guiSequenceSize)) {
                java.util.Arrays.fill(this.guiSequence, 0);
                this.guiSequenceSize = 0;
                this.setChanged();
            }
"#.replace("{machine_id}", &gui.key)
    } else { String::new() };
    format!(r#"package {package}.blockentity;

import {package}.registry.ModMenus;
import {package}.registry.ModMachineRecipes;
import {package}.registry.ModItems;
import net.minecraft.core.BlockPos;
import net.minecraft.core.HolderLookup;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.network.chat.Component;
import net.minecraft.world.MenuProvider;
import net.minecraft.world.SimpleContainer;
import net.minecraft.world.entity.player.Inventory;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.inventory.AbstractContainerMenu;
import net.minecraft.world.inventory.ContainerData;
import net.minecraft.world.inventory.ContainerLevelAccess;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.level.block.entity.BlockEntity;
import net.minecraft.world.level.block.entity.BlockEntityType;
import net.minecraft.world.level.block.state.BlockState;

public final class {class_name} extends BlockEntity implements MenuProvider{sequence_implements}{grid_implements} {{
{state_field_declarations}{grid_field_declaration}
    private final SimpleContainer guiInventory = new SimpleContainer({slot_count}) {{
        @Override
        public void setChanged() {{
            super.setChanged();
            {class_name}.this.setChanged();
        }}
    }};
{sequence_fields}
    private final int[] machineState = new int[4];

    public {class_name}(BlockEntityType<?> type, BlockPos pos, BlockState state) {{
        super(type, pos, state);
{grid_constructor_init}    }}

    @Override
    public Component getDisplayName() {{
        return Component.translatable("container.{mod_id}.{key}");
    }}

    @Override
    public AbstractContainerMenu createMenu(int containerId, Inventory playerInventory, Player player) {{
        ContainerLevelAccess access = this.level == null
            ? ContainerLevelAccess.NULL
            : ContainerLevelAccess.create(this.level, this.worldPosition);
        {create_menu_call}
    }}

    @Override
    protected void saveAdditional(CompoundTag tag, HolderLookup.Provider registries) {{
        super.saveAdditional(tag, registries);
        tag.put("GuiInventory", this.guiInventory.createTag(registries));
        tag.putIntArray("MachineState", this.machineState);
{state_field_save}{grid_save}{sequence_save}
    }}

    @Override
    protected void loadAdditional(CompoundTag tag, HolderLookup.Provider registries) {{
        super.loadAdditional(tag, registries);
        this.guiInventory.fromTag(tag.getList("GuiInventory", 10), registries);
        int[] savedMachineState = tag.getIntArray("MachineState");
        System.arraycopy(savedMachineState, 0, this.machineState, 0, Math.min(savedMachineState.length, this.machineState.length));
{state_field_load}{grid_load}{sequence_load}
    }}

{sequence_methods}{grid_methods}
    public void serverTick() {{
        if (this.level != null && !this.level.isClientSide()) {{
{sequence_tick}{grid_completion_tick}
            if (ModMachineRecipes.tick("{machine_id}", this.guiInventory, this.machineState)) this.setChanged();
        }}
    }}
}}
"#, class_name = entity.generated_class, key = gui.key, machine_id = gui.key,
       sequence_implements = sequence_implements, sequence_fields = sequence_fields,
       sequence_save = sequence_save, sequence_load = sequence_load,
       sequence_methods = sequence_methods, sequence_tick = sequence_tick,
        state_field_declarations = state_field_declarations,
        state_field_save = state_field_save, state_field_load = state_field_load,
        grid_implements = grid_implements, grid_field_declaration = grid_field_declaration,
        grid_constructor_init = grid_constructor_init, grid_save = grid_save,
        grid_load = grid_load, grid_methods = grid_methods,
        grid_completion_tick = grid_completion_tick,
        create_menu_call = create_menu_call)
}


pub(super) fn generate_blocks_java(
    package: &str,
    mod_id: &str,
    blocks: &[BlockRecord],
    block_entities: &[NativeBlockEntityPlan],
    tool_charge_systems: &[crate::conversion::items::tool_charges::NativeToolChargePlan],
) -> String {
    let starforge_replenishment_ore_fields = tool_charge_systems.iter()
        .filter(|plan| plan.depleted_ore_registry_name.is_some())
        .flat_map(|plan| plan.replenishment_ore_registry_names.iter())
        .map(|ore| java_field_name(ore, "BLOCK"))
        .collect::<BTreeSet<_>>();
    let has_starforge_depleted_ore = tool_charge_systems.iter().any(|plan| {
        plan.depleted_ore_registry_name.as_ref().is_some_and(|depleted| {
            blocks.iter().any(|block| normalized_id(&block.id) == normalized_id(depleted))
        }) && !plan.replenishment_ore_registry_names.is_empty()
    });
    let depleted_ore_ids = tool_charge_systems.iter()
        .filter_map(|plan| plan.depleted_ore_registry_name.as_deref())
        .map(normalized_id)
        .collect::<BTreeSet<_>>();
    let starforge_random_tick_imports = if has_starforge_depleted_ore {
        "import net.minecraft.server.level.ServerLevel;\nimport net.minecraft.util.RandomSource;\n"
    } else {
        ""
    };
    let starforge_depleted_class = if has_starforge_depleted_ore && !starforge_replenishment_ore_fields.is_empty() {
        let ore_fields = starforge_replenishment_ore_fields.iter()
            .map(|field| format!("ModBlocks.{field}.get()"))
            .collect::<Vec<_>>()
            .join(", ");
        format!(r#"    public static final class StarforgeDepletedOreBlock extends Block {{
        public StarforgeDepletedOreBlock(BlockBehaviour.Properties properties) {{
            super(properties.randomTicks());
        }}

        @Override
        public void randomTick(BlockState state, ServerLevel level, BlockPos pos, RandomSource random) {{
            Block[] ores = new Block[] {{ {ore_fields} }};
            if (ores.length == 0) return;
            level.setBlock(pos, ores[random.nextInt(ores.length)].defaultBlockState(), 3);
        }}
    }}

"#, ore_fields=ore_fields)
    } else {
        String::new()
    };
    let gravity_imports = if blocks.iter().any(|block| block.properties.get("has_gravity").and_then(Value::as_bool).unwrap_or(false)) {
        "import net.minecraft.util.ColorRGBA;\nimport net.minecraft.world.level.block.ColoredFallingBlock;\n"
    } else {
        ""
    };
    let integer_state_imports = if blocks.iter().any(|block| block.shape == "integer_property") {
        "import net.minecraft.world.level.block.state.properties.IntegerProperty;\n"
    } else {
        ""
    };

    let mut body = format!(r#"package {package}.registry;

import {package}.NeoForgeMod;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Direction;
import net.minecraft.world.level.BlockGetter;
import net.minecraft.world.item.context.BlockPlaceContext;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.InteractionResult;
import net.minecraft.world.ItemInteractionResult;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.entity.player.Player;
import net.minecraft.server.level.ServerPlayer;
{starforge_random_tick_imports}
import net.minecraft.world.MenuProvider;
import net.minecraft.world.level.Level;
import net.minecraft.world.phys.BlockHitResult;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.Blocks;
import net.minecraft.world.level.block.CropBlock;
import net.minecraft.world.level.block.EntityBlock;
import net.minecraft.world.level.block.FenceBlock;
import net.minecraft.world.level.block.RotatedPillarBlock;
import net.minecraft.world.level.block.SlabBlock;
import net.minecraft.world.level.block.StairBlock;
import net.minecraft.world.level.block.WallBlock;
import net.minecraft.world.level.block.SoundType;
import net.minecraft.world.level.block.entity.BlockEntity;
import net.minecraft.world.level.block.entity.BlockEntityTicker;
import net.minecraft.world.level.block.entity.BlockEntityType;
import net.minecraft.world.level.block.state.BlockBehaviour;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.block.state.StateDefinition;
import net.minecraft.world.level.block.state.properties.BlockStateProperties;
import net.minecraft.world.level.block.state.properties.BooleanProperty;
import net.minecraft.world.level.block.state.properties.DirectionProperty;
import net.neoforged.bus.api.IEventBus;
import net.neoforged.neoforge.registries.DeferredBlock;
import net.neoforged.neoforge.registries.DeferredRegister;

{gravity_imports}
{integer_state_imports}
public final class ModBlocks {{
    public static final DeferredRegister.Blocks BLOCKS = DeferredRegister.createBlocks(NeoForgeMod.MOD_ID);
"#);
    for block in blocks {
        let field = java_field_name(&block.id, "BLOCK");
        let hardness = block.properties.get("hardness").and_then(Value::as_f64).unwrap_or(1.0).clamp(-1.0, 3600000.0);
        let resistance = block.properties.get("resistance").and_then(Value::as_f64).unwrap_or(1.0).clamp(0.0, 3600000.0);
        let friction = block.properties.get("friction").and_then(Value::as_f64).map(|value| value.clamp(0.0, 1.0));
        let speed_factor = block.properties.get("speed_factor").and_then(Value::as_f64).map(|value| value.clamp(0.0, 100.0));
        let jump_factor = block.properties.get("jump_factor").and_then(Value::as_f64).map(|value| value.clamp(0.0, 100.0));
        let light = block.properties.get("light_level").and_then(Value::as_f64).unwrap_or(0.0).clamp(0.0, 15.0) as u32;
        let requires_tool = block.properties.get("requires_correct_tool").and_then(Value::as_bool).unwrap_or(false);
        let is_starforge_depleted_block = depleted_ore_ids.contains(&normalized_id(&block.id))
            && has_starforge_depleted_ore;
        let random_ticks = block.properties.get("random_ticks").and_then(Value::as_bool).unwrap_or(false)
            || is_starforge_depleted_block;
        let leaves = block.properties.get("leaves").and_then(Value::as_bool).unwrap_or(false);
        let light_opacity = block.properties.get("light_opacity").and_then(Value::as_i64)
            .map(|value| value.clamp(0, 15)).or(leaves.then_some(1));
        let sound = block.properties.get("step_sound").and_then(Value::as_str)
            .map(java_block_sound_type).unwrap_or(if leaves { "GRASS" } else { "STONE" });

        let has_gravity = block.properties.get("has_gravity").and_then(Value::as_bool).unwrap_or(false);
        // A cross-rendered block that is not a plant keeps its collision (e.g. Crystal Energy).
        let non_solid_model = matches!(block.shape.as_str(), "cross" | "crop" | "torch")
            && !block.properties.get("solid_cross").and_then(Value::as_bool).unwrap_or(false);
        let no_collision = block.properties.get("no_collision").and_then(Value::as_bool)
            .unwrap_or(block.plant_like || non_solid_model);
        // Cross/crop models are alpha-cutout planes: they must not be treated
        // as an occluding full cube, even when the class name is generic.
        // Light opacity remains independent and is emitted by getLightBlock.
        let no_occlusion = leaves || block.properties.get("no_occlusion").and_then(Value::as_bool)
            .unwrap_or(block.plant_like || non_solid_model);
        let mut anonymous_methods = String::new();
        if let Some(value) = light_opacity {
            anonymous_methods.push_str(&format!(r#"
        @Override
        protected int getLightBlock(BlockState state, BlockGetter level, BlockPos pos) {{
            return {value};
        }}
"#));
        }
        // A see-through block that hides the faces it shares with its own kind (glass, laser fields), as
        // shouldSideBeRendered did; without this every neighbouring block shows its inner faces through the next.
        // Blocks recovered from a blockstate alone have no class to read the hook from; a see-through full cube is
        // practically always glass-like, so it culls against its own kind too.
        let blockstate_only_clear_cube = block.class_name == "ResourceBlockstateFallback" && no_occlusion && block.shape == "cube";
        if blockstate_only_clear_cube || block.properties.get("cull_same_neighbor").and_then(Value::as_bool).unwrap_or(false) {
            anonymous_methods.push_str(r#"
        @Override
        protected boolean skipRendering(BlockState state, BlockState adjacent, net.minecraft.core.Direction direction) {
            return adjacent.is(this) || super.skipRendering(state, adjacent, direction);
        }
"#);
        }
        if let Some(boxed) = block.properties.get("shape_box").and_then(Value::as_array)
            .filter(|values| values.len() == 6)
        {
            let n: Vec<f64> = boxed.iter().filter_map(Value::as_f64).collect();
            if n.len() == 6 {
                let shape = format!(
                    "net.minecraft.world.level.block.Block.box({:.4}, {:.4}, {:.4}, {:.4}, {:.4}, {:.4})",
                    n[0] * 16.0, n[1] * 16.0, n[2] * 16.0, n[3] * 16.0, n[4] * 16.0, n[5] * 16.0
                );
                anonymous_methods.push_str(&format!(r#"
        private static final net.minecraft.world.phys.shapes.VoxelShape LEGACY_SHAPE = {shape};

        @Override
        protected net.minecraft.world.phys.shapes.VoxelShape getShape(BlockState state, BlockGetter level, BlockPos pos, net.minecraft.world.phys.shapes.CollisionContext context) {{
            return LEGACY_SHAPE;
        }}
"#));
                if !no_collision {
                    anonymous_methods.push_str(r#"
        @Override
        protected net.minecraft.world.phys.shapes.VoxelShape getCollisionShape(BlockState state, BlockGetter level, BlockPos pos, net.minecraft.world.phys.shapes.CollisionContext context) {
            return LEGACY_SHAPE;
        }
"#);
                }
            }
        }
        if block.shape == "crop" {
            // Legacy crops are also scattered on grass by world generation and pass the plant check there.
            anonymous_methods.push_str(r#"
        @Override
        protected boolean mayPlaceOn(BlockState state, BlockGetter level, BlockPos pos) {
            return state.is(net.minecraft.tags.BlockTags.DIRT) || state.is(Blocks.FARMLAND);
        }
"#);
        }
        if let (Some(spawn), false) = (block.properties.get("random_spawn"), block.shape == "crop") {
            let entity = spawn.get("entity").and_then(Value::as_str).unwrap_or("");
            let min = spawn.get("min").and_then(Value::as_u64).unwrap_or(1);
            let max = spawn.get("max").and_then(Value::as_u64).unwrap_or(min).max(min);
            let rain_guard = if spawn.get("no_rain").and_then(Value::as_bool).unwrap_or(false) { "            if (level.isRainingAt(pos.above())) return;\n" } else { "" };
            let air_guard = if spawn.get("needs_air_above").and_then(Value::as_bool).unwrap_or(false) { "            if (!level.getBlockState(pos.above()).isAir()) return;\n" } else { "" };
            anonymous_methods.push_str(&format!(r#"
        @Override
        protected void randomTick(BlockState state, net.minecraft.server.level.ServerLevel level, BlockPos pos, net.minecraft.util.RandomSource random) {{
            super.randomTick(state, level, pos, random);
{rain_guard}{air_guard}            net.minecraft.world.entity.EntityType<?> type = net.minecraft.core.registries.BuiltInRegistries.ENTITY_TYPE
                .getOptional(net.minecraft.resources.ResourceLocation.fromNamespaceAndPath("{mod_id}", "{entity}")).orElse(null);
            if (type == null) return;
            int count = {min} + random.nextInt({span});
            for (int i = 0; i < count; i++) {{
                net.minecraft.world.entity.Entity spawned = type.create(level);
                if (spawned == null) return;
                spawned.moveTo(pos.getX() + 0.5D, pos.getY() + 1.01D, pos.getZ() + 0.5D, random.nextFloat() * 360.0F, 0.0F);
                if (spawned instanceof net.minecraft.world.entity.Mob mob) {{
                    mob.finalizeSpawn(level, level.getCurrentDifficultyAt(pos), net.minecraft.world.entity.MobSpawnType.NATURAL, null);
                }}
                level.addFreshEntity(spawned);
            }}
        }}
"#, span = max - min + 1));
        }
        if block.properties.get("reed_like").and_then(Value::as_bool).unwrap_or(false) {
            // BlockReed: stays upright on soil or on its own stalk, and the whole column drops when the base goes.
            let siblings = blocks.iter()
                .filter(|other| other.class_name == block.class_name)
                .map(|other| format!("\"{}\"", other.id))
                .collect::<Vec<_>>()
                .join(", ");
            anonymous_methods.push_str(&format!(r#"
        private static final java.util.Set<String> STALK_IDS = java.util.Set.of({siblings});

        @Override
        protected boolean canSurvive(BlockState state, net.minecraft.world.level.LevelReader level, BlockPos pos) {{
            BlockState below = level.getBlockState(pos.below());
            if (STALK_IDS.contains(net.minecraft.core.registries.BuiltInRegistries.BLOCK.getKey(below.getBlock()).getPath())) return true;
            return below.is(net.minecraft.tags.BlockTags.DIRT) || below.is(net.minecraft.tags.BlockTags.SAND) || below.is(Blocks.FARMLAND);
        }}

        @Override
        protected BlockState updateShape(BlockState state, net.minecraft.core.Direction direction, BlockState neighborState, net.minecraft.world.level.LevelAccessor level, BlockPos pos, BlockPos neighborPos) {{
            if (!state.canSurvive(level, pos)) level.scheduleTick(pos, this, 1);
            return super.updateShape(state, direction, neighborState, level, pos, neighborPos);
        }}

        @Override
        protected void tick(BlockState state, net.minecraft.server.level.ServerLevel level, BlockPos pos, net.minecraft.util.RandomSource random) {{
            if (!state.canSurvive(level, pos)) level.destroyBlock(pos, true);
        }}
"#));
        }
        let light_opacity_override = if anonymous_methods.is_empty() { String::new() } else { format!(" {{{anonymous_methods}    }}") };
        let mut properties = if block.shape == "torch" {
            "BlockBehaviour.Properties.of().instabreak().sound(SoundType.WOOD).pushReaction(net.minecraft.world.level.material.PushReaction.DESTROY)".to_owned()
        } else {
            format!("BlockBehaviour.Properties.of().strength({hardness}F, {resistance}F)")
        };
        if let Some(friction) = friction { properties.push_str(&format!(".friction({friction}F)")); }
        if let Some(speed_factor) = speed_factor { properties.push_str(&format!(".speedFactor({speed_factor}F)")); }
        if let Some(jump_factor) = jump_factor { properties.push_str(&format!(".jumpFactor({jump_factor}F)")); }
        if light > 0 { properties.push_str(&format!(".lightLevel(state -> {light})")); }
        if requires_tool { properties.push_str(".requiresCorrectToolForDrops()"); }
        if random_ticks { properties.push_str(".randomTicks()"); }
        if no_collision { properties.push_str(".noCollission()"); }
        if no_occlusion { properties.push_str(".noOcclusion()"); }
        if leaves {
            // Leaves let light and sight through like the vanilla ones: no occluding shape, no spawning, no suffocation.
            properties.push_str(".isValidSpawn((state, level, pos, type) -> false).isSuffocating((state, level, pos) -> false).isViewBlocking((state, level, pos) -> false)");
        }
        if block.properties.get("ignited_by_lava").and_then(Value::as_bool).unwrap_or(false) {
            properties.push_str(".ignitedByLava()");
        }
        if block.properties.get("replaceable").and_then(Value::as_bool).unwrap_or(false) {
            properties.push_str(".replaceable()");
        }
        if block.properties.get("is_air").and_then(Value::as_bool).unwrap_or(false) {
            properties.push_str(".air()");
        }
        if block.properties.get("force_solid_on").and_then(Value::as_bool).unwrap_or(false) {
            properties.push_str(".forceSolidOn()");
        }
        if block.properties.get("force_solid_off").and_then(Value::as_bool).unwrap_or(false) {
            properties.push_str(".forceSolidOff()");
        }
        if block.properties.get("no_terrain_particles").and_then(Value::as_bool).unwrap_or(false) {
            properties.push_str(".noTerrainParticles()");
        }
        if block.properties.get("dynamic_shape").and_then(Value::as_bool).unwrap_or(false) {
            properties.push_str(".dynamicShape()");
        }
        if block.properties.get("liquid").and_then(Value::as_bool).unwrap_or(false) {
            properties.push_str(".liquid()");
        }
        if block.properties.get("no_loot_table").and_then(Value::as_bool).unwrap_or(false) {
            properties.push_str(".noLootTable()");
        }
        for (key, method) in [
            ("emissive_rendering", "emissiveRendering"),
            ("is_suffocating", "isSuffocating"),
            ("is_view_blocking", "isViewBlocking"),
            ("is_redstone_conductor", "isRedstoneConductor"),
            ("has_post_process", "hasPostProcess"),
        ] {
            if let Some(value) = block.properties.get(key).and_then(Value::as_bool) {
                properties.push_str(&format!(".{method}((state, level, pos) -> {value})"));
            }
        }
        if let Some(value) = block.properties.get("is_valid_spawn").and_then(Value::as_bool) {
            properties.push_str(&format!(".isValidSpawn((state, level, pos, entityType) -> {value})"));
        }
        if let Some(value) = block.properties.get("map_color").and_then(Value::as_str) {
            let value = value.trim();
            let enum_type = value.split('.').rev().nth(1);
            let enum_value = value.rsplit('.').next().unwrap_or(value);
            if !enum_value.is_empty()
                && enum_value.chars().all(|ch| ch.is_ascii_uppercase() || ch == '_')
            {
                let target_type = match enum_type {
                    Some("DyeColor") => Some("net.minecraft.world.item.DyeColor"),
                    Some("MapColor") | None => Some("net.minecraft.world.level.material.MapColor"),
                    _ => None,
                };
                if let Some(target_type) = target_type {
                    properties.push_str(&format!(".mapColor({target_type}.{enum_value})"));
                }
            }
        }
        if let Some(value) = block.properties.get("push_reaction").and_then(Value::as_str)
            .filter(|value| !value.is_empty() && value.chars().all(|ch| ch.is_ascii_uppercase() || ch == '_'))
        {
            properties.push_str(&format!(".pushReaction(net.minecraft.world.level.material.PushReaction.{value})"));
        }
        if let Some(value) = block.properties.get("instrument").and_then(Value::as_str)
            .filter(|value| !value.is_empty() && value.chars().all(|ch| ch.is_ascii_uppercase() || ch == '_'))
        {
            properties.push_str(&format!(".instrument(net.minecraft.world.level.block.state.properties.NoteBlockInstrument.{value})"));
        }
        if let Some(value) = block.properties.get("offset_type").and_then(Value::as_str)
            .filter(|value| matches!(*value, "NONE" | "XZ" | "XYZ"))
        {
            properties.push_str(&format!(".offsetType(BlockBehaviour.OffsetType.{value})"));
        }
        properties.push_str(&format!(".sound(SoundType.{sound})"));

        let entity = block_entities.iter()
            .find(|candidate| candidate.associated_blocks.iter().any(|id| id == &block.id));
        let is_facing_block = matches!(block.shape.as_str(), "directional" | "horizontal_directional" | "active")
            || block.shape == "integer_property";
        let facing_class = if entity.is_some() {
            generated_entity_block_class(&block.id)
        } else {
            generated_facing_block_class(&block.id)
        };
        let block_class = if let Some(entity) = entity {
            generated_entity_block_class(&block.id)
        } else {
            facing_class.clone()
        };
        let facing_members = if block.shape == "integer_property" {
            integer_property_block_members(block)
        } else if is_facing_block {
            facing_block_members(&block.shape)
        } else {
            String::new()
        };
        let block_parent = if has_gravity {
            "ColoredFallingBlock"
        } else {
            match block.shape.as_str() {
                "slab" => "SlabBlock",
                "stairs" => "StairBlock",
                "pillar" => "RotatedPillarBlock",
                "fence" => "FenceBlock",
                "wall" => "WallBlock",
                "crop" => "CropBlock",
                _ => "Block",
            }
        };
        let constructor_super = if has_gravity {
            "super(new ColorRGBA(0xFFFFFFFF), properties);"
        } else {
            match block.shape.as_str() {
                "stairs" => "super(Blocks.STONE_STAIRS.defaultBlockState(), properties);",
                _ => "super(properties);",
            }
        };
        let block_constructor = if block.shape == "integer_property" {
            integer_property_block_constructor(&block_class, block)
        } else if is_facing_block {
            facing_block_constructor(&block_class, &block.shape)
        } else {
            format!("        public {block_class}(BlockBehaviour.Properties properties) {{ {constructor_super} }}")
        };
        let block_factory = if is_starforge_depleted_block {
            format!("new StarforgeDepletedOreBlock({properties}){light_opacity_override}")
        } else if has_gravity {
            format!("new ColoredFallingBlock(new ColorRGBA(0xFFFFFFFF), {properties}){light_opacity_override}")
        } else {
            match block.shape.as_str() {
                "slab" => format!("new SlabBlock({properties}){light_opacity_override}"),
                "stairs" => format!("new StairBlock(Blocks.STONE_STAIRS.defaultBlockState(), {properties}){light_opacity_override}"),
                "pillar" => format!("new RotatedPillarBlock({properties}){light_opacity_override}"),
                "fence" => format!("new FenceBlock({properties}){light_opacity_override}"),
                "wall" => format!("new WallBlock({properties}){light_opacity_override}"),
                "crop" => format!("new CropBlock({properties}){light_opacity_override}"),
                "duplicator_log" => super::duplicator_log::factory(package, &properties, &block.id),
                "cake" => super::cake_block::cake_factory(package, mod_id, &properties, block),
                "torch" => super::torch_block::torch_factory(package, &properties, &super::torch_block::torch_particle_names(&block.source_text)),
                _ => format!("new Block({properties}){light_opacity_override}"),
            }
        };
        if let Some(entity) = entity {
            let block_class = generated_entity_block_class(&block.id);
            let be_field = java_field_name(&entity.registry_name, "BLOCK_ENTITY");
            body.push_str(&format!(
                "    public static final DeferredBlock<Block> {field} = BLOCKS.register(\"{id}\", () -> new {block_class}({properties}));\n",
                id = block.id
            ));
            body.push_str(&format!(
                r#"    public static final class {block_class} extends {block_parent} implements EntityBlock {{
{block_constructor}
{facing_members}
{light_opacity_override}

        @Override
        public BlockEntity newBlockEntity(BlockPos pos, BlockState state) {{
            return new {entity_class}(ModBlockEntities.{be_field}.get(), pos, state);
        }}
"#,
                entity_class = format!("{package}.blockentity.{}", entity.generated_class),
                block_constructor = block_constructor,
                facing_members = facing_members,
                light_opacity_override = light_opacity_override
            ));
            if entity.gui.is_some() {
                let gui = entity.gui.as_ref().expect("GUI block entity plan");
                let activation_guard = if gui.requires_sneaking {
                    "            if (!player.isCrouching()) return InteractionResult.PASS;\n"
                } else if gui.requires_not_sneaking {
                    "            if (player.isCrouching()) return InteractionResult.PASS;\n"
                } else { "" };
                let item_activation_guard = if gui.requires_sneaking {
                    "            if (!player.isCrouching()) return ItemInteractionResult.PASS_TO_DEFAULT_BLOCK_INTERACTION;\n"
                } else if gui.requires_not_sneaking {
                    "            if (player.isCrouching()) return ItemInteractionResult.PASS_TO_DEFAULT_BLOCK_INTERACTION;\n"
                } else { "" };
                body.push_str(&format!(r#"
        @Override
        public <T extends BlockEntity> BlockEntityTicker<T> getTicker(Level level, BlockState state, BlockEntityType<T> type) {{
            if (level.isClientSide()) return null;
            return (tickerLevel, tickerPos, tickerState, blockEntity) -> (({entity_class}) blockEntity).serverTick();
        }}
"#, entity_class = format!("{package}.blockentity.{}", entity.generated_class)));
                body.push_str(&r#"
        @Override
        public InteractionResult useWithoutItem(BlockState state, Level level, BlockPos pos, Player player, BlockHitResult hit) {
{activation_guard}            if (!level.isClientSide() && player instanceof ServerPlayer serverPlayer
                    && level.getBlockEntity(pos) instanceof MenuProvider provider) {
                serverPlayer.openMenu(provider);
            }
            return InteractionResult.sidedSuccess(level.isClientSide);
        }

        @Override
        public ItemInteractionResult useItemOn(ItemStack stack, BlockState state, Level level, BlockPos pos, Player player, InteractionHand hand, BlockHitResult hit) {
{item_activation_guard}            if (!level.isClientSide() && player instanceof ServerPlayer serverPlayer
                    && level.getBlockEntity(pos) instanceof MenuProvider provider) {
                serverPlayer.openMenu(provider);
            }
            return ItemInteractionResult.sidedSuccess(level.isClientSide);
        }
"#.replace("{activation_guard}", activation_guard).replace("{item_activation_guard}", item_activation_guard));
            }
            body.push_str("    }\n");
        } else if is_facing_block {
            body.push_str(&format!(
                "    public static final DeferredBlock<Block> {field} = BLOCKS.register(\"{id}\", () -> new {facing_class}({properties}));\n",
                id = block.id,
                facing_class = facing_class
            ));
            body.push_str(&format!(
                r#"    public static final class {class_name} extends Block {{
{block_constructor}
{facing_members}
{light_opacity_override}
    }}
"#,
                class_name = facing_class,
                block_constructor = block_constructor,
                facing_members = facing_members,
                light_opacity_override = light_opacity_override
            ));
        } else {
            body.push_str(&format!(
                "    public static final DeferredBlock<Block> {field} = BLOCKS.register(\"{id}\", () -> {block_factory});\n",
                id = block.id
            ));
        }
        let namespaced_field = java_field_name(&format!("{mod_id}_{}", block.id), "BLOCK");
        if namespaced_field != field {
            body.push_str(&format!(
                "    public static final DeferredBlock<Block> {namespaced_field} = {field};\n"
            ));
        }
    }
    body.push_str(&starforge_depleted_class);
    body.push_str(r#"
    private ModBlocks() {}

    public static void register(IEventBus modEventBus) {
        BLOCKS.register(modEventBus);
    }
}
"#);
    body
}

pub(super) fn generated_gui_block_entity_class(block_id: &str) -> String {
    format!("ConvertedGuiBlockEntity{}", java_type_identifier(block_id))
}

pub(super) fn generated_block_entity_class(source_class: &str) -> String {
    let simple = source_class.rsplit('.').next().unwrap_or(source_class);
    format!("Converted{}", java_type_identifier(simple))
}

pub(super) fn generated_entity_block_class(block_id: &str) -> String {
    format!("EntityBlock{}", java_type_identifier(block_id))
}

pub(super) fn generated_facing_block_class(block_id: &str) -> String {
    format!("FacingBlock{}", java_type_identifier(block_id))
}

pub(super) fn integer_property_block_spec(block: &BlockRecord) -> (String, i32, i32) {
    let property = block.properties.get("native_state_property")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty()
            && value.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '_'))
        .unwrap_or("amount")
        .to_owned();
    let minimum = block.properties.get("native_state_min")
        .and_then(Value::as_i64).unwrap_or(0).clamp(0, i32::MAX as i64) as i32;
    let maximum = block.properties.get("native_state_max")
        .and_then(Value::as_i64).unwrap_or(15).clamp(minimum as i64, i32::MAX as i64) as i32;
    (property, minimum, maximum)
}

pub(super) fn integer_property_block_members(block: &BlockRecord) -> String {
    let (property, minimum, maximum) = integer_property_block_spec(block);
    let constant = property.to_ascii_uppercase();
    format!(r#"
        private static final IntegerProperty {constant} = IntegerProperty.create("{property}", {minimum}, {maximum});

        @Override
        protected void createBlockStateDefinition(StateDefinition.Builder<Block, BlockState> builder) {{
            builder.add({constant});
        }}
"#)
}

pub(super) fn integer_property_block_constructor(class_name: &str, block: &BlockRecord) -> String {
    let (property, minimum, _) = integer_property_block_spec(block);
    let constant = property.to_ascii_uppercase();
    format!(r#"        public {class_name}(BlockBehaviour.Properties properties) {{
            super(properties);
            this.registerDefaultState(this.stateDefinition.any().setValue({constant}, {minimum}));
        }}"#)
}

pub(super) fn facing_block_members(shape: &str) -> String {
    if shape == "active" {
        return r#"
        private static final BooleanProperty ACTIVE = BooleanProperty.create("active");

        @Override
        protected void createBlockStateDefinition(StateDefinition.Builder<Block, BlockState> builder) {
            builder.add(ACTIVE);
        }
"#.to_owned();
    }
    let property = if shape == "directional" {
        "BlockStateProperties.FACING"
    } else {
        "BlockStateProperties.HORIZONTAL_FACING"
    };
    let placement = if shape == "directional" {
        "context.getClickedFace()"
    } else {
        "context.getHorizontalDirection().getOpposite()"
    };
    format!(r#"
        private static final DirectionProperty FACING = {property};

        @Override
        protected void createBlockStateDefinition(StateDefinition.Builder<Block, BlockState> builder) {{
            builder.add(FACING);
        }}

        @Override
        public BlockState getStateForPlacement(BlockPlaceContext context) {{
            return this.defaultBlockState().setValue(FACING, {placement});
        }}
"#)
}

pub(super) fn facing_block_constructor(class_name: &str, shape: &str) -> String {
    if shape == "active" {
        return format!(r#"        public {class_name}(BlockBehaviour.Properties properties) {{
            super(properties);
            this.registerDefaultState(this.stateDefinition.any().setValue(ACTIVE, false));
        }}"#);
    }
    let default_direction = if shape == "directional" { "Direction.UP" } else { "Direction.NORTH" };
    format!(r#"        public {class_name}(BlockBehaviour.Properties properties) {{
            super(properties);
            this.registerDefaultState(this.stateDefinition.any().setValue(FACING, {default_direction}));
        }}"#)
}

pub(super) fn java_block_sound_type(value: &str) -> &'static str {
    match value.to_ascii_uppercase().as_str() {
        "WOOD" => "WOOD",
        "GLASS" => "GLASS",
        "GRAVEL" => "GRAVEL",
        "METAL" => "METAL",
        "GRASS" => "GRASS",
        "LEAVES" => "GRASS",
        "SAND" => "SAND",
        "SNOW" | "POWDER_SNOW" => "SNOW",
        "WOOL" => "WOOL",
        "LADDER" => "LADDER",
        "ANVIL" => "ANVIL",
        "SLIME" => "SLIME_BLOCK",
        "HONEY" => "HONEY_BLOCK",
        "NETHERRACK" => "NETHERRACK",
        "NETHER_BRICKS" => "NETHER_BRICKS",
        "BONE" => "BONE_BLOCK",
        "NETHERITE" => "NETHERITE_BLOCK",
        "BAMBOO" => "BAMBOO",
        "PLANT" => "CROP",
        "GROUND" | "ROOTED_DIRT" => "ROOTED_DIRT",
        "SCULK" => "SCULK",
        "CANDLE" => "CANDLE",
        "AMETHYST" => "AMETHYST",
        "COPPER" => "COPPER",
        "PISTON" => "STONE",
        _ => "STONE",
    }
}


/// Apply recovered legacy fire encouragement/flammability values to registered blocks
/// during common setup. Vanilla handles the resulting fire behavior after registration.
pub(super) fn generate_block_flammability_java(
    package: &str,
    blocks: &[BlockRecord],
) -> Option<String> {
    let registrations = blocks.iter().filter_map(|block| {
        let spread = block.properties.get("fire_spread_speed")
            .and_then(Value::as_u64).unwrap_or(0).min(300);
        let flammability = block.properties.get("flammability")
            .and_then(Value::as_u64).unwrap_or(0).min(300);
        (spread > 0 || flammability > 0).then(|| {
            let field = java_field_name(&block.id, "BLOCK");
            format!(
                "            fire.setFlammable(ModBlocks.{field}.get(), {spread}, {flammability});\n"
            )
        })
    }).collect::<String>();
    if registrations.is_empty() {
        return None;
    }

    Some(format!(r#"package {package}.registry;

import net.minecraft.world.level.block.Blocks;
import net.minecraft.world.level.block.FireBlock;
import net.neoforged.fml.event.lifecycle.FMLCommonSetupEvent;

public final class ModBlockFlammability {{
    private ModBlockFlammability() {{}}

    public static void setup(FMLCommonSetupEvent event) {{
        event.enqueueWork(() -> {{
            FireBlock fire = (FireBlock) Blocks.FIRE;
{registrations}        }});
    }}
}}
"#))
}
