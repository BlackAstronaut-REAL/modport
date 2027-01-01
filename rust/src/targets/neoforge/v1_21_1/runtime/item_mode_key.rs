//! NeoForge 1.21.1 client-key and serverbound payload runtime for legacy IModeSelect items.

use crate::source::forge::common::items::held_items::{LegacyItemModeUpdatePlan, LegacyMarkedBlockActionPlan};

fn java_string(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
}

pub fn generate_item_mode_key_java(
    package: &str,
    mod_id: &str,
    plans: &[LegacyItemModeUpdatePlan],
) -> Vec<(String, String)> {
    generate_item_mode_key_java_with_actions(package, mod_id, plans, &[])
}

pub fn generate_item_mode_key_java_with_actions(
    package: &str,
    mod_id: &str,
    plans: &[LegacyItemModeUpdatePlan],
    actions: &[LegacyMarkedBlockActionPlan],
) -> Vec<(String, String)> {
    let entries = plans.iter().map(|plan| {
        let id = plan.registry_name.rsplit(':').next().unwrap_or(&plan.registry_name);
        format!(
            "        new Rule(ResourceLocation.fromNamespaceAndPath({}, {}), {}, {}, {}, {}, {})",
            java_string(mod_id),
            java_string(id),
            java_string(&plan.tag),
            plan.integer_mode,
            plan.cycle_limit_tag.as_deref().map(java_string).unwrap_or_else(|| "\"\"".to_owned()),
            plan.cycle_limit.unwrap_or(0),
            plan.model_data_offset
        )
    }).collect::<Vec<_>>().join(",\n");
    let action_entries = actions.iter().map(|action| {
        let id = action.registry_name.rsplit(':').next().unwrap_or(&action.registry_name);
        format!(
            "        new ActionRule(ResourceLocation.fromNamespaceAndPath({}, {}))",
            java_string(mod_id), java_string(id)
        )
    }).collect::<Vec<_>>().join(",\n");
    if entries.is_empty() && action_entries.is_empty() {
        return Vec::new();
    }
    let action_import = if actions.is_empty() {
        String::new()
    } else {
        format!("import {package}.combat.LegacyMarkedBlockActions;\n")
    };
    let action_declarations = if actions.is_empty() {
        String::new()
    } else {
        format!(
            "\n    private record ActionRule(ResourceLocation item) {{}}\n    private static final List<ActionRule> ACTION_RULES = List.of(\n{action_entries}\n    );\n"
        )
    };
    let action_dispatch = if actions.is_empty() {
        String::new()
    } else {
        String::from(
            "            for (ActionRule actionRule : ACTION_RULES) {\n                if (!itemId.equals(actionRule.item())) continue;\n                LegacyMarkedBlockActions.detonate(player, stack);\n                return;\n            }\n"
        )
    };

    let payload = format!(r#"package {package}.network;

import io.netty.buffer.ByteBuf;
import java.util.List;
import net.minecraft.core.component.DataComponents;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.network.codec.StreamCodec;
import net.minecraft.network.protocol.common.custom.CustomPacketPayload;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.component.CustomData;
import net.minecraft.world.item.component.CustomModelData;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.fml.common.EventBusSubscriber.Bus;
import net.neoforged.neoforge.network.event.RegisterPayloadHandlersEvent;
import net.neoforged.neoforge.network.handling.IPayloadContext;
import net.neoforged.neoforge.network.registration.PayloadRegistrar;
{action_import}import {package}.NeoForgeMod;

@EventBusSubscriber(modid = NeoForgeMod.MOD_ID, bus = Bus.MOD)
public record LegacyItemModePayload() implements CustomPacketPayload {{
    public static final Type<LegacyItemModePayload> TYPE = new Type<>(
        ResourceLocation.fromNamespaceAndPath({mod_id}, "legacy_item_mode"));
    public static final StreamCodec<ByteBuf, LegacyItemModePayload> STREAM_CODEC =
        StreamCodec.unit(new LegacyItemModePayload());

    private static final List<Rule> RULES = List.of(
{entries}
    );

    private record Rule(ResourceLocation item, String tag, boolean integerMode, String cycleLimitTag,
                        int cycleLimit, int modelDataOffset) {{}}{action_declarations}

    @Override
    public Type<? extends CustomPacketPayload> type() {{
        return TYPE;
    }}

    @SubscribeEvent
    public static void register(final RegisterPayloadHandlersEvent event) {{
        final PayloadRegistrar registrar = event.registrar("1");
        registrar.playToServer(TYPE, STREAM_CODEC, LegacyItemModePayload::handle);
    }}

    private static void handle(final LegacyItemModePayload payload, final IPayloadContext context) {{
        context.enqueueWork(() -> {{
            if (!(context.player() instanceof ServerPlayer player)) return;
            ItemStack stack = player.getMainHandItem();
            if (stack.isEmpty()) return;
            ResourceLocation itemId = BuiltInRegistries.ITEM.getKey(stack.getItem());
            if (itemId == null) return;
{action_dispatch}            for (Rule rule : RULES) {{
                if (!itemId.equals(rule.item())) continue;
                CompoundTag data = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
                if (rule.integerMode()) {{
                    if (!rule.cycleLimitTag().isEmpty() || rule.cycleLimit() > 0) {{
                        int limit = rule.cycleLimit();
                        if (!rule.cycleLimitTag().isEmpty()) {{
                            if (!data.contains(rule.cycleLimitTag()) && limit > 0) {{
                                data.putInt(rule.cycleLimitTag(), limit);
                            }}
                            int stackLimit = data.getInt(rule.cycleLimitTag());
                            if (stackLimit > 0) limit = stackLimit;
                        }}
                        if (limit <= 0) return;
                        if (!data.contains(rule.tag())) data.putInt(rule.tag(), 0);
                        int nextMode = data.getInt(rule.tag()) + 1;
                        if (nextMode >= limit) nextMode = 0;
                        data.putInt(rule.tag(), nextMode);
                        stack.set(DataComponents.CUSTOM_MODEL_DATA, new CustomModelData(nextMode + rule.modelDataOffset()));
                    }} else {{
                        int nextMode = data.getInt(rule.tag()) == 0 ? 1 : 0;
                        data.putInt(rule.tag(), nextMode);
                        stack.set(DataComponents.CUSTOM_MODEL_DATA, new CustomModelData(nextMode + rule.modelDataOffset()));
                    }}
                }} else {{
                    boolean nextMode = !data.getBoolean(rule.tag());
                    data.putBoolean(rule.tag(), nextMode);
                    int visibleMode = data.contains("characters_data")
                        ? data.getInt("characters_data") : (nextMode ? 1 : 0);
                    stack.set(DataComponents.CUSTOM_MODEL_DATA, new CustomModelData(visibleMode + rule.modelDataOffset()));
                }}
                stack.set(DataComponents.CUSTOM_DATA, CustomData.of(data));
                return;
            }}
        }});
    }}
}}
"#, package=package, mod_id=java_string(mod_id), entries=entries,
        action_import=action_import, action_declarations=action_declarations,
        action_dispatch=action_dispatch);

    let key = format!(r#"package {package}.client;

import com.mojang.blaze3d.platform.InputConstants;
import net.minecraft.client.KeyMapping;
import net.neoforged.api.distmarker.Dist;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.fml.common.EventBusSubscriber.Bus;
import net.neoforged.neoforge.client.event.RegisterKeyMappingsEvent;
import org.lwjgl.glfw.GLFW;
import {package}.NeoForgeMod;

@EventBusSubscriber(modid = NeoForgeMod.MOD_ID, value = Dist.CLIENT, bus = Bus.MOD)
public final class LegacyItemModeKey {{
    public static final KeyMapping ITEM_MODE = new KeyMapping(
        "key.{mod_id}.item_mode.desc",
        InputConstants.Type.KEYSYM,
        GLFW.GLFW_KEY_Z,
        "key.{mod_id}.category"
    );

    private LegacyItemModeKey() {{}}

    @SubscribeEvent
    public static void registerKeyMappings(final RegisterKeyMappingsEvent event) {{
        event.register(ITEM_MODE);
    }}
}}
"#, package=package, mod_id=mod_id);

    let client = format!(r#"package {package}.client;

import net.neoforged.api.distmarker.Dist;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.client.event.ClientTickEvent;
import net.neoforged.neoforge.network.PacketDistributor;
import {package}.NeoForgeMod;
import {package}.network.LegacyItemModePayload;

@EventBusSubscriber(modid = NeoForgeMod.MOD_ID, value = Dist.CLIENT)
public final class LegacyItemModeClient {{
    private LegacyItemModeClient() {{}}

    @SubscribeEvent
    public static void onClientTick(final ClientTickEvent.Post event) {{
        while (LegacyItemModeKey.ITEM_MODE.consumeClick()) {{
            PacketDistributor.sendToServer(new LegacyItemModePayload());
        }}
    }}
}}
"#, package=package);

    let mut generated = vec![
        ("network/LegacyItemModePayload.java".to_owned(), payload),
        ("client/LegacyItemModeKey.java".to_owned(), key),
        ("client/LegacyItemModeClient.java".to_owned(), client),
    ];

    if !plans.is_empty() {
    let sync_entries = plans.iter().map(|plan| {
        let id = plan.registry_name.rsplit(':').next().unwrap_or(&plan.registry_name);
        format!(
            "        new Rule(ResourceLocation.fromNamespaceAndPath({}, {}), {}, {}, {}, {}, {})",
            java_string(mod_id), java_string(id), java_string(&plan.tag),
            plan.integer_mode,
            plan.cycle_limit_tag.as_deref().map(java_string).unwrap_or_else(|| "\"\"".to_owned()),
            plan.cycle_limit.unwrap_or(0),
            plan.model_data_offset
        )
    }).collect::<Vec<_>>().join(",\n");
    let sync = format!(r#"package {package}.event;

import java.util.List;
import net.minecraft.core.component.DataComponents;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.component.CustomData;
import net.minecraft.world.item.component.CustomModelData;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.tick.PlayerTickEvent;
import {package}.NeoForgeMod;

/** Initializes the modern model component from persisted legacy item-mode state. */
@EventBusSubscriber(modid = NeoForgeMod.MOD_ID)
public final class LegacyItemModeModelSync {{
    private record Rule(ResourceLocation item, String tag, boolean integerMode,
                        String cycleLimitTag, int cycleLimit, int modelDataOffset) {{}}
    private static final List<Rule> RULES = List.of(
{sync_entries}
    );

    private LegacyItemModeModelSync() {{}}

    @SubscribeEvent
    public static void onPlayerTick(PlayerTickEvent.Post event) {{
        Player player = event.getEntity();
        if (player.level().isClientSide()) return;
        var inventory = player.getInventory();
        for (int slot = 0; slot < inventory.getContainerSize(); slot++) {{
            sync(inventory.getItem(slot));
        }}
    }}

    private static void sync(ItemStack stack) {{
        if (stack.isEmpty()) return;
        ResourceLocation id = BuiltInRegistries.ITEM.getKey(stack.getItem());
        if (id == null) return;
        for (Rule rule : RULES) {{
            if (!rule.item().equals(id)) continue;
            CompoundTag data = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
            boolean dataChanged = false;
            int model;
            if (rule.integerMode()) {{
                if (!data.contains(rule.tag())) {{
                    data.putInt(rule.tag(), 0);
                    dataChanged = true;
                }}
                int mode = Math.max(0, data.getInt(rule.tag()));
                int limit = rule.cycleLimit();
                if (!rule.cycleLimitTag().isEmpty() && data.contains(rule.cycleLimitTag())) {{
                    int storedLimit = data.getInt(rule.cycleLimitTag());
                    if (storedLimit > 0) limit = storedLimit;
                }}
                if (limit > 0) mode = Math.min(mode, limit - 1);
                model = mode + rule.modelDataOffset();
            }} else {{
                if (!data.contains(rule.tag())) {{
                    data.putBoolean(rule.tag(), false);
                    dataChanged = true;
                }}
                model = data.contains("characters_data")
                    ? Math.max(0, data.getInt("characters_data"))
                    : (data.getBoolean(rule.tag()) ? 1 : 0);
                model += rule.modelDataOffset();
            }}
            if (!stack.has(DataComponents.CUSTOM_MODEL_DATA)
                    || !data.contains("modport_mode_model")
                    || data.getInt("modport_mode_model") != model) {{
                stack.set(DataComponents.CUSTOM_MODEL_DATA, new CustomModelData(model));
                data.putInt("modport_mode_model", model);
                dataChanged = true;
            }}
            if (dataChanged) stack.set(DataComponents.CUSTOM_DATA, CustomData.of(data));
            return;
        }}
    }}
}}
"#, package=package, sync_entries=sync_entries);
    generated.push(("event/LegacyItemModeModelSync.java".to_owned(), sync));
    }
    let tooltip_entries = plans.iter().filter(|plan| {
        !plan.mode_tooltip_lines.is_empty()
            || !plan.unpaired_tooltip_lines.is_empty()
            || !plan.paired_tooltip_lines.is_empty()
    }).map(|plan| {
        let item = java_string(&plan.registry_name.rsplit(':').next().unwrap_or(&plan.registry_name));
        let mode_lines = plan.mode_tooltip_lines.iter().map(|lines| {
            format!("List.of({})", lines.iter().map(|line| java_string(line)).collect::<Vec<_>>().join(", "))
        }).collect::<Vec<_>>().join(", ");
        let paired_item = plan.paired_item_registry_name.as_deref()
            .map(|id| format!("ResourceLocation.fromNamespaceAndPath({}, {})",
                java_string(mod_id), java_string(id)))
            .unwrap_or_else(|| "null".to_owned());
        let unpaired = format!("List.of({})", plan.unpaired_tooltip_lines.iter()
            .map(|line| java_string(line)).collect::<Vec<_>>().join(", "));
        let paired = format!("List.of({})", plan.paired_tooltip_lines.iter()
            .map(|line| java_string(line)).collect::<Vec<_>>().join(", "));
        format!(
            "        new Rule(ResourceLocation.fromNamespaceAndPath({}, {}), {}, List.of({}), {}, {}, {})",
            java_string(mod_id), item, java_string(&plan.tag), mode_lines,
            paired_item, unpaired, paired
        )
    }).collect::<Vec<_>>().join(",\n");
    if !tooltip_entries.is_empty() {
        let tooltip = format!(r#"package {package}.client;

import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
import net.minecraft.ChatFormatting;
import net.minecraft.client.Minecraft;
import net.minecraft.core.component.DataComponents;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.network.chat.Component;
import net.minecraft.network.chat.MutableComponent;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.component.CustomData;
import net.neoforged.api.distmarker.Dist;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.entity.player.ItemTooltipEvent;
import {package}.NeoForgeMod;

/** Renders mode and paired-item tooltip branches instead of flattening them into static lore. */
@EventBusSubscriber(modid = NeoForgeMod.MOD_ID, value = Dist.CLIENT)
public final class LegacyItemModeTooltip {{
    private record Rule(ResourceLocation item, String tag, List<List<String>> modeLines,
                        ResourceLocation pairedItem, List<String> unpairedLines,
                        List<String> pairedLines) {{}}
    private static final List<Rule> RULES = List.of(
{tooltip_entries}
    );

    private LegacyItemModeTooltip() {{}}

    private static String plain(String text) {{
        return text.replaceAll("§[0-9A-FK-ORa-fk-or]", "");
    }}

    private static ChatFormatting legacyColor(String line) {{
        for (int index = 0; index + 1 < line.length(); index++) {{
            if (line.charAt(index) != '§') continue;
            switch (Character.toLowerCase(line.charAt(index + 1))) {{
                case '0': return ChatFormatting.BLACK;
                case '1': return ChatFormatting.DARK_BLUE;
                case '2': return ChatFormatting.DARK_GREEN;
                case '3': return ChatFormatting.DARK_AQUA;
                case '4': return ChatFormatting.DARK_RED;
                case '5': return ChatFormatting.DARK_PURPLE;
                case '6': return ChatFormatting.GOLD;
                case '7': return ChatFormatting.GRAY;
                case '8': return ChatFormatting.DARK_GRAY;
                case '9': return ChatFormatting.BLUE;
                case 'a': return ChatFormatting.GREEN;
                case 'b': return ChatFormatting.AQUA;
                case 'c': return ChatFormatting.RED;
                case 'd': return ChatFormatting.LIGHT_PURPLE;
                case 'e': return ChatFormatting.YELLOW;
                case 'f': return ChatFormatting.WHITE;
                default: break;
            }}
        }}
        return null;
    }}

    private static Component legacyComponent(String line) {{
        ChatFormatting color = legacyColor(line);
        MutableComponent component = Component.literal(plain(line));
        return color == null ? component : component.withStyle(color);
    }}

    private static void addLines(List<Component> tooltip, List<String> lines) {{
        for (String line : lines) {{
            tooltip.add(legacyComponent(line));
        }}
    }}

    private static boolean paired(Player player, Rule rule) {{
        if (player == null || rule.pairedItem() == null) return false;
        ResourceLocation main = BuiltInRegistries.ITEM.getKey(player.getMainHandItem().getItem());
        ResourceLocation off = BuiltInRegistries.ITEM.getKey(player.getOffhandItem().getItem());
        return (rule.item().equals(main) && rule.pairedItem().equals(off))
            || (rule.item().equals(off) && rule.pairedItem().equals(main));
    }}

    @SubscribeEvent
    public static void onTooltip(ItemTooltipEvent event) {{
        ItemStack stack = event.getItemStack();
        if (stack.isEmpty()) return;
        ResourceLocation id = BuiltInRegistries.ITEM.getKey(stack.getItem());
        if (id == null) return;
        for (Rule rule : RULES) {{
            if (!rule.item().equals(id)) continue;
            Set<String> dynamicText = new HashSet<>();
            for (List<String> branch : rule.modeLines()) {{
                for (String line : branch) dynamicText.add(plain(line));
            }}
            for (String line : rule.unpairedLines()) dynamicText.add(plain(line));
            for (String line : rule.pairedLines()) dynamicText.add(plain(line));
            List<Component> tooltip = event.getToolTip();
            int insertAt = tooltip.size();
            boolean foundDynamicLine = false;
            for (int index = 0; index < tooltip.size(); index++) {{
                if (!dynamicText.contains(plain(tooltip.get(index).getString()))) continue;
                if (!foundDynamicLine) insertAt = index;
                foundDynamicLine = true;
            }}
            tooltip.removeIf(component -> dynamicText.contains(plain(component.getString())));

            CompoundTag data = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
            List<Component> dynamicLines = new ArrayList<>();
            int mode = data.getInt(rule.tag());
            if (mode >= 0 && mode < rule.modeLines().size()) {{
                addLines(dynamicLines, rule.modeLines().get(mode));
            }}
            if (rule.pairedItem() != null) {{
                Player player = Minecraft.getInstance().player;
                addLines(dynamicLines, paired(player, rule)
                    ? rule.pairedLines() : rule.unpairedLines());
            }}
            tooltip.addAll(Math.min(insertAt, tooltip.size()), dynamicLines);
            return;
        }}
    }}
}}
"#, package=package, tooltip_entries=tooltip_entries);
        generated.push(("client/LegacyItemModeTooltip.java".to_owned(), tooltip));
    }
    generated
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_dynamic_mode_and_paired_tooltip_handler_when_source_branches_exist() {
        let plan = LegacyItemModeUpdatePlan {
            registry_name: "dawn_of_eternity".to_owned(),
            tag: "mode_data".to_owned(),
            integer_mode: true,
            model_data_offset: 1,
            cycle_limit_tag: None,
            cycle_limit: None,
            mode_tooltip_lines: vec![
                vec!["§bCurrent mode: Ascentrum".to_owned()],
                vec!["§bCurrent mode: Restorum".to_owned()],
            ],
            paired_item_registry_name: Some("dusk_of_eternity".to_owned()),
            unpaired_tooltip_lines: vec!["§8Without its twins, the sword feels strangely heavier...".to_owned()],
            paired_tooltip_lines: vec!["§5You can feel their power resonating!".to_owned()],
        };
        let generated = generate_item_mode_key_java("com.example", "lostinfinity", &[plan]);
        assert_eq!(generated.len(), 5);
        let sync = generated.iter().find(|(path, _)| path.ends_with("LegacyItemModeModelSync.java"))
            .map(|(_, source)| source).expect("model component initializer");
        assert!(sync.contains("PlayerTickEvent.Post"));
        assert!(sync.contains("!stack.has(DataComponents.CUSTOM_MODEL_DATA)"));
        assert!(sync.contains("data.getInt(\"modport_mode_model\") != model"));
        assert!(sync.contains("if (dataChanged) stack.set(DataComponents.CUSTOM_DATA, CustomData.of(data))"));
        assert!(sync.contains("new CustomModelData(model)"));
        assert!(sync.contains("model = mode + rule.modelDataOffset()"));
        assert!(sync.contains("model += rule.modelDataOffset()"));

        assert!(sync.contains("new Rule(ResourceLocation.fromNamespaceAndPath(\"lostinfinity\", \"dawn_of_eternity\"), \"mode_data\", true, \"\", 0, 1)"));
        assert!(sync.contains("data.getBoolean(rule.tag()) ? 1 : 0"));
        assert!(sync.contains("Math.max(0, data.getInt(rule.tag()))"));
        let tooltip = generated.iter().find(|(path, _)| path.ends_with("LegacyItemModeTooltip.java"))
            .map(|(_, source)| source).expect("dynamic tooltip source");
        assert!(tooltip.contains("ResourceLocation.fromNamespaceAndPath(\"lostinfinity\", \"dusk_of_eternity\")"));
        assert!(tooltip.contains("List.of(\"§bCurrent mode: Ascentrum\")"));
        assert!(tooltip.contains("rule.modeLines().get(mode)"));
        assert!(tooltip.contains("paired(player, rule)"));
        assert!(tooltip.contains("Without its twins"));
        assert!(tooltip.contains("You can feel their power resonating"));
        assert!(tooltip.contains("tooltip.removeIf(component -> dynamicText.contains(plain(component.getString())))"));
        assert!(tooltip.contains("tooltip.addAll(Math.min(insertAt, tooltip.size()), dynamicLines)"));
        assert!(tooltip.contains("ChatFormatting.AQUA"));
        assert!(tooltip.contains("ChatFormatting.DARK_PURPLE"));
        assert!(tooltip.contains("legacyComponent(line)"));
        assert!(tooltip.contains("MutableComponent component = Component.literal(plain(line))"));
        assert!(tooltip.contains("import net.minecraft.network.chat.MutableComponent;"));
        assert!(!tooltip.contains("withStyle(ChatFormatting.GRAY)"));
    }

    #[test]
    fn synchronizes_mode_models_for_both_paired_eternity_swords() {
        let plans = [
            LegacyItemModeUpdatePlan {
                registry_name: "dawn_of_eternity".to_owned(),
                tag: "mode_data".to_owned(),
                integer_mode: true,
                model_data_offset: 1,
                cycle_limit_tag: None,
                cycle_limit: Some(2),
                mode_tooltip_lines: vec![vec!["Ascentrum".to_owned()], vec!["Restorum".to_owned()]],
                paired_item_registry_name: Some("dusk_of_eternity".to_owned()),
                unpaired_tooltip_lines: vec!["Alone".to_owned()],
                paired_tooltip_lines: vec!["Paired".to_owned()],
            },
            LegacyItemModeUpdatePlan {
                registry_name: "dusk_of_eternity".to_owned(),
                tag: "mode_data".to_owned(),
                integer_mode: true,
                model_data_offset: 1,
                cycle_limit_tag: None,
                cycle_limit: Some(2),
                mode_tooltip_lines: vec![vec!["Harmonic".to_owned()], vec!["Null".to_owned()]],
                paired_item_registry_name: Some("dawn_of_eternity".to_owned()),
                unpaired_tooltip_lines: vec!["Alone".to_owned()],
                paired_tooltip_lines: vec!["Paired".to_owned()],
            },
        ];
        let generated = generate_item_mode_key_java("com.example", "lostinfinity", &plans);
        let sync = generated.iter()
            .find(|(path, _)| path.ends_with("LegacyItemModeModelSync.java"))
            .map(|(_, source)| source)
            .expect("mode model synchronizer");
        assert!(sync.contains(r#""dawn_of_eternity""#), "Dawn needs an inventory mode rule");
        assert!(sync.contains(r#""dusk_of_eternity""#), "Dusk needs an inventory mode rule");
        assert!(sync.contains("for (int slot = 0; slot < inventory.getContainerSize(); slot++)"),
            "offhand and carried stacks must receive the same persisted mode-to-model synchronization");
        assert!(sync.contains("new CustomModelData(model)"));
    }

    #[test]
    fn generates_serverbound_main_hand_mode_key_runtime_for_boolean_and_integer_modes() {
        let mut plans = vec![
            LegacyItemModeUpdatePlan {
                registry_name: "comet_cannon".to_owned(),
                tag: "firemode_data".to_owned(),
                integer_mode: true,
                model_data_offset: 0,
                cycle_limit_tag: None,
                cycle_limit: None,
                mode_tooltip_lines: Vec::new(),
                paired_item_registry_name: None,
                unpaired_tooltip_lines: Vec::new(),
                paired_tooltip_lines: Vec::new(),
            },
            LegacyItemModeUpdatePlan {
                registry_name: "cane_of_venoms".to_owned(),
                tag: "bane_mode".to_owned(),
                integer_mode: false,
                model_data_offset: 0,
                cycle_limit_tag: None,
                cycle_limit: None,
                mode_tooltip_lines: Vec::new(),
                paired_item_registry_name: None,
                unpaired_tooltip_lines: Vec::new(),
                paired_tooltip_lines: Vec::new(),
            },
        ];
        for (registry_name, limit) in [
            ("elementium_bow_mk1", 4),
            ("elementium_bow_mk2", 5),
        ] {
            plans.push(LegacyItemModeUpdatePlan {
                registry_name: registry_name.to_owned(),
                tag: "elements_data".to_owned(),
                integer_mode: true,
                model_data_offset: 0,
                cycle_limit_tag: Some("elements_stored".to_owned()),
                cycle_limit: Some(limit),
                mode_tooltip_lines: Vec::new(),
                paired_item_registry_name: None,
                unpaired_tooltip_lines: Vec::new(),
                paired_tooltip_lines: Vec::new(),
            });
        }
        plans.push(LegacyItemModeUpdatePlan {
            registry_name: "elementium_bow_mk3".to_owned(),
            tag: "elements_data".to_owned(),
            integer_mode: true,
            model_data_offset: 0,
            cycle_limit_tag: Some("elements_stored".to_owned()),
            cycle_limit: Some(7),
            mode_tooltip_lines: Vec::new(),
            paired_item_registry_name: None,
            unpaired_tooltip_lines: Vec::new(),
            paired_tooltip_lines: Vec::new(),
        });
        let generated = generate_item_mode_key_java("com.example", "lostinfinity", &plans);
        assert_eq!(generated.len(), 4);
        let model_sync = generated.iter().find(|(path, _)| path.ends_with("LegacyItemModeModelSync.java"))
            .map(|(_, source)| source).expect("model component initializer");
        assert!(model_sync.contains("PlayerTickEvent.Post"));
        assert!(model_sync.contains("!stack.has(DataComponents.CUSTOM_MODEL_DATA)"));
        assert!(model_sync.contains("new CustomModelData(model)"));
        assert!(model_sync.contains("data.getBoolean(rule.tag()) ? 1 : 0"));
        assert!(model_sync.contains("String cycleLimitTag, int cycleLimit, int modelDataOffset"));
        assert!(model_sync.contains("data.getInt(rule.cycleLimitTag())"));
        assert!(model_sync.contains("if (limit > 0) mode = Math.min(mode, limit - 1);"));
        let payload = generated.iter().find(|(path, _)| path.contains("Payload"))
            .map(|(_, source)| source).expect("payload source");
        assert!(payload.contains("registrar.playToServer(TYPE, STREAM_CODEC, LegacyItemModePayload::handle)"));
        assert!(payload.contains("player.getMainHandItem()"));
        assert!(payload.contains("new Rule(ResourceLocation.fromNamespaceAndPath(\"lostinfinity\", \"comet_cannon\"), \"firemode_data\", true, \"\", 0, 0)"));
        assert!(payload.contains("new Rule(ResourceLocation.fromNamespaceAndPath(\"lostinfinity\", \"cane_of_venoms\"), \"bane_mode\", false, \"\", 0, 0)"));
        assert!(payload.contains("int nextMode = data.getInt(rule.tag()) == 0 ? 1 : 0"));
        assert!(payload.contains("data.putInt(rule.tag(), nextMode)"));
        assert!(payload.contains("new CustomModelData(nextMode + rule.modelDataOffset())"));
        assert!(payload.contains("boolean nextMode = !data.getBoolean(rule.tag())"));
        assert!(payload.contains("data.putBoolean(rule.tag(), nextMode)"));
        assert!(payload.contains("nextMode ? 1 : 0"));
        assert!(payload.contains("new CustomModelData(visibleMode + rule.modelDataOffset())"));
        for (registry_name, limit) in [
            ("elementium_bow_mk1", 4),
            ("elementium_bow_mk2", 5),
            ("elementium_bow_mk3", 7),
        ] {
            assert!(payload.contains(&format!(
                "\"{registry_name}\"), \"elements_data\", true, \"elements_stored\", {limit}, 0)"
            )));
        }
        assert!(payload.contains("int nextMode = data.getInt(rule.tag()) + 1"));
        assert!(payload.contains("if (nextMode >= limit) nextMode = 0;"));
        assert!(payload.contains("data.putInt(rule.cycleLimitTag(), limit);"));
        assert!(payload.contains("if (!data.contains(rule.tag())) data.putInt(rule.tag(), 0);"));
        assert!(payload.contains("data.contains(\"characters_data\")"));
        assert!(payload.contains("data.getInt(\"characters_data\")"));
        assert!(payload.contains("!data.getBoolean(rule.tag())"));
        let key = generated.iter().find(|(path, _)| path.contains("Key.java"))
            .map(|(_, source)| source).expect("key mapping source");
        assert!(key.contains("GLFW.GLFW_KEY_Z"));
        let client = generated.iter().find(|(path, _)| path.contains("Client.java"))
            .map(|(_, source)| source).expect("client tick source");
        assert!(client.contains("while (LegacyItemModeKey.ITEM_MODE.consumeClick())"));
        assert!(client.contains("PacketDistributor.sendToServer(new LegacyItemModePayload())"));
    }
    #[test]
    fn emits_action_only_mode_key_dispatch_without_inventing_item_mode_state() {
        let action = LegacyMarkedBlockActionPlan {
            registry_name: "nuclear_receiver".to_owned(),
            block_registry_name: "lostinfinity:nuclear_bomb".to_owned(),
            marker_count: 3,
            marker_x_prefix: "BombX".to_owned(),
            marker_y_prefix: "BombY".to_owned(),
            marker_z_prefix: "BombZ".to_owned(),
            marker_sentinel: -10,
            trace_distance: 60,
            placement_cooldown_millis: 150,
            detonation_cooldown_millis: 14_000,
            pull_ticks: 160,
            lifetime_ticks: 200,
            pull_box_radius: 32.0,
            pull_strength: 0.2,
            pull_sound_interval_ticks: 20,
            pull_sound_before_tick: 140,
            blast_box_radius: 60.0,
            blast_inner_radius: 15.0,
            inner_true_damage_multiplier: 2.0,
            outer_max_health_multiplier: 4.0,
            removed_lives: 8,
            placement_sound_registry_name: "minecraft:block.stone.place".to_owned(),
            detonation_sound_registry_name: "lostinfinity:generic_weapon_3".to_owned(),
            pull_sound_registry_name: "lostinfinity:generic_weapon_12".to_owned(),
            blast_sound_registry_name: "lostinfinity:deep_explosion".to_owned(),
        };
        let generated = generate_item_mode_key_java_with_actions(
            "com.example", "lostinfinity", &[], &[action]
        );
        assert_eq!(generated.len(), 3);
        let payload = generated.iter().find(|(path, _)| path.ends_with("LegacyItemModePayload.java"))
            .map(|(_, source)| source).unwrap();
        assert!(payload.contains("import com.example.combat.LegacyMarkedBlockActions;"));
        assert!(payload.contains("new ActionRule(ResourceLocation.fromNamespaceAndPath(\"lostinfinity\", \"nuclear_receiver\"))"));
        assert!(payload.contains("LegacyMarkedBlockActions.detonate(player, stack);"));
        assert!(payload.contains("private static final List<Rule> RULES = List.of("));
        assert!(!generated.iter().any(|(path, _)| path.ends_with("LegacyItemModeModelSync.java")));
    }

}
