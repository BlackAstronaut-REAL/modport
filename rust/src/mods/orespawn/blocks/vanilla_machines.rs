//! Legacy crafting tables and furnaces rebuilt on the vanilla machines.
//!
//! A 1.7.10 `BlockWorkbench` subclass is a crafting table with another skin, and OreSpawn's crystal
//! furnace is a furnace in two blocks (off and lit). Porting their containers slot by slot loses the
//! recipes, so the blocks are re-created from the vanilla crafting menu and furnace block entity, which
//! keep recipes, fuel, experience, the real GUI and its textures. The generic machine files generated
//! for the same blocks stay in place but are no longer referenced.

use std::{collections::BTreeMap, fs, path::Path};

use anyhow::{Context, Result};
use serde_json::json;

use crate::discovery::compiled_registry::CompiledRegistryIndex;

#[derive(Clone, Copy, PartialEq)]
enum Kind { Workbench, Furnace }

struct Machine { id: String, kind: Kind, prefix: String }

fn simple(name: &str) -> &str { name.rsplit(['/', '.']).next().unwrap_or(name) }

fn super_chain(index: &CompiledRegistryIndex, class_name: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = index.parsed_classes.values().find(|c| c.this_name().is_some_and(|n| simple(n) == class_name)).cloned();
    for _ in 0..8 {
        let Some(c) = current else { break };
        let Some(sup) = c.super_name().map(str::to_owned) else { break };
        out.push(simple(&sup).to_owned());
        current = index.parsed_classes.values().find(|p| p.this_name() == Some(sup.as_str())).cloned();
    }
    out
}

fn detect(index: &CompiledRegistryIndex) -> Vec<Machine> {
    let mut machines = Vec::new();
    for (class, registries) in &index.registries {
        let chain = super_chain(index, class);
        let kind = if chain.iter().any(|s| s == "BlockWorkbench") { Kind::Workbench }
            else if class.contains("Furnace") && chain.iter().any(|s| s == "BlockContainer") { Kind::Furnace }
            else { continue };
        for id in registries {
            machines.push(Machine { id: id.clone(), kind, prefix: class.to_ascii_lowercase() });
        }
    }
    machines
}

fn field(id: &str) -> String { format!("BLOCK_{}", id.to_ascii_uppercase()) }

const WORKBENCH: &str = r#"package {package}.block;

import net.minecraft.core.BlockPos;
import net.minecraft.network.chat.Component;
import net.minecraft.world.MenuProvider;
import net.minecraft.world.SimpleMenuProvider;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.inventory.AbstractContainerMenu;
import net.minecraft.world.inventory.ContainerLevelAccess;
import net.minecraft.world.inventory.CraftingMenu;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.block.CraftingTableBlock;
import net.minecraft.world.level.block.state.BlockState;

/** A crafting table under another name: the vanilla grid, with the menu bound to this block. */
public class LegacyCraftingTableBlock extends CraftingTableBlock {
    public LegacyCraftingTableBlock(Properties properties) {
        super(properties);
    }

    @Override
    protected MenuProvider getMenuProvider(BlockState state, Level level, BlockPos pos) {
        return new SimpleMenuProvider((id, inventory, player) -> new CraftingMenu(id, inventory, ContainerLevelAccess.create(level, pos)) {
            @Override
            public boolean stillValid(Player player) {
                return AbstractContainerMenu.stillValid(ContainerLevelAccess.create(level, pos), player, LegacyCraftingTableBlock.this);
            }
        }, Component.translatable("container.crafting"));
    }
}
"#;

const FURNACE: &str = r#"package {package}.block;

import com.mojang.serialization.MapCodec;
import {package}.registry.ModLegacyMachines;
import net.minecraft.core.BlockPos;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.block.AbstractFurnaceBlock;
import net.minecraft.world.level.block.entity.BlockEntity;
import net.minecraft.world.level.block.entity.BlockEntityTicker;
import net.minecraft.world.level.block.entity.BlockEntityType;
import net.minecraft.world.level.block.state.BlockState;

/** A furnace block (lit and unlit are one block state) backed by a vanilla furnace block entity. */
public class LegacyFurnaceBlock extends AbstractFurnaceBlock {
    public static final MapCodec<LegacyFurnaceBlock> CODEC = simpleCodec(LegacyFurnaceBlock::new);

    public LegacyFurnaceBlock(Properties properties) {
        super(properties);
    }

    @Override
    protected MapCodec<? extends AbstractFurnaceBlock> codec() {
        return CODEC;
    }

