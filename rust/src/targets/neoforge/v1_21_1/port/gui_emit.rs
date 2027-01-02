//! NeoForge 1.21.1 GUI, menu, and screen emitters.
//!
//! The recovered GUI plans are defined by the parent port module; this file
//! contains only target-side Java generation.

use super::*;

pub(super) fn generated_gui_menu_class(gui: &NativeGuiPlan) -> String {
    format!("Converted{}Menu", java_type_identifier(&gui.key))
}

pub(super) fn generated_gui_screen_class(gui: &NativeGuiPlan) -> String {
    format!("Converted{}Screen", java_type_identifier(&gui.key))
}

pub(super) fn generated_gui_menu_field(gui: &NativeGuiPlan) -> String {
    java_field_name(&gui.key, "MENU")
}

pub(super) fn generated_gui_slot_count(gui: &NativeGuiPlan) -> usize {
    gui.slots.iter().map(|slot| slot.index.saturating_add(1)).max().unwrap_or(0)
}

pub(super) fn generate_native_brewing_recipes_java(
    package: &str,
    mod_id: &str,
    recipes: &[NativeBrewingRecipe],
) -> String {
    let mut body = format!(r#"package {package}.registry;

import {package}.NeoForgeMod;
import java.util.List;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.common.brewing.IBrewingRecipe;
import net.neoforged.neoforge.event.brewing.RegisterBrewingRecipesEvent;

@EventBusSubscriber(modid = NeoForgeMod.MOD_ID, bus = EventBusSubscriber.Bus.GAME)
public final class ModBrewingRecipes {{
    private record Entry(String input, String ingredient, String result) {{}}
    private static final List<Entry> RECIPES = List.of(
"#);
    for (index, recipe) in recipes.iter().enumerate() {
        body.push_str(&format!(
            "        new Entry(\"{}\", \"{}\", \"{}\"){}",
            recipe.input, recipe.ingredient, recipe.result,
            if index + 1 == recipes.len() { "" } else { "," }
        ));
        body.push('\n');
    }
    body.push_str(r#"
    );

    private ModBrewingRecipes() {}

    private static Item item(String id) {
        return BuiltInRegistries.ITEM.get(ResourceLocation.parse(id));
    }

    @SubscribeEvent
    public static void register(RegisterBrewingRecipesEvent event) {
        for (Entry recipe : RECIPES) {
            event.getBuilder().addRecipe(new IBrewingRecipe() {
                @Override
                public boolean isInput(ItemStack input) {
                    return input.is(item(recipe.input()));
                }

                @Override
                public boolean isIngredient(ItemStack ingredient) {
                    return ingredient.is(item(recipe.ingredient()));
                }

                @Override
                public ItemStack getOutput(ItemStack input, ItemStack ingredient) {
                    if (!isInput(input) || !isIngredient(ingredient)) return ItemStack.EMPTY;
                    return new ItemStack(item(recipe.result()));
                }
            });
        }
    }
}
"#);
    let _ = mod_id;
    body
}

pub(super) fn generate_sequence_menu_target_java(package: &str) -> String {
    format!(r#"package {package}.blockentity;

public interface ModSequenceMenuTarget {{
    void addSequenceValue(int value);
    void resetSequence();
}}
"#)
}

pub(super) fn generate_menu_registry_java(
    package: &str,
    mod_id: &str,
    guis: &[NativeGuiPlan],
    tool_charge_systems: &[crate::conversion::items::tool_charges::NativeToolChargePlan],
    machine_recipes: &[crate::conversion::recipes::machine_recipes::NativeMachineRecipePlan],
) -> String {
    generate_menu_registry_java_with_grid_sync(package, mod_id, guis, tool_charge_systems, machine_recipes, &[])
}

pub(super) fn generate_menu_registry_java_with_grid_sync(
    package: &str,
    mod_id: &str,
    guis: &[NativeGuiPlan],
    tool_charge_systems: &[crate::conversion::items::tool_charges::NativeToolChargePlan],
    machine_recipes: &[crate::conversion::recipes::machine_recipes::NativeMachineRecipePlan],
    block_entities: &[crate::targets::neoforge::v1_21_1::port::report_types::NativeBlockEntityPlan],
) -> String {
    let mut body = format!(r#"package {package}.registry;

import {package}.NeoForgeMod;
import {package}.blockentity.ModSequenceMenuTarget;
import net.minecraft.core.registries.Registries;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.core.HolderLookup;
import net.minecraft.core.component.DataComponents;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.nbt.ListTag;
import net.minecraft.nbt.Tag;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.item.Items;
import net.minecraft.world.item.alchemy.PotionContents;
import net.minecraft.world.effect.MobEffectInstance;
import net.minecraft.world.item.component.CustomData;
import net.minecraft.world.Container;
import net.minecraft.world.SimpleContainer;
import net.minecraft.world.entity.player.Inventory;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.inventory.AbstractContainerMenu;
import net.minecraft.world.inventory.ContainerData;
import net.minecraft.world.inventory.SimpleContainerData;
import net.minecraft.world.inventory.ContainerLevelAccess;
import net.minecraft.world.inventory.MenuType;
import net.minecraft.world.inventory.Slot;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.flag.FeatureFlags;
import net.neoforged.bus.api.IEventBus;
import net.neoforged.neoforge.registries.DeferredHolder;
import net.neoforged.neoforge.registries.DeferredRegister;

public final class ModMenus {{
    public static final class ItemBackedContainer extends SimpleContainer {{
        private final ItemStack host;
        private final Inventory ownerInventory;
        private final HolderLookup.Provider registries;
        private final String dataKey;
        private boolean restoring;

        public ItemBackedContainer(ItemStack host, Inventory ownerInventory, int size, HolderLookup.Provider registries, String dataKey) {{
            super(size);
            this.host = host;
            this.ownerInventory = ownerInventory;
            this.registries = registries;
            this.dataKey = dataKey;
            CompoundTag root = host.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
            this.restoring = true;
            try {{
                this.fromTag(root.getList(dataKey, Tag.TAG_COMPOUND), registries);
            }} finally {{
                this.restoring = false;
            }}
        }}

        @Override
        public void setChanged() {{
            super.setChanged();
            if (!this.restoring && this.host != null) {{
                CompoundTag root = this.host.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
                root.put(this.dataKey, this.createTag(this.registries));
                this.host.set(DataComponents.CUSTOM_DATA, CustomData.of(root));
                if (this.ownerInventory != null) this.ownerInventory.setChanged();
            }}
        }}

        public boolean stillValid(Player player) {{
            for (ItemStack candidate : player.getInventory().items) {{
                if (candidate == this.host) return true;
            }}
            for (ItemStack candidate : player.getInventory().offhand) {{
                if (candidate == this.host) return true;
            }}
            return false;
        }}
    }}

    public static final class ItemPotionEffectContainer extends SimpleContainer {{
        private final ItemStack host;
        private final Inventory ownerInventory;
        private final String effectListTag;
        private final String capacityTag;
        private final int defaultCapacity;
        private final int upgradedCapacity;
        private final ResourceLocation capacityUpgradeItem;
        private boolean processing;

        public ItemPotionEffectContainer(ItemStack host, Inventory ownerInventory,
                String effectListTag, String capacityTag, int defaultCapacity,
                int upgradedCapacity, ResourceLocation capacityUpgradeItem) {{
            super(2);
            this.host = host;
            this.ownerInventory = ownerInventory;
            this.effectListTag = effectListTag;
            this.capacityTag = capacityTag;
            this.defaultCapacity = defaultCapacity;
            this.upgradedCapacity = upgradedCapacity;
            this.capacityUpgradeItem = capacityUpgradeItem;
            CompoundTag root = this.host.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
            if (!root.contains(this.capacityTag, Tag.TAG_INT)) {{
                root.putInt(this.capacityTag, this.defaultCapacity);
                this.host.set(DataComponents.CUSTOM_DATA, CustomData.of(root));
            }}
        }}

        private CompoundTag hostData() {{
            return this.host.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
        }}

        private int capacity() {{
            return Math.max(0, this.hostData().getInt(this.capacityTag));
        }}

        private boolean isCapacityUpgrade(ItemStack stack) {{
            if (stack.isEmpty()) return false;
            ResourceLocation id = BuiltInRegistries.ITEM.getKey(stack.getItem());
            return this.capacityUpgradeItem.equals(id);
        }}

        private boolean containsEffect(ListTag stored, MobEffectInstance wanted) {{
            for (int index = 0; index < stored.size(); index++) {{
                MobEffectInstance existing = MobEffectInstance.load(stored.getCompound(index));
                if (existing != null && existing.equals(wanted)) return true;
            }}
            return false;
        }}

        public boolean mayPlacePotion(ItemStack stack) {{
            if (stack.isEmpty() || !stack.is(Items.POTION)) return false;
            ListTag stored = this.hostData().getList(this.effectListTag, Tag.TAG_COMPOUND);
            if (stored.size() >= this.capacity()) return false;
            PotionContents contents = stack.getOrDefault(DataComponents.POTION_CONTENTS, PotionContents.EMPTY);
            for (MobEffectInstance effect : contents.getAllEffects()) {{
                if (!this.containsEffect(stored, effect)) return true;
            }}
            return false;
        }}

        public boolean mayPlaceUtility(ItemStack stack) {{
            return !stack.isEmpty() && (stack.is(Items.MILK_BUCKET) || this.isCapacityUpgrade(stack));
        }}

        public boolean mayPickupUtility() {{
            ItemStack stack = this.getItem(1);
            return !stack.isEmpty() && (stack.is(Items.BUCKET) || this.isCapacityUpgrade(stack));
        }}

        private void saveRoot(CompoundTag root) {{
            this.host.set(DataComponents.CUSTOM_DATA, CustomData.of(root));
            if (this.ownerInventory != null) this.ownerInventory.setChanged();
        }}

        private void applyPotionInput() {{
            ItemStack potion = this.getItem(0);
            if (potion.isEmpty() || !this.mayPlacePotion(potion)) return;
            CompoundTag root = this.hostData();
            ListTag stored = root.getList(this.effectListTag, Tag.TAG_COMPOUND);
            int limit = Math.max(0, root.getInt(this.capacityTag));
            PotionContents contents = potion.getOrDefault(DataComponents.POTION_CONTENTS, PotionContents.EMPTY);
            for (MobEffectInstance effect : contents.getAllEffects()) {{
                if (stored.size() >= limit) break;
                if (this.containsEffect(stored, effect)) continue;
                Tag encoded = effect.save();
                if (encoded instanceof CompoundTag compound) stored.add(compound);
            }}
            root.put(this.effectListTag, stored);
            this.saveRoot(root);
            this.setItem(0, ItemStack.EMPTY);
        }}

        private void applyUtilityInput() {{
            ItemStack utility = this.getItem(1);
            if (utility.isEmpty()) return;
            if (utility.is(Items.MILK_BUCKET)) {{
                CompoundTag root = this.hostData();
                root.put(this.effectListTag, new ListTag());
                this.saveRoot(root);
                this.setItem(1, new ItemStack(Items.BUCKET));
            }} else if (this.isCapacityUpgrade(utility)
                    && this.capacity() == this.defaultCapacity) {{
                CompoundTag root = this.hostData();
                root.putInt(this.capacityTag, this.upgradedCapacity);
                this.saveRoot(root);
                this.setItem(1, ItemStack.EMPTY);
            }}
        }}

        @Override
        public void setChanged() {{
            super.setChanged();
            if (this.processing) return;
            this.processing = true;
            try {{
                this.applyPotionInput();
                this.applyUtilityInput();
            }} finally {{
                this.processing = false;
            }}
        }}

        public boolean stillValid(Player player) {{
            for (ItemStack candidate : player.getInventory().items) {{
                if (candidate == this.host) return true;
            }}
            for (ItemStack candidate : player.getInventory().offhand) {{
                if (candidate == this.host) return true;
            }}
            return false;
        }}
    }}

    public interface IntegerGridState extends ContainerData {{
        boolean clickGridCell(int index);
    }}

    public static final DeferredRegister<MenuType<?>> MENUS = DeferredRegister.create(Registries.MENU, NeoForgeMod.MOD_ID);
"#);
    for gui in guis {
        let menu_class = generated_gui_menu_class(gui);
        let field = generated_gui_menu_field(gui);
        let slot_count = generated_gui_slot_count(gui);
        let grid_sync = block_entities.iter().find(|entity| {
            entity.gui.as_ref().is_some_and(|entity_gui| entity_gui.key == gui.key)
        }).and_then(|entity| entity.integer_grid_sync.as_ref());
        let grid_data_count = grid_sync.map(|sync| sync.data_count).unwrap_or(0);
        let compact_id = |value: &str| -> String {
            value.rsplit_once(':').map(|(_, path)| path).unwrap_or(value)
                .chars().filter(|character| character.is_ascii_alphanumeric())
                .map(|character| character.to_ascii_lowercase()).collect()
        };
        let charging_plan = tool_charge_systems.iter().find(|plan| {
            let stations = plan.station_registry_names.iter().map(|value| compact_id(value))
                .collect::<BTreeSet<_>>();
            let gui_key = compact_id(&gui.key);
            gui.associated_blocks.iter().any(|block| stations.contains(&compact_id(block)))
                || stations.iter().any(|station| gui_key == *station || gui_key.contains(station.as_str()) || station.as_str().contains(gui_key.as_str()))
        });
        let charging_helpers = charging_plan.map(|plan| {
            let tool_literal = serde_json::to_string(&format!("{mod_id}:{}", plan.tool_registry_name)).unwrap();
            let crystal_cases = plan.materials.iter().map(|material| {
                let id = serde_json::to_string(&format!("{mod_id}:{}", material.crystal_registry_name)).unwrap();
                let key = serde_json::to_string(&material.material).unwrap();
                format!("            if ({id}.equals(id.toString())) return {key};\n")
            }).collect::<String>();
            format!(r#"
        private static final String MODPORT_CHARGE_TOOL = {tool_literal};
        private static final String MODPORT_CHARGES_KEY = "modport_tool_charges";
        private static final int MODPORT_CHARGE_PER_CRYSTAL = {per_crystal};
        private static final int MODPORT_MAX_CHARGES = {maximum};
        private int modportChargeCost;
        private boolean modportRefreshingChargeOutput;

        private boolean modportIsChargeTool(ItemStack stack) {{
            if (stack.isEmpty()) return false;
            net.minecraft.resources.ResourceLocation key = BuiltInRegistries.ITEM.getKey(stack.getItem());
            return key != null && MODPORT_CHARGE_TOOL.equals(key.toString());
        }}

        private String modportCrystalMaterial(ItemStack stack) {{
            if (stack.isEmpty()) return null;
            net.minecraft.resources.ResourceLocation id = BuiltInRegistries.ITEM.getKey(stack.getItem());
            if (id == null) return null;
{crystal_cases}            return null;
        }}

        private void modportRefreshChargeOutput() {{
            if (modportRefreshingChargeOutput || this.backing.getContainerSize() < 3) return;
            modportRefreshingChargeOutput = true;
            try {{
                ItemStack tool = this.backing.getItem(0);
                ItemStack crystal = this.backing.getItem(1);
                String material = modportCrystalMaterial(crystal);
                modportChargeCost = 0;
                if (!modportIsChargeTool(tool) || material == null) {{
                    if (!this.backing.getItem(2).isEmpty()) this.backing.setItem(2, ItemStack.EMPTY);
                    return;
                }}

                CompoundTag root = tool.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
                CompoundTag charges = root.getCompound(MODPORT_CHARGES_KEY);
                int current = Math.max(0, charges.getInt(material));
                int remaining = MODPORT_MAX_CHARGES - current;
                int needed = remaining <= 0 ? 0 : (remaining + MODPORT_CHARGE_PER_CRYSTAL - 1) / MODPORT_CHARGE_PER_CRYSTAL;
                int consume = Math.min(10, Math.min(crystal.getCount(), needed));
                if (consume <= 0) {{
                    if (!this.backing.getItem(2).isEmpty()) this.backing.setItem(2, ItemStack.EMPTY);
                    return;
                }}

                ItemStack result = tool.copy();
                CompoundTag resultRoot = result.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
                CompoundTag resultCharges = resultRoot.getCompound(MODPORT_CHARGES_KEY);
                resultCharges.putInt(material, Math.min(MODPORT_MAX_CHARGES, current + consume * MODPORT_CHARGE_PER_CRYSTAL));
                resultRoot.put(MODPORT_CHARGES_KEY, resultCharges);
                result.set(DataComponents.CUSTOM_DATA, CustomData.of(resultRoot));
                modportChargeCost = consume;
                if (!ItemStack.matches(this.backing.getItem(2), result)) this.backing.setItem(2, result);
            }} finally {{
                modportRefreshingChargeOutput = false;
            }}
        }}

"#,
                tool_literal = tool_literal,
                per_crystal = plan.charges_per_crystal,
                maximum = plan.maximum_charges_per_material,
                crystal_cases = crystal_cases
            )
        }).unwrap_or_default();
        let machine_recipe_enabled = machine_recipes.iter().any(|recipe| {
            recipe.machine_id == gui.key
                && recipe.runtime_supported
                && !matches!(recipe.matching_mode.as_str(), "fuel_smelting" | "sequence")
        });
        let machine_recipe_refresh = if machine_recipe_enabled && charging_plan.is_none() {
            format!(
                "            ModMachineRecipes.refreshMenu({}, this.backing);\n",
                serde_json::to_string(&gui.key).unwrap()
            )
        } else {
            String::new()
        };
        let charging_refresh = if charging_plan.is_some() {
            "            modportRefreshChargeOutput();\n"
        } else {
            ""
        };
        let refresh_override = if machine_recipe_enabled || charging_plan.is_some() {
            format!(r#"
        @Override
        public void broadcastChanges() {{
{machine_recipe_refresh}{charging_refresh}            super.broadcastChanges();
        }}
"#)
        } else {
            String::new()
        };
        // GUIs no block opens (recovered from the handler alone) stay open for
        // anyone who reaches them through the generated recovery command.
        let still_valid = if let Some(block) = gui.associated_blocks.first() {
            format!(
                "AbstractContainerMenu.stillValid(this.access, player, ModBlocks.{}.get())",
                java_field_name(block, "BLOCK")
            )
        } else if gui.item_potion_effects.is_some() {
            "this.backing instanceof ItemPotionEffectContainer potionBacking && potionBacking.stillValid(player)".to_owned()
        } else if !gui.associated_items.is_empty() {
            "this.backing instanceof ItemBackedContainer itemBacking && itemBacking.stillValid(player)".to_owned()
        } else {
            "true".to_owned()
        };
        body.push_str(&format!(r#"
    public static final DeferredHolder<MenuType<?>, MenuType<{menu_class}>> {field} =
        MENUS.register("{key}", () -> new MenuType<>({menu_class}::new, FeatureFlags.DEFAULT_FLAGS));

    public static final class {menu_class} extends AbstractContainerMenu {{
        private final Container backing;
        private final ContainerLevelAccess access;
{charging_helpers}
        private final ContainerData gridData;
        public {menu_class}(int containerId, Inventory playerInventory) {{
            this(containerId, playerInventory, new SimpleContainer({slot_count}), ContainerLevelAccess.NULL,
                new SimpleContainerData({grid_data_count}));
        }}

        public {menu_class}(int containerId, Inventory playerInventory, Container backing, ContainerLevelAccess access) {{
            this(containerId, playerInventory, backing, access, new SimpleContainerData({grid_data_count}));
        }}

        public {menu_class}(int containerId, Inventory playerInventory, Container backing, ContainerLevelAccess access, ContainerData gridData) {{
            super({field}.get(), containerId);
            this.backing = backing;
            this.access = access;
            this.gridData = gridData;
            this.addDataSlots(gridData);
"#, key = gui.key, grid_data_count = grid_data_count));
        let has_explicit_output_slot = gui.slots.iter().any(|slot| slot.is_output);
        let grid_output_slot = grid_sync.and_then(|sync| sync.completion.as_ref()).map(|completion| completion.output_slot);
        let inferred_output_slot = if !has_explicit_output_slot && machine_recipe_enabled && slot_count > 0 {
            Some(slot_count - 1)
        } else { None };
        let output_slot_limit = gui.slots.iter().filter(|slot| slot.is_output || grid_output_slot == Some(slot.index))
            .map(|slot| slot.index).min().or(inferred_output_slot).unwrap_or(slot_count);
        for slot in &gui.slots {
            let slot_is_output = slot.is_output || inferred_output_slot == Some(slot.index)
                || grid_output_slot == Some(slot.index);
            if gui.item_potion_effects.is_some() && slot.index == 0 {
                body.push_str(&format!(
                    r#"            this.addSlot(new Slot(backing, 0, {x}, {y}) {{
                @Override public boolean mayPlace(ItemStack stack) {{ return backing instanceof ItemPotionEffectContainer potion && potion.mayPlacePotion(stack); }}
                @Override public int getMaxStackSize() {{ return 1; }}
            }});
"#,
                    x = slot.x, y = slot.y
                ));
            } else if gui.item_potion_effects.is_some() && slot.index == 1 {
                body.push_str(&format!(
                    r#"            this.addSlot(new Slot(backing, 1, {x}, {y}) {{
                @Override public boolean mayPlace(ItemStack stack) {{ return backing instanceof ItemPotionEffectContainer potion && potion.mayPlaceUtility(stack); }}
                @Override public boolean mayPickup(Player player) {{ return backing instanceof ItemPotionEffectContainer potion && potion.mayPickupUtility(); }}
            }});
"#,
                    x = slot.x, y = slot.y
                ));
            } else if charging_plan.is_some() && slot.index == 0 {
                body.push_str(&format!(
                    "            this.addSlot(new Slot(backing, 0, {}, {}) {{\n                @Override public boolean mayPlace(ItemStack stack) {{ return {menu_class}.this.modportIsChargeTool(stack); }}\n            }});\n",
                    slot.x, slot.y, menu_class = menu_class
                ));
            } else if charging_plan.is_some() && slot.index == 1 {
                body.push_str(&format!(
                    "            this.addSlot(new Slot(backing, 1, {}, {}) {{\n                @Override public boolean mayPlace(ItemStack stack) {{ return {menu_class}.this.modportCrystalMaterial(stack) != null; }}\n            }});\n",
                    slot.x, slot.y, menu_class = menu_class
                ));
            } else if charging_plan.is_some() && slot.index == 2 {
                body.push_str(&format!(
                    r#"            this.addSlot(new Slot(backing, 2, {}, {}) {{
                @Override public boolean mayPlace(ItemStack stack) {{ return false; }}
                @Override public void onTake(Player player, ItemStack stack) {{
                    if ({menu_class}.this.modportChargeCost > 0) {{
                        {menu_class}.this.modportRefreshingChargeOutput = true;
                        try {{
                            {menu_class}.this.backing.setItem(0, ItemStack.EMPTY);
                            ItemStack crystal = {menu_class}.this.backing.getItem(1);
                            if (!crystal.isEmpty()) {{
                                crystal.shrink({menu_class}.this.modportChargeCost);
                                {menu_class}.this.backing.setItem(1, crystal.isEmpty() ? ItemStack.EMPTY : crystal);
                            }}
                            {menu_class}.this.backing.setItem(2, ItemStack.EMPTY);
                        }} finally {{
                            {menu_class}.this.modportRefreshingChargeOutput = false;
                            {menu_class}.this.modportChargeCost = 0;
                        }}
                    }}
                    super.onTake(player, stack);
                }}
            }});
"#,
                    slot.x, slot.y, menu_class = menu_class
                ));
            } else if slot.is_fuel {
                body.push_str(&format!(
                    r#"            this.addSlot(new Slot(backing, {index}, {x}, {y}) {{
                @Override public boolean mayPlace(ItemStack stack) {{ return ModMachineRecipes.isFuelItem({machine_id}, stack); }}
            }});
"#,
                    index = slot.index,
                    x = slot.x,
                    y = slot.y,
                    machine_id = serde_json::to_string(&gui.key).unwrap()
                ));
            } else if grid_output_slot == Some(slot.index) && !machine_recipe_enabled && charging_plan.is_none() {
                body.push_str(&format!(
                    "            this.addSlot(new Slot(backing, {}, {}, {}) {{\\n                @Override public boolean mayPlace(ItemStack stack) {{ return false; }}\\n            }});\\n",
                    slot.index, slot.x, slot.y
                ));
            } else if slot_is_output && machine_recipe_enabled && charging_plan.is_none() {
                body.push_str(&format!(
                    r#"            this.addSlot(new Slot(backing, {index}, {x}, {y}) {{
                @Override public boolean mayPlace(ItemStack stack) {{ return false; }}
                @Override public void onTake(Player player, ItemStack stack) {{
                    ModMachineRecipes.consumeMenuOutput({machine_id}, {menu_class}.this.backing, stack);
                    ModMachineRecipes.refreshMenu({machine_id}, {menu_class}.this.backing);
                    super.onTake(player, stack);
                }}
            }});
"#,
                    index = slot.index, x = slot.x, y = slot.y,
                    machine_id = serde_json::to_string(&gui.key).unwrap(),
                    menu_class = menu_class
                ));
            } else if slot_is_output {
                body.push_str(&format!(
                    "            this.addSlot(new Slot(backing, {}, {}, {}) {{\n                @Override public boolean mayPlace(ItemStack stack) {{ return false; }}\n            }});\n",
                    slot.index, slot.x, slot.y
                ));
            } else {
                body.push_str(&format!(
                    "            this.addSlot(new Slot(backing, {}, {}, {}));\n",
                    slot.index, slot.x, slot.y
                ));
            }
        }
        let charging_on_take = "            if (index == backingSize - 1) slot.onTake(player, original);\n";
        let player_inventory_slots = r#"            for (int row = 0; row < 3; row++) {
                for (int column = 0; column < 9; column++) {
                    this.addSlot(new Slot(playerInventory, column + row * 9 + 9, 8 + column * 18, 84 + row * 18));
                }
            }
            for (int column = 0; column < 9; column++) {
                this.addSlot(new Slot(playerInventory, column, 8 + column * 18, 142));
            }
        }

        public int getGridData(int index) {
            return this.gridData.get(index);
        }

        @Override
        public boolean stillValid(Player player) {
            return STILL_VALID_REPLACE;
        }

        @Override
        public ItemStack quickMoveStack(Player player, int index) {
            if (index < 0 || index >= this.slots.size()) return ItemStack.EMPTY;
            Slot slot = this.slots.get(index);
            if (slot == null || !slot.hasItem()) return ItemStack.EMPTY;
            ItemStack stack = slot.getItem();
            ItemStack original = stack.copy();
            int backingSize = this.backing.getContainerSize();
            if (index < backingSize) {
                if (!this.moveItemStackTo(stack, backingSize, this.slots.size(), true)) return ItemStack.EMPTY;
            } else if (!this.moveItemStackTo(stack, 0, Math.min(backingSize, INPUT_SLOT_LIMIT_REPLACE), false)) {
                return ItemStack.EMPTY;
            }
            if (stack.isEmpty()) slot.set(ItemStack.EMPTY);
            else slot.setChanged();
CHARGING_ON_TAKE_REPLACE
            return original;
        }
