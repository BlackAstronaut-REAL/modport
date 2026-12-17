//! NeoForge 1.21.1 server/client runtime for source-recovered Head Hunter tracking.

use crate::conversion::combat::plan::NativeRightClickTrueDamageRule;
use crate::targets::neoforge::v1_21_1::runtime::java::java_string_literal;

pub fn generate_headhunter_tracker_java(
    package: &str,
    mod_id: &str,
    rules: &[NativeRightClickTrueDamageRule],
) -> String {
    let items = rules.iter().filter(|rule| rule.track_players_while_held)
        .map(|rule| format!(
            "ResourceLocation.fromNamespaceAndPath({}, {})",
            java_string_literal(mod_id),
            java_string_literal(&rule.registry_name)
        ))
        .collect::<Vec<_>>().join(", ");
    format!(r#"package {package}.combat;

import java.util.Map;
import java.util.UUID;
import java.util.concurrent.ConcurrentHashMap;
import io.netty.buffer.ByteBuf;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.network.codec.ByteBufCodecs;
import net.minecraft.network.codec.StreamCodec;
import net.minecraft.network.protocol.common.custom.CustomPacketPayload;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.entity.player.Player;
import net.neoforged.neoforge.network.PacketDistributor;
import net.neoforged.neoforge.network.handling.IPayloadContext;
import net.neoforged.neoforge.network.registration.PayloadRegistrar;
import net.neoforged.neoforge.network.event.RegisterPayloadHandlersEvent;
import net.neoforged.neoforge.event.tick.PlayerTickEvent;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import {package}.NeoForgeMod;

/** Server-side location feed for source-detected held player trackers. */
public final class HeadHunterTracker {{
    private static final java.util.List<ResourceLocation> TRACKER_ITEMS = java.util.List.of(
        {items}
    );
    private static final Map<UUID, Marker> POSITIONS = new ConcurrentHashMap<>();

    public record Marker(String name, double x, double y, double z) {{}}

    public record PositionPayload(String playerUuid, String playerName,
        double x, double y, double z, boolean clear) implements CustomPacketPayload {{
        public static final CustomPacketPayload.Type<PositionPayload> TYPE =
            new CustomPacketPayload.Type<>(ResourceLocation.fromNamespaceAndPath(
                "{mod_id}", "headhunter_position"
            ));
        public static final StreamCodec<ByteBuf, PositionPayload> STREAM_CODEC =
            StreamCodec.composite(
                ByteBufCodecs.STRING_UTF8, PositionPayload::playerUuid,
                ByteBufCodecs.STRING_UTF8, PositionPayload::playerName,
                ByteBufCodecs.DOUBLE, PositionPayload::x,
                ByteBufCodecs.DOUBLE, PositionPayload::y,
                ByteBufCodecs.DOUBLE, PositionPayload::z,
                ByteBufCodecs.BOOL, PositionPayload::clear,
                PositionPayload::new
            );

        @Override
        public CustomPacketPayload.Type<? extends CustomPacketPayload> type() {{
            return TYPE;
        }}
    }}

    private HeadHunterTracker() {{}}

    public static Map<UUID, Marker> positions() {{
        return Map.copyOf(POSITIONS);
    }}

    public static void handle(PositionPayload payload, IPayloadContext context) {{
        context.enqueueWork(() -> {{
            if (payload.clear()) {{
                POSITIONS.clear();
            }} else {{
                try {{
                    POSITIONS.put(UUID.fromString(payload.playerUuid()),
                        new Marker(payload.playerName(), payload.x(), payload.y(), payload.z()));
                }} catch (IllegalArgumentException ignored) {{
                    // Ignore malformed or stale player identifiers.
                }}
            }}
        }});
    }}

    private static boolean holdsTracker(Player player) {{
        return isTracker(player.getMainHandItem()) || isTracker(player.getOffhandItem());
    }}

    private static boolean isTracker(ItemStack stack) {{
        if (stack.isEmpty()) return false;
        ResourceLocation id = BuiltInRegistries.ITEM.getKey(stack.getItem());
        return id != null && TRACKER_ITEMS.contains(id);
    }}

    @EventBusSubscriber(modid = NeoForgeMod.MOD_ID, bus = EventBusSubscriber.Bus.MOD)
    public static final class PayloadRegistration {{
        private PayloadRegistration() {{}}

        @SubscribeEvent
        public static void register(RegisterPayloadHandlersEvent event) {{
            PayloadRegistrar registrar = event.registrar("1");
            registrar.playToClient(PositionPayload.TYPE, PositionPayload.STREAM_CODEC,
                HeadHunterTracker::handle);
        }}
    }}

    @EventBusSubscriber(modid = NeoForgeMod.MOD_ID)
    public static final class ServerEvents {{
        private ServerEvents() {{}}

        @SubscribeEvent
        public static void onPlayerTick(PlayerTickEvent.Post event) {{
            if (!(event.getEntity() instanceof ServerPlayer viewer) || !holdsTracker(viewer)) return;
            if (viewer.tickCount % 4 != 0 || viewer.getServer() == null) return;
            PacketDistributor.sendToPlayer(viewer,
                new PositionPayload("", "", 0.0D, 0.0D, 0.0D, true));
            for (ServerPlayer target : viewer.getServer().getPlayerList().getPlayers()) {{
                if (target == viewer) continue;
                PacketDistributor.sendToPlayer(viewer, new PositionPayload(
                    target.getUUID().toString(), target.getGameProfile().getName(),
                    target.getX(), target.getY(), target.getZ(), false
                ));
            }}
        }}
    }}
}}
"#,
        items=if items.is_empty() { "        // No tracked items.".to_owned() } else { items }
    )
}