    @Override
    protected void openContainer(Level level, BlockPos pos, Player player) {
        BlockEntity entity = level.getBlockEntity(pos);
        if (entity instanceof LegacyFurnaceBlockEntity furnace) {
            player.openMenu(furnace);
        }
    }

    @Override
    public BlockEntity newBlockEntity(BlockPos pos, BlockState state) {
        return new LegacyFurnaceBlockEntity(pos, state);
    }

    @Override
    public <T extends BlockEntity> BlockEntityTicker<T> getTicker(Level level, BlockState state, BlockEntityType<T> type) {
        return createFurnaceTicker(level, type, ModLegacyMachines.FURNACE.get());
    }
}
"#;

const FURNACE_ENTITY: &str = r#"package {package}.block;

import {package}.registry.ModLegacyMachines;
import net.minecraft.core.BlockPos;
import net.minecraft.network.chat.Component;
import net.minecraft.world.entity.player.Inventory;
import net.minecraft.world.inventory.AbstractContainerMenu;
import net.minecraft.world.inventory.FurnaceMenu;
import net.minecraft.world.item.crafting.RecipeType;
import net.minecraft.world.level.block.entity.AbstractFurnaceBlockEntity;
import net.minecraft.world.level.block.state.BlockState;

public class LegacyFurnaceBlockEntity extends AbstractFurnaceBlockEntity {
    public LegacyFurnaceBlockEntity(BlockPos pos, BlockState state) {
        super(ModLegacyMachines.FURNACE.get(), pos, state, RecipeType.SMELTING);
    }

    @Override
    protected Component getDefaultName() {
        return Component.translatable("container.furnace");
    }

    @Override
    protected AbstractContainerMenu createMenu(int id, Inventory inventory) {
        return new FurnaceMenu(id, inventory, this, this.dataAccess);
    }
}
"#;