"#.replace("STILL_VALID_REPLACE", &still_valid)
            .replace("CHARGING_ON_TAKE_REPLACE", &charging_on_take)
            .replace("INPUT_SLOT_LIMIT_REPLACE", &output_slot_limit.to_string());
        body.push_str(&player_inventory_slots);
        body.push_str(&refresh_override);
        let grid_click_handler = grid_sync.map(|_| {
            r#"
        @Override
        public boolean clickMenuButton(Player player, int id) {
            return this.gridData instanceof IntegerGridState grid && grid.clickGridCell(id);
        }
"#.to_owned()
        });
        let sequence_click_handler = if crate::conversion::blocks::gui::has_selection_sequence_buttons(gui) {
            r#"
        @Override
        public boolean clickMenuButton(Player player, int id) {
            if (id == 9) {
                final boolean[] handled = {false};
                this.access.execute((level, pos) -> {
                    if (level.getBlockEntity(pos) instanceof ModSequenceMenuTarget target) {
                        target.resetSequence();
                        handled[0] = true;
                    }
                });
                return handled[0];
            }
            if (id < 0 || id > 2) return false;
            final boolean[] handled = {false};
            this.access.execute((level, pos) -> {
                if (level.getBlockEntity(pos) instanceof ModSequenceMenuTarget target) {
                    target.addSequenceValue(id);
                    handled[0] = true;
                }
            });
            return handled[0];
        }
"#.to_owned()
        } else { String::new() };
        if let Some(handler) = grid_click_handler {
            body.push_str(&handler);
        } else {
            body.push_str(&sequence_click_handler);
        }
        body.push_str("    }\n");
    }
    body.push_str(r#"
    private ModMenus() {}

    public static void register(IEventBus modEventBus) {
        MENUS.register(modEventBus);
    }
}
"#);
    body
}