pub fn generate_headhunter_tracker_client_java(
    package: &str,
    mod_id: &str,
    rules: &[NativeRightClickTrueDamageRule],
) -> String {
    let items = rules.iter().filter(|rule| rule.track_players_while_held)
        .map(|rule| format!(
            "ResourceLocation.fromNamespaceAndPath({}, {})",
            java_string_literal(mod_id),
            java_string_literal(&rule.registry_name)
        ))
        .collect::<Vec<_>>().join(", ");
    format!(r#"package {package}.combat;

import java.util.List;
import net.minecraft.client.Minecraft;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.util.Mth;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.neoforged.api.distmarker.Dist;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.client.event.RenderGuiEvent;
import {package}.NeoForgeMod;

/** Compact directional HUD for players reported by the held tracker. */
@EventBusSubscriber(modid = NeoForgeMod.MOD_ID, value = Dist.CLIENT)
public final class HeadHunterTrackerClient {{
    private static final List<ResourceLocation> TRACKER_ITEMS = List.of(
        {items}
    );

    private HeadHunterTrackerClient() {{}}

    private static boolean holdsTracker(Player player) {{
        return isTracker(player.getMainHandItem()) || isTracker(player.getOffhandItem());
    }}

    private static boolean isTracker(ItemStack stack) {{
        if (stack.isEmpty()) return false;
        ResourceLocation id = BuiltInRegistries.ITEM.getKey(stack.getItem());
        return id != null && TRACKER_ITEMS.contains(id);
    }}

    @SubscribeEvent
    public static void render(RenderGuiEvent.Post event) {{
        Minecraft minecraft = Minecraft.getInstance();
        Player viewer = minecraft.player;
        if (viewer == null) return;
        if (!holdsTracker(viewer)) return;

        var graphics = event.getGuiGraphics();
        int width = graphics.guiWidth();
        int height = graphics.guiHeight();
        int centerX = width / 2;
        int centerY = height / 2;
        int index = 0;
        for (HeadHunterTracker.Marker marker : HeadHunterTracker.positions().values()) {{
            double dx = marker.x() - viewer.getX();
            double dy = marker.y() + 1.0D - viewer.getEyeY();
            double dz = marker.z() - viewer.getZ();
            double horizontal = Math.sqrt(dx * dx + dz * dz);
            double distance = Math.sqrt(horizontal * horizontal + dy * dy);
            float bearing = (float)Math.toDegrees(Math.atan2(-dx, dz));
            float relativeYaw = Mth.wrapDegrees(bearing - viewer.getYRot());
            float elevation = (float)Math.toDegrees(Math.atan2(dy, Math.max(0.001D, horizontal)));
            float relativePitch = Mth.wrapDegrees(elevation - viewer.getXRot());
            int x = centerX + (int)(Math.sin(Math.toRadians(relativeYaw)) * (width * 0.44D));
            int y = centerY - (int)(Math.sin(Math.toRadians(relativePitch)) * (height * 0.38D));
            String label = "◎ " + marker.name() + "  " + Math.round(distance) + "m";
            x = Mth.clamp(x, 2, Math.max(2, width - minecraft.font.width(label) - 2));
            y = Mth.clamp(y + index++ * 9, 2, Math.max(2, height - 10));
            graphics.drawString(minecraft.font, label, x, y, 0xFFFF5555, true);
        }}
    }}
}}
"#,
        items=if items.is_empty() { "        // No tracked items.".to_owned() } else { items }
    )
}



/// Generate a normal damage side-effect adapter for effects applied by legacy
/// item hit hooks, without requiring IMaxAttack or a special weapon identifier.