fn registry_java(package: &str, furnaces: &[&Machine]) -> String {
    let blocks: Vec<String> = furnaces.iter().map(|m| format!("{package}.registry.ModBlocks.{}.get()", field(&m.id))).collect();
    format!(r#"package {package}.registry;

import {package}.block.LegacyFurnaceBlockEntity;
import net.minecraft.core.registries.Registries;
import net.minecraft.world.level.block.entity.BlockEntityType;
import net.neoforged.bus.api.IEventBus;
import net.neoforged.neoforge.registries.DeferredHolder;
import net.neoforged.neoforge.registries.DeferredRegister;

public final class ModLegacyMachines {{
    private static final DeferredRegister<BlockEntityType<?>> TYPES = DeferredRegister.create(Registries.BLOCK_ENTITY_TYPE, {package}.NeoForgeMod.MOD_ID);

    public static final DeferredHolder<BlockEntityType<?>, BlockEntityType<LegacyFurnaceBlockEntity>> FURNACE =
        TYPES.register("legacy_furnace", () -> BlockEntityType.Builder.of(LegacyFurnaceBlockEntity::new, {}).build(null));

    private ModLegacyMachines() {{}}

    public static void register(IEventBus bus) {{
        TYPES.register(bus);
    }}
}}
"#, blocks.join(", "))
}

pub fn write_vanilla_machines(output_root: &Path, resources_root: &Path, package: &str, mod_id: &str, index: &CompiledRegistryIndex) -> Result<Vec<String>> {
    let machines = detect(index);
    if machines.is_empty() { return Ok(Vec::new()); }
    let java_root = output_root.join("src/main/java").join(package.replace('.', "/"));
    let rel = |p: &str| format!("src/main/java/{}/{p}", package.replace('.', "/"));
    let mut written = Vec::new();
    let furnaces: Vec<&Machine> = machines.iter().filter(|m| m.kind == Kind::Furnace).collect();
    let has_workbench = machines.iter().any(|m| m.kind == Kind::Workbench);

    fs::create_dir_all(java_root.join("block"))?;
    if has_workbench {
        fs::write(java_root.join("block/LegacyCraftingTableBlock.java"), WORKBENCH.replace("{package}", package))?;
        written.push(rel("block/LegacyCraftingTableBlock.java"));
    }
    if !furnaces.is_empty() {
        fs::write(java_root.join("block/LegacyFurnaceBlock.java"), FURNACE.replace("{package}", package))?;
        fs::write(java_root.join("block/LegacyFurnaceBlockEntity.java"), FURNACE_ENTITY.replace("{package}", package))?;
        fs::write(java_root.join("registry/ModLegacyMachines.java"), registry_java(package, &furnaces))?;
        written.extend([rel("block/LegacyFurnaceBlock.java"), rel("block/LegacyFurnaceBlockEntity.java"), rel("registry/ModLegacyMachines.java")]);
    }

    // Point the block registrations at the new classes.
    let blocks_path = java_root.join("registry/ModBlocks.java");
    let mut blocks_java = fs::read_to_string(&blocks_path).with_context(|| format!("reading {}", blocks_path.display()))?;
    for m in &machines {
        let class = match m.kind { Kind::Workbench => format!("{package}.block.LegacyCraftingTableBlock"), Kind::Furnace => format!("{package}.block.LegacyFurnaceBlock") };
        let marker = format!("BLOCKS.register(\"{}\", () -> new ", m.id);
        if let Some(start) = blocks_java.find(&marker) {
            let from = start + marker.len();
            if let Some(open) = blocks_java[from..].find('(') {
                blocks_java.replace_range(from..from + open, &class);
            }
        }
    }
    fs::write(&blocks_path, blocks_java)?;
    written.push(rel("registry/ModBlocks.java"));

    if !furnaces.is_empty() {
        let entry_path = java_root.join("NeoForgeMod.java");
        let mut entry = fs::read_to_string(&entry_path)?;
        let constructor = "public NeoForgeMod(IEventBus modEventBus) {";
        if !entry.contains("ModLegacyMachines.register(modEventBus);") && entry.contains(constructor) {
            entry = entry.replacen(constructor, &format!("{constructor}\n        {package}.registry.ModLegacyMachines.register(modEventBus);"), 1);
            fs::write(&entry_path, entry)?;
        }
    }

    // Models, blockstates and the textures they use.
    let assets = resources_root.join(format!("assets/{mod_id}"));
    let textures = assets.join("textures");
    let ensure_texture = |name: &str| -> bool {
        let target = textures.join("block").join(format!("{name}.png"));
        if target.exists() { return true; }
        let legacy = textures.join("blocks").join(format!("{name}.png"));
        if legacy.exists() {
            if let Some(parent) = target.parent() { let _ = fs::create_dir_all(parent); }
            return fs::copy(&legacy, &target).is_ok();
        }
        false
    };
    let mut put = |relative: String, value: serde_json::Value| -> Result<()> {
        let path = resources_root.join(&relative);
        if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
        fs::write(&path, serde_json::to_vec_pretty(&value)?)?;
        written.push(relative);
        Ok(())
    };
    let mut seen: BTreeMap<String, ()> = BTreeMap::new();
    for m in &machines {
        if seen.insert(m.id.clone(), ()).is_some() { continue; }
        let p = &m.prefix;
        match m.kind {
            Kind::Workbench => {
                if !(ensure_texture(&format!("{p}_top")) && ensure_texture(&format!("{p}_side")) && ensure_texture(&format!("{p}_bottom"))) { continue; }
                put(format!("assets/{mod_id}/models/block/{}.json", m.id), json!({
                    "parent": "minecraft:block/cube_bottom_top",
                    "textures": {
                        "top": format!("{mod_id}:block/{p}_top"), "side": format!("{mod_id}:block/{p}_side"), "bottom": format!("{mod_id}:block/{p}_bottom"),
                    }
                }))?;
                put(format!("assets/{mod_id}/blockstates/{}.json", m.id), json!({"variants": {"": {"model": format!("{mod_id}:block/{}", m.id)}}}))?;
            }
            Kind::Furnace => {
                let ok = ["front_off", "front_on", "side", "top"].iter().all(|s| ensure_texture(&format!("{p}_{s}")));
                if !ok { continue; }
                for (suffix, front) in [("", "front_off"), ("_lit", "front_on")] {
                    put(format!("assets/{mod_id}/models/block/{}{suffix}.json", m.id), json!({
                        "parent": "minecraft:block/orientable",
                        "textures": {
                            "front": format!("{mod_id}:block/{p}_{front}"), "side": format!("{mod_id}:block/{p}_side"), "top": format!("{mod_id}:block/{p}_top"),
                        }
                    }))?;
                }
                let mut variants = serde_json::Map::new();
                for (facing, y) in [("north", 0), ("east", 90), ("south", 180), ("west", 270)] {
                    for (lit, suffix) in [("false", ""), ("true", "_lit")] {
                        variants.insert(format!("facing={facing},lit={lit}"), json!({"model": format!("{mod_id}:block/{}{suffix}", m.id), "y": y}));
                    }
                }
                put(format!("assets/{mod_id}/blockstates/{}.json", m.id), json!({"variants": variants}))?;
            }
        }
    }
    Ok(written)
}