/// `/<modid>_gui <key>` opens every recovered GUI that no block could be tied to,
/// so those screens are reachable in game instead of being dropped.
/// Generates the unified mod command root, keeping detached GUI recovery
/// under "/lostinfinity gui <gui>" and optionally adding the Cthulhu fight launcher.
pub(super) fn generate_gui_recovery_commands_java(
    package: &str,
    mod_id: &str,
    guis: &[NativeGuiPlan],
    cthulhu_entity_registry_name: Option<&str>,
) -> String {
    let free_guis = guis.iter()
        .filter(|gui| gui.associated_blocks.is_empty() && gui.associated_items.is_empty())
        .collect::<Vec<_>>();
    let cthulhu_field = cthulhu_entity_registry_name
        .map(|registry_name| java_field_name(registry_name, "ENTITY"));

    let mut body = format!(r#"package {package}.registry;

import {package}.NeoForgeMod;
import com.mojang.brigadier.CommandDispatcher;
import com.mojang.brigadier.arguments.StringArgumentType;
import com.mojang.brigadier.exceptions.CommandSyntaxException;
import net.minecraft.commands.CommandSourceStack;
import net.minecraft.commands.Commands;
import net.minecraft.commands.SharedSuggestionProvider;
import net.minecraft.core.BlockPos;
import net.minecraft.network.chat.Component;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.world.SimpleContainer;
import net.minecraft.world.SimpleMenuProvider;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.Mob;
import net.minecraft.world.inventory.ContainerLevelAccess;
import net.minecraft.world.level.levelgen.Heightmap;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.RegisterCommandsEvent;
"#);

    if cthulhu_field.is_some() {
        body.push_str(&format!("import {package}.combat.CthulhuBossEvents;\n"));
    }

    body.push_str(&format!(r#"
@EventBusSubscriber(modid = NeoForgeMod.MOD_ID)
public final class ModGuiCommands {{
    private ModGuiCommands() {{}}

    @SubscribeEvent
    public static void register(RegisterCommandsEvent event) {{
        CommandDispatcher<CommandSourceStack> dispatcher = event.getDispatcher();
        var root = Commands.literal("{root}").requires(source -> source.hasPermission(2));
"#, root = mod_id.to_ascii_lowercase()));

    if !free_guis.is_empty() {
        let suggestions = free_guis.iter()
            .map(|gui| serde_json::to_string(&gui.key).unwrap_or_else(|_| "\"gui\"".to_owned()))
            .collect::<Vec<_>>()
            .join(", ");
        body.push_str(&format!(r#"
        root.then(Commands.literal("gui").then(Commands.argument("gui", StringArgumentType.word())
            .suggests((context, builder) -> SharedSuggestionProvider.suggest(new String[] {{{suggestions}}}, builder))
            .executes(context -> openGui(context.getSource(), StringArgumentType.getString(context, "gui")))));
"#));
    }

    if cthulhu_field.is_some() {
        body.push_str(r#"
        root.then(Commands.literal("CthulhuFight").executes(context -> summonCthulhu(context.getSource())));
        // Accept the conventional lowercase spelling as well.
        root.then(Commands.literal("cthulhufight").executes(context -> summonCthulhu(context.getSource())));
"#);
    }

    body.push_str("        dispatcher.register(root);\n    }\n");

    if !free_guis.is_empty() {
        body.push_str(r#"
    private static int openGui(CommandSourceStack source, String guiKey)
            throws CommandSyntaxException {
        ServerPlayer player = source.getPlayerOrException();
        switch (guiKey) {
"#);
        for gui in &free_guis {
            let key = serde_json::to_string(&gui.key).unwrap_or_else(|_| "\"gui\"".to_owned());
            body.push_str(&format!(r#"            case {key} -> {{
                player.openMenu(new SimpleMenuProvider(
                    (id, inventory, ignored) -> new ModMenus.{menu}(id, inventory,
                        new SimpleContainer({slots}), ContainerLevelAccess.NULL),
                    Component.translatable("{container}")));
                return 1;
            }}
"#,
                menu = generated_gui_menu_class(gui),
                slots = generated_gui_slot_count(gui),
                container = format!("container.{}.{}", mod_id, gui.key).replace('"', "\\\"")
            ));
        }
        body.push_str(&format!(r#"            default -> {{
                source.sendFailure(Component.literal("Unknown GUI '" + guiKey
                    + "'. Available: {available}"));
                return 0;
            }}
        }}
    }}
"#, available = free_guis.iter().map(|gui| gui.key.as_str()).collect::<Vec<_>>().join(", ")));
    }

    if let Some(field) = cthulhu_field {
        body.push_str(&format!(r#"
    private static int summonCthulhu(CommandSourceStack source)
            throws CommandSyntaxException {{
        ServerPlayer player = source.getPlayerOrException();
        ServerLevel level = player.serverLevel();

        // Place the boss on the terrain about 24 blocks in front of the command user.
        double yaw = Math.toRadians(player.getYRot());
        int offsetX = (int) Math.round(-Math.sin(yaw) * 24.0D);
        int offsetZ = (int) Math.round(Math.cos(yaw) * 24.0D);
        BlockPos target = player.blockPosition().offset(offsetX, 0, offsetZ);
        BlockPos ground = level.getHeightmapPos(Heightmap.Types.MOTION_BLOCKING_NO_LEAVES, target);

        Entity boss = ModEntities.{field}.get().create(level);
        if (boss == null) {{
            source.sendFailure(Component.literal("Could not create the registered Cthulhu entity."));
            return 0;
        }}
        boss.moveTo(ground.getX() + 0.5D, ground.getY(), ground.getZ() + 0.5D,
            player.getYRot(), 0.0F);
        if (boss instanceof Mob mob) {{
            mob.setNoAi(true);
            mob.setNoGravity(true);
        }}
        if (!level.addFreshEntity(boss)) {{
            source.sendFailure(Component.literal("Cthulhu could not be added to this world."));
            return 0;
        }}
        CthulhuBossEvents.beginCommandFight(level, boss);
        source.sendSuccess(() -> Component.literal("Cthulhu has been summoned about 24 blocks ahead of you."), true);
        return 1;
    }}
"#));
    }

    body.push_str("}\n");
    body
}

pub(super) fn generate_screens_java(package: &str, mod_id: &str, guis: &[NativeGuiPlan]) -> String {
    generate_screens_java_with_grid_sync(package, mod_id, guis, &[])
}

pub(super) fn generate_screens_java_with_grid_sync(
    package: &str,
    mod_id: &str,
    guis: &[NativeGuiPlan],
    block_entities: &[crate::targets::neoforge::v1_21_1::port::report_types::NativeBlockEntityPlan],
) -> String {
    let mut body = format!(r#"package {package}.client;

import {package}.NeoForgeMod;
import {package}.registry.ModMenus;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.components.Button;
import net.minecraft.client.gui.screens.inventory.AbstractContainerScreen;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.entity.player.Inventory;
import net.neoforged.api.distmarker.Dist;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.client.event.RegisterMenuScreensEvent;

@EventBusSubscriber(modid = NeoForgeMod.MOD_ID, bus = EventBusSubscriber.Bus.MOD, value = Dist.CLIENT)
public final class ModScreens {{
    private ModScreens() {{}}

    @SubscribeEvent
    public static void register(RegisterMenuScreensEvent event) {{
"#);
    for gui in guis {
        body.push_str(&format!(
            "        event.register(ModMenus.{field}.get(), {screen}::new);\n",
            field = generated_gui_menu_field(gui),
            screen = generated_gui_screen_class(gui),
        ));
    }
    body.push_str("    }\n");
    for gui in guis {
        let menu_class = generated_gui_menu_class(gui);
        let screen_class = generated_gui_screen_class(gui);
        let grid_sync = block_entities.iter().find(|entity| {
            entity.gui.as_ref().is_some_and(|entity_gui| entity_gui.key == gui.key)
        }).and_then(|entity| entity.integer_grid_sync.as_ref());
        let texture = gui.texture_path.as_ref().map(|path| {
            let (namespace, path) = path.split_once(':').unwrap_or((mod_id, path.as_str()));
            format!("    private static final ResourceLocation TEXTURE_{} = ResourceLocation.fromNamespaceAndPath(\"{}\", \"{}\");\n",
                java_field_name(&gui.key,"GUI"), namespace, path)
        }).unwrap_or_default();
        body.push_str(&format!(r#"
    public static final class {screen_class} extends AbstractContainerScreen<ModMenus.{menu_class}> {{
{texture}        public {screen_class}(ModMenus.{menu_class} menu, Inventory playerInventory, Component title) {{
            super(menu, playerInventory, title);
            this.imageWidth = {width};
            this.imageHeight = {height};
        }}

        @Override
        protected void init() {{
            super.init();
{sequence_buttons}        }}

{sequence_removed}
        @Override
        protected void renderBg(GuiGraphics graphics, float partialTick, int mouseX, int mouseY) {{
"#,
            width = gui.image_width,
            height = gui.image_height,
            sequence_buttons = if crate::conversion::blocks::gui::has_selection_sequence_buttons(gui) {
                let mut controls = String::new();
                let mut emitted_button_ids = BTreeSet::new();
                for button in gui.buttons.iter().filter(|button| (0..=2).contains(&button.id)) {
                    if !emitted_button_ids.insert(button.id) {
                        continue;
                    }
                    controls.push_str(&format!(
                        r#"            Button sequenceButton{index} = Button.builder(Component.empty(), widget -> this.minecraft.gameMode.handleInventoryButtonClick(this.menu.containerId, {id})).bounds(this.leftPos + {x}, this.topPos + {y}, {width}, {height}).build();
            sequenceButton{index}.setAlpha(0.0F);
            this.addRenderableWidget(sequenceButton{index});
"#,
                        index = button.id, id = button.id, x = button.x, y = button.y, width = button.width, height = button.height
                    ));
                }
                controls
            } else { String::new() },
            sequence_removed = if crate::conversion::blocks::gui::has_selection_sequence_buttons(gui) {
                r#"        @Override
        public void removed() {
            if (this.minecraft != null && this.minecraft.gameMode != null) {
                this.minecraft.gameMode.handleInventoryButtonClick(this.menu.containerId, 9);
            }
            super.removed();
        }
"#
            } else { "" }
        ));
        if gui.texture_path.is_some() {
            body.push_str(&format!(
                "            graphics.blit(TEXTURE_{}, this.leftPos, this.topPos, 0, 0, this.imageWidth, this.imageHeight);\n",
                java_field_name(&gui.key, "GUI")
            ));
        } else {
            body.push_str("            graphics.fill(this.leftPos, this.topPos, this.leftPos + this.imageWidth, this.topPos + this.imageHeight, 0xFF202020);\n");
        }
        if let Some(sync) = grid_sync {
            if gui.texture_path.is_some() {
                let texture_name = format!("TEXTURE_{}", java_field_name(&gui.key, "GUI"));
                let mut grid_render = String::new();
                for row in 0..sync.board_rows {
                    for column in 0..sync.board_columns {
                        let index = sync.board_field_start + row * sync.board_columns + column;
                        let x = sync.board_x + column as i32 * (sync.cell_width + sync.cell_gap_x);
                        let y = sync.board_y + row as i32 * (sync.cell_height + sync.cell_gap_y);
                        grid_render.push_str(&format!(
                            "            this.renderGridShape(graphics, this.menu.getGridData({index}), this.leftPos + {x}, this.topPos + {y});\n"
                        ));
                    }
                }
                for ordinal in 0..2 {
                    let (x, y) = sync.next_piece_positions[ordinal];
                    let field = sync.next_piece_fields[ordinal];
                    grid_render.push_str(&format!(
                        "            this.renderGridShape(graphics, this.menu.getGridData({field}), this.leftPos + {x}, this.topPos + {y});\n"
                    ));
                }
                let (progress_x, progress_y) = sync.progress_position;
                let (progress_w, progress_h) = sync.progress_size;
                grid_render.push_str(&format!(
                    "            for (int progress = 0; progress < Math.max(0, this.menu.getGridData({field})); progress++) graphics.blit({texture_name}, this.leftPos + {progress_x} + progress * {stride}, this.topPos + {progress_y}, {texture_x}, {texture_y}, {progress_w}, {progress_h});\n",
                    field = sync.progress_field,
                    stride = progress_w + sync.progress_gap,
                    texture_x = sync.progress_texture.0,
                    texture_y = sync.progress_texture.1
                ));
                body.push_str(&grid_render);
                let shape_cases = sync.shapes.iter().map(|shape| format!(
                    "            case {} -> graphics.blit({}, x, y, {}, {}, {}, {});\n",
                    shape.id, texture_name, shape.texture_x, shape.texture_y, sync.cell_width, sync.cell_height
                )).collect::<String>();
                body.push_str(&format!(
                    "        }}\n\n        private void renderGridShape(GuiGraphics graphics, int shape, int x, int y) {{\n            switch (shape) {{\n{shape_cases}            default -> {{}}\n            }}\n        }}\n"
                ));
            }
            let shape_check = sync.shapes.iter().map(|shape| format!("currentShape == {}", shape.id))
                .collect::<Vec<_>>().join(" || ");
            let mut click_cells = String::new();
            for row in 0..sync.board_rows {
                for column in 0..sync.board_columns {
                    let index = row * sync.board_columns + column;
                    let x = sync.board_x + column as i32 * (sync.cell_width + sync.cell_gap_x);
                    let y = sync.board_y + row as i32 * (sync.cell_height + sync.cell_gap_y);
                    click_cells.push_str(&format!(
                        r#"            if (mouseX >= this.leftPos + {x} && mouseX <= this.leftPos + {right}
                    && mouseY >= this.topPos + {y} && mouseY <= this.topPos + {bottom}) {{
                int currentShape = this.menu.getGridData({field});
                if (!({shape_check})) {{
                    this.minecraft.gameMode.handleInventoryButtonClick(this.menu.containerId, {index});
                    return true;
                }}
            }}
"#,
                        x = x, right = x + sync.cell_width,
                        y = y, bottom = y + sync.cell_height,
                        field = sync.board_field_start + index,
                        shape_check = if shape_check.is_empty() { "false" } else { shape_check.as_str() },
                        index = index
                    ));
                }
            }
            body.push_str(&format!(
                r#"
        @Override
        public boolean mouseClicked(double mouseX, double mouseY, int button) {{
            if (button == 0 && this.minecraft != null && this.minecraft.gameMode != null) {{
{click_cells}            }}
            return super.mouseClicked(mouseX, mouseY, button);
        }}
"#,
                click_cells = click_cells
            ));
        }
        body.push_str("        }\n    }\n");
    }
    body.push_str("}\n");
    body
}

#[cfg(test)]
mod recovery_command_tests {
    use super::*;
    use crate::conversion::blocks::gui::{NativeGuiButton, NativeGuiSlot};

    fn detached_gui(key: &str) -> NativeGuiPlan {
        NativeGuiPlan {
            key: key.to_owned(),
            source_gui_id: "test".to_owned(),
            source_handler_class: "GuiHandler".to_owned(),
            source_screen_class: "TestScreen".to_owned(),
            source_menu_class: "TestMenu".to_owned(),
            source_path: "GuiHandler.java".to_owned(),
            texture_path: None,
            image_width: 176,
            image_height: 166,
            slots: vec![NativeGuiSlot { index: 0, x: 8, y: 8, is_output: false, is_fuel: false }],
            buttons: vec![NativeGuiButton { id: 0, x: 0, y: 0, width: 16, height: 16, packet_class: String::new() }],
            associated_blocks: Vec::new(),
            associated_items: Vec::new(),
            requires_sneaking: false,
            requires_not_sneaking: false,
            item_potion_effects: None,
            warnings: Vec::new(),
        }
    }

    #[test]
    fn unifies_lost_infinity_gui_and_cthulhu_fight_commands() {
        let guis = vec![detached_gui("cthulhu_spawner"), detached_gui("ancient_map")];
        let java = generate_gui_recovery_commands_java(
            "com.example", "lostinfinity", &guis, Some("lostinfinity:cthulhu")
        );
        for expected in [
            "Commands.literal(\"lostinfinity\")",
            "Commands.literal(\"gui\")",
            "Commands.argument(\"gui\", StringArgumentType.word())",
            "SharedSuggestionProvider.suggest(new String[] {\"cthulhu_spawner\", \"ancient_map\"}",
            "case \"cthulhu_spawner\"",
            "case \"ancient_map\"",
            "Commands.literal(\"CthulhuFight\")",
            "Commands.literal(\"cthulhufight\")",
            "ModEntities.ENTITY_CTHULHU.get().create(level)",
            "CthulhuBossEvents.beginCommandFight(level, boss)",
            "Heightmap.Types.MOTION_BLOCKING_NO_LEAVES",
        ] {
            assert!(java.contains(expected), "unified Lost Infinity command output lacks {expected}");
        }
        assert!(!java.contains("lostinfinity_gui"));
        assert!(!java.contains("cthulhu_spawner_gui"));
    }

    #[test]
    fn generates_gui_only_root_without_a_cthulhu_entity() {
        let guis = vec![detached_gui("ancient_map")];
        let java = generate_gui_recovery_commands_java(
            "com.example", "lostinfinity", &guis, None
        );
        assert!(java.contains("Commands.literal(\"lostinfinity\")"));
        assert!(java.contains("Commands.literal(\"gui\")"));
        assert!(java.contains("case \"ancient_map\""));
        assert!(!java.contains("CthulhuFight"));
        assert!(!java.contains("ModEntities.ENTITY_CTHULHU"));
    }
}

