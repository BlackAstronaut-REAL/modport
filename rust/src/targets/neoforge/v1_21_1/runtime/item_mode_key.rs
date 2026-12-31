//! NeoForge 1.21.1 client-key and serverbound payload runtime for legacy IModeSelect items.

use crate::source::forge::common::items::held_items::LegacyItemModeUpdatePlan;

fn java_string(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
}

pub fn generate_item_mode_key_java(
    package: &str,
    mod_id: &str,
    plans: &[LegacyItemModeUpdatePlan],
) -> Vec<(String, String)> {
    let entries = plans.iter().map(|plan| {
        let id = plan.registry_name.rsplit(':').next().unwrap_or(&plan.registry_name);
        format!(
            "        new Rule(ResourceLocation.fromNamespaceAndPath({}, {}), {}, {}, {}, {})",
            java_string(mod_id),
            java_string(id),
            java_string(&plan.tag),
            plan.integer_mode,
            plan.cycle_limit_tag.as_deref().map(java_string).unwrap_or_else(|| "\"\"".to_owned()),
            plan.cycle_limit.unwrap_or(0)
        )
    }).collect::<Vec<_>>().join(",\n");
    if entries.is_empty() {
        return Vec::new();
    }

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
import {package}.NeoForgeMod;

@EventBusSubscriber(modid = NeoForgeMod.MOD_ID, bus = Bus.MOD)
public record LegacyItemModePayload() implements CustomPacketPayload {{
    public static final Type<LegacyItemModePayload> TYPE = new Type<>(
        ResourceLocation.fromNamespaceAndPath({mod_id}, "legacy_item_mode"));
    public static final StreamCodec<ByteBuf, LegacyItemModePayload> STREAM_CODEC =
        StreamCodec.unit(new LegacyItemModePayload());

    private static final List<Rule> RULES = List.of(
{entries}
    );

    private record Rule(ResourceLocation item, String tag, boolean integerMode, String cycleLimitTag, int cycleLimit) {{}}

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
            for (Rule rule : RULES) {{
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
                        stack.set(DataComponents.CUSTOM_MODEL_DATA, new CustomModelData(nextMode + 1));
                    }} else {{
                        int nextMode = data.getInt(rule.tag()) == 0 ? 1 : 0;
                        data.putInt(rule.tag(), nextMode);
                        stack.set(DataComponents.CUSTOM_MODEL_DATA, new CustomModelData(nextMode + 1));
                    }}
                }} else {{
                    boolean nextMode = !data.getBoolean(rule.tag());
                    data.putBoolean(rule.tag(), nextMode);
                    int visibleMode = data.contains("characters_data")
                        ? data.getInt("characters_data") + 1 : (nextMode ? 2 : 1);
                    stack.set(DataComponents.CUSTOM_MODEL_DATA, new CustomModelData(visibleMode));
                }}
                stack.set(DataComponents.CUSTOM_DATA, CustomData.of(data));
                return;
            }}
        }});
    }}
}}
"#, package=package, mod_id=java_string(mod_id), entries=entries);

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

    vec![
        ("network/LegacyItemModePayload.java".to_owned(), payload),
        ("client/LegacyItemModeKey.java".to_owned(), key),
        ("client/LegacyItemModeClient.java".to_owned(), client),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_serverbound_main_hand_mode_key_runtime_for_boolean_and_integer_modes() {
        let mut plans = vec![
            LegacyItemModeUpdatePlan {
                registry_name: "comet_cannon".to_owned(),
                tag: "firemode_data".to_owned(),
                integer_mode: true,
                cycle_limit_tag: None,
                cycle_limit: None,
            },
            LegacyItemModeUpdatePlan {
                registry_name: "cane_of_venoms".to_owned(),
                tag: "bane_mode".to_owned(),
                integer_mode: false,
                cycle_limit_tag: None,
                cycle_limit: None,
            },
        ];
        plans.push(LegacyItemModeUpdatePlan {
            registry_name: "elementium_bow_mk3".to_owned(),
            tag: "elements_data".to_owned(),
            integer_mode: true,
            cycle_limit_tag: Some("elements_stored".to_owned()),
            cycle_limit: Some(7),
        });
        let generated = generate_item_mode_key_java("com.example", "lostinfinity", &plans);
        assert_eq!(generated.len(), 3);
        let payload = generated.iter().find(|(path, _)| path.contains("Payload"))
            .map(|(_, source)| source).expect("payload source");
        assert!(payload.contains("registrar.playToServer(TYPE, STREAM_CODEC, LegacyItemModePayload::handle)"));
        assert!(payload.contains("player.getMainHandItem()"));
        assert!(payload.contains("new Rule(ResourceLocation.fromNamespaceAndPath(\"lostinfinity\", \"comet_cannon\"), \"firemode_data\", true, \"\", 0)"));
        assert!(payload.contains("new Rule(ResourceLocation.fromNamespaceAndPath(\"lostinfinity\", \"cane_of_venoms\"), \"bane_mode\", false, \"\", 0)"));
        assert!(payload.contains("data.getInt(rule.tag()) == 0 ? 1 : 0"));
        assert!(payload.contains("elementium_bow_mk3"));
        assert!(payload.contains("\"elements_stored\", 7"));
        assert!(payload.contains("int nextMode = data.getInt(rule.tag()) + 1"));
        assert!(payload.contains("if (nextMode >= limit) nextMode = 0;"));
        assert!(payload.contains("data.putInt(rule.cycleLimitTag(), limit);"));
        assert!(payload.contains("if (!data.contains(rule.tag())) data.putInt(rule.tag(), 0);"));
        assert!(payload.contains("data.contains(\"characters_data\")"));
        assert!(payload.contains("new CustomModelData(nextMode + 1)"));
        assert!(payload.contains("data.getInt(\"characters_data\") + 1"));
        assert!(payload.contains("!data.getBoolean(rule.tag())"));
        let key = generated.iter().find(|(path, _)| path.contains("Key.java"))
            .map(|(_, source)| source).expect("key mapping source");
        assert!(key.contains("GLFW.GLFW_KEY_Z"));
        let client = generated.iter().find(|(path, _)| path.contains("Client.java"))
            .map(|(_, source)| source).expect("client tick source");
        assert!(client.contains("while (LegacyItemModeKey.ITEM_MODE.consumeClick())"));
        assert!(client.contains("PacketDistributor.sendToServer(new LegacyItemModePayload())"));
    }
}
