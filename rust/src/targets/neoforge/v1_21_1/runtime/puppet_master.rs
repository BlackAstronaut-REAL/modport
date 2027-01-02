//! NeoForge 1.21.1 runtime for the Lost Infinity Puppet Master multiplayer item.

use anyhow::Context;
use std::fs;
use std::path::Path;

fn item_resource_location(id: &str, default_namespace: &str) -> String {
    let (namespace, path) = id.split_once(':').unwrap_or((default_namespace, id));
    format!(
        "ResourceLocation.fromNamespaceAndPath(\"{}\", \"{}\")",
        namespace.replace('\\', "\\\\").replace('"', "\\\""),
        path.replace('\\', "\\\\").replace('"', "\\\""),
    )
}

pub fn generate_puppet_master_events_java(package: &str, mod_id: &str, item_id: &str) -> String {
    let item = item_resource_location(item_id, mod_id);
    format!(r#"package {package}.combat;

import io.netty.buffer.ByteBuf;
import java.util.Map;
import java.util.Optional;
import java.util.UUID;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.atomic.AtomicLong;
import net.minecraft.core.particles.ParticleTypes;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.network.codec.ByteBufCodecs;
import net.minecraft.network.codec.StreamCodec;
import net.minecraft.network.protocol.common.custom.CustomPacketPayload;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.sounds.SoundEvent;
import net.minecraft.sounds.SoundSource;
import net.minecraft.world.InteractionResult;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.phys.AABB;
import net.minecraft.world.phys.HitResult;
import net.minecraft.world.phys.Vec3;
import net.minecraft.world.level.ClipContext;
import net.neoforged.bus.api.ICancellableEvent;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.fml.common.EventBusSubscriber.Bus;
import net.neoforged.neoforge.event.entity.living.LivingDeathEvent;
import net.neoforged.neoforge.event.entity.player.PlayerEvent;
import net.neoforged.neoforge.event.entity.player.PlayerInteractEvent;
import net.neoforged.neoforge.event.tick.PlayerTickEvent;
import net.neoforged.neoforge.network.PacketDistributor;
import net.neoforged.neoforge.network.event.RegisterPayloadHandlersEvent;
import net.neoforged.neoforge.network.handling.IPayloadContext;
import net.neoforged.neoforge.network.registration.PayloadRegistrar;
import {package}.NeoForgeMod;

@EventBusSubscriber(modid = NeoForgeMod.MOD_ID)
public final class PuppetMasterEvents {{
    public static final int NONE = 0;
    public static final int CONTROLLED = 1;
    public static final int CONTROLLING = 2;
    private static final ResourceLocation ITEM = {item_id};
    private static final Map<UUID, UUID> TARGETS_BY_CONTROLLER = new ConcurrentHashMap<>();
    private static final Map<UUID, UUID> CONTROLLERS_BY_TARGET = new ConcurrentHashMap<>();
    private static final Map<UUID, Long> SESSIONS_BY_PLAYER = new ConcurrentHashMap<>();
    private static final AtomicLong NEXT_SESSION_ID = new AtomicLong();

    // Client state is kept here to avoid client-only references on dedicated servers.
    private static volatile int clientState = NONE;
    private static volatile long clientSessionId;
    private static volatile long clientLatestSessionId;
    private static volatile UUID clientCounterpartId;
    private static volatile float clientForward;
    private static volatile float clientSide;
    private static volatile float clientYaw;
    private static volatile float clientPitch;
    private static volatile boolean clientJump;
    private static volatile boolean clientSneak;

    public static int clientState() {{ return clientState; }}
    public static long clientSessionId() {{ return clientSessionId; }}
    public static UUID clientCounterpartId() {{ return clientCounterpartId; }}
    public static float clientForward() {{ return clientForward; }}
    public static float clientSide() {{ return clientSide; }}
    public static float clientYaw() {{ return clientYaw; }}
    public static float clientPitch() {{ return clientPitch; }}
    public static boolean clientJump() {{ return clientJump; }}
    public static boolean clientSneak() {{ return clientSneak; }}

    private static void clearClientInput() {{
        clientForward = 0.0F;
        clientSide = 0.0F;
        clientYaw = 0.0F;
        clientPitch = 0.0F;
        clientJump = false;
        clientSneak = false;
    }}

    public static void resetClientState() {{
        clientState = NONE;
        clientSessionId = 0L;
        clientLatestSessionId = 0L;
        clientCounterpartId = null;
        clearClientInput();
    }}

    private static void applyClientState(StatePayload payload) {{
        int state = payload.state();
        long sessionId = payload.sessionId();
        if (state < NONE || state > CONTROLLING) return;

        if (state == NONE) {{
            if (sessionId == 0L || clientSessionId != sessionId) return;
            clientState = NONE;
            clientSessionId = 0L;
            clientCounterpartId = null;
            clearClientInput();
            return;
        }}

        if (sessionId <= 0L || sessionId <= clientLatestSessionId) return;
        clientLatestSessionId = sessionId;
        clientSessionId = sessionId;
        clientState = state;
        clientCounterpartId = payload.pairedPlayerId().isBlank()
            ? null : UUID.fromString(payload.pairedPlayerId());
        if (state == CONTROLLED) clearClientInput();
    }}

    private static void applyTargetInput(TargetInputPayload payload) {{
        if (clientState != CONTROLLED || payload.sessionId() != clientSessionId) return;
        clientForward = Math.max(-1.0F, Math.min(1.0F, payload.forward()));
        clientSide = Math.max(-1.0F, Math.min(1.0F, payload.side()));
        clientYaw = payload.yaw();
        clientPitch = Math.max(-90.0F, Math.min(90.0F, payload.pitch()));
        clientJump = payload.jump();
        clientSneak = payload.sneak();
    }}

    private PuppetMasterEvents() {{}}

    // Keep packet codecs within StreamCodec.composite's supported arity by grouping
    // the five movement/session fields and the two button flags into separate values.
    private record InputMovement(long sessionId, float forward, float side, float yaw, float pitch) {{}}
    private record InputButtons(boolean jump, boolean sneak) {{}}

    private static final StreamCodec<ByteBuf, InputMovement> INPUT_MOVEMENT_CODEC =
        StreamCodec.composite(
            ByteBufCodecs.VAR_LONG, InputMovement::sessionId,
            ByteBufCodecs.FLOAT, InputMovement::forward,
            ByteBufCodecs.FLOAT, InputMovement::side,
            ByteBufCodecs.FLOAT, InputMovement::yaw,
            ByteBufCodecs.FLOAT, InputMovement::pitch,
            InputMovement::new
        );

    private static final StreamCodec<ByteBuf, InputButtons> INPUT_BUTTONS_CODEC =
        StreamCodec.composite(
            ByteBufCodecs.BOOL, InputButtons::jump,
            ByteBufCodecs.BOOL, InputButtons::sneak,
            InputButtons::new
        );

    public record StatePayload(int state, long sessionId, String pairedPlayerId) implements CustomPacketPayload {{
        public static final Type<StatePayload> TYPE = new Type<>(
            ResourceLocation.fromNamespaceAndPath("{mod_id}", "puppet_state"));
        public static final StreamCodec<ByteBuf, StatePayload> STREAM_CODEC = StreamCodec.composite(
            ByteBufCodecs.VAR_INT, StatePayload::state,
            ByteBufCodecs.VAR_LONG, StatePayload::sessionId,
            ByteBufCodecs.STRING_UTF8, StatePayload::pairedPlayerId,
            StatePayload::new
        );
        @Override public Type<? extends CustomPacketPayload> type() {{ return TYPE; }}
    }}

    public record ControllerInputPayload(long sessionId, float forward, float side,
        float yaw, float pitch, boolean jump, boolean sneak)
        implements CustomPacketPayload {{
        public static final Type<ControllerInputPayload> TYPE = new Type<>(
            ResourceLocation.fromNamespaceAndPath("{mod_id}", "puppet_controller_input"));
        public static final StreamCodec<ByteBuf, ControllerInputPayload> STREAM_CODEC =
            StreamCodec.composite(
                INPUT_MOVEMENT_CODEC,
                payload -> new InputMovement(payload.sessionId(), payload.forward(),
                    payload.side(), payload.yaw(), payload.pitch()),
                INPUT_BUTTONS_CODEC,
                payload -> new InputButtons(payload.jump(), payload.sneak()),
                (movement, buttons) -> new ControllerInputPayload(
                    movement.sessionId(), movement.forward(), movement.side(),
                    movement.yaw(), movement.pitch(), buttons.jump(), buttons.sneak())
            );
        @Override public Type<? extends CustomPacketPayload> type() {{ return TYPE; }}
    }}

    public record TargetInputPayload(long sessionId, float forward, float side,
        float yaw, float pitch, boolean jump, boolean sneak)
        implements CustomPacketPayload {{
        public static final Type<TargetInputPayload> TYPE = new Type<>(
            ResourceLocation.fromNamespaceAndPath("{mod_id}", "puppet_target_input"));
        public static final StreamCodec<ByteBuf, TargetInputPayload> STREAM_CODEC =
            StreamCodec.composite(
                INPUT_MOVEMENT_CODEC,
                payload -> new InputMovement(payload.sessionId(), payload.forward(),
                    payload.side(), payload.yaw(), payload.pitch()),
                INPUT_BUTTONS_CODEC,
                payload -> new InputButtons(payload.jump(), payload.sneak()),
                (movement, buttons) -> new TargetInputPayload(
                    movement.sessionId(), movement.forward(), movement.side(),
                    movement.yaw(), movement.pitch(), buttons.jump(), buttons.sneak())
            );
        @Override public Type<? extends CustomPacketPayload> type() {{ return TYPE; }}
    }}

    @EventBusSubscriber(modid = NeoForgeMod.MOD_ID, bus = Bus.MOD)
    public static final class PayloadRegistration {{
        private PayloadRegistration() {{}}
        @SubscribeEvent
        public static void register(RegisterPayloadHandlersEvent event) {{
            PayloadRegistrar registrar = event.registrar("1");
            registrar.playToClient(StatePayload.TYPE, StatePayload.STREAM_CODEC, PuppetMasterEvents::handleState);
            registrar.playToClient(TargetInputPayload.TYPE, TargetInputPayload.STREAM_CODEC, PuppetMasterEvents::handleTargetInput);
            registrar.playToServer(ControllerInputPayload.TYPE, ControllerInputPayload.STREAM_CODEC, PuppetMasterEvents::handleControllerInput);
        }}
    }}

    private static void handleState(StatePayload payload, IPayloadContext context) {{
        context.enqueueWork(() -> applyClientState(payload));
    }}

    private static void handleTargetInput(TargetInputPayload payload, IPayloadContext context) {{
        context.enqueueWork(() -> applyTargetInput(payload));
    }}

    private static void handleControllerInput(ControllerInputPayload payload, IPayloadContext context) {{
        context.enqueueWork(() -> {{
            if (!(context.player() instanceof ServerPlayer controller)) return;
            UUID controllerId = controller.getUUID();
            Long session = SESSIONS_BY_PLAYER.get(controllerId);
            if (session == null || session.longValue() != payload.sessionId()) return;
            if (!controller.isAlive() || !holdingItem(controller)) {{
                endPair(controllerId);
                return;
            }}
            if (!Float.isFinite(payload.forward()) || !Float.isFinite(payload.side())
                || !Float.isFinite(payload.yaw()) || !Float.isFinite(payload.pitch())) return;

            UUID targetId = TARGETS_BY_CONTROLLER.get(controllerId);
            if (targetId == null || controller.getServer() == null) return;
            Long targetSession = SESSIONS_BY_PLAYER.get(targetId);
            if (targetSession == null || !targetSession.equals(session)
                || !controllerId.equals(CONTROLLERS_BY_TARGET.get(targetId))) {{
                endPair(controllerId);
                return;
            }}
            ServerPlayer target = controller.getServer().getPlayerList().getPlayer(targetId);
            if (target == null || !target.isAlive() || target.level() != controller.level()) {{
                endPair(controllerId);
                return;
            }}
            float forward = Math.max(-1.0F, Math.min(1.0F, payload.forward()));
            float side = Math.max(-1.0F, Math.min(1.0F, payload.side()));
            float yaw = payload.yaw();
            float pitch = Math.max(-90.0F, Math.min(90.0F, payload.pitch()));
            target.setYRot(yaw);
            target.setXRot(pitch);
            target.setYHeadRot(yaw);
            target.setYBodyRot(yaw);
            PacketDistributor.sendToPlayer(target, new TargetInputPayload(
                session, forward, side, yaw, pitch, payload.jump(), payload.sneak()));
        }});
    }}

    private static boolean isItem(ItemStack stack) {{
        return !stack.isEmpty() && ITEM.equals(BuiltInRegistries.ITEM.getKey(stack.getItem()));
    }}

    private static boolean holdingItem(Player player) {{
        return isItem(player.getMainHandItem()) || isItem(player.getOffhandItem());
    }}

    public static boolean isPuppetMaster(ItemStack stack) {{
        return isItem(stack);
    }}

    private static void sendState(ServerPlayer player, int state, long sessionId, UUID pairedPlayerId) {{
        PacketDistributor.sendToPlayer(player, new StatePayload(
            state, sessionId, pairedPlayerId == null ? "" : pairedPlayerId.toString()));
    }}

    private static void sound(ServerPlayer player, String id, float volume) {{
        SoundEvent event = BuiltInRegistries.SOUND_EVENT.get(
            ResourceLocation.fromNamespaceAndPath("{mod_id}", id));
        if (event != null) player.level().playSound(null, player.blockPosition(), event, SoundSource.PLAYERS, volume, 1.0F);
    }}

    private static ServerPlayer online(UUID id) {{
        var server = net.neoforged.neoforge.server.ServerLifecycleHooks.getCurrentServer();
        return server == null ? null : server.getPlayerList().getPlayer(id);
    }}

    /** Release the matching pair and invalidate its session on both clients. */
    private static void endPair(UUID id) {{
        long sessionId = SESSIONS_BY_PLAYER.getOrDefault(id, 0L);
        UUID targetId = TARGETS_BY_CONTROLLER.remove(id);
        UUID controllerId = CONTROLLERS_BY_TARGET.remove(id);
        SESSIONS_BY_PLAYER.remove(id);

        if (targetId != null) {{
            CONTROLLERS_BY_TARGET.remove(targetId, id);
            Long targetSession = SESSIONS_BY_PLAYER.remove(targetId);
            if (sessionId == 0L && targetSession != null) sessionId = targetSession;
            ServerPlayer target = online(targetId);
            if (target != null && sessionId != 0L) sendState(target, NONE, sessionId, null);
        }}
        if (controllerId != null) {{
            TARGETS_BY_CONTROLLER.remove(controllerId, id);
            Long controllerSession = SESSIONS_BY_PLAYER.remove(controllerId);
            if (sessionId == 0L && controllerSession != null) sessionId = controllerSession;
            ServerPlayer controller = online(controllerId);
            if (controller != null && sessionId != 0L) sendState(controller, NONE, sessionId, null);
        }}
        if ((targetId != null || controllerId != null) && sessionId != 0L) {{
            ServerPlayer player = online(id);
            if (player != null) sendState(player, NONE, sessionId, null);
        }}
    }}

    private static ServerPlayer tracePlayer(ServerPlayer player) {{
        Vec3 start = player.getEyePosition();
        Vec3 end = start.add(player.getViewVector(1.0F).scale(60.0D));
        HitResult block = player.level().clip(new ClipContext(
            start, end, ClipContext.Block.COLLIDER, ClipContext.Fluid.NONE, player));
        double nearest = block.getType() == HitResult.Type.MISS
            ? 3600.0D : start.distanceToSqr(block.getLocation());
        AABB search = player.getBoundingBox().expandTowards(end.subtract(start)).inflate(1.0D);
        ServerPlayer result = null;
        for (ServerPlayer candidate : player.level().getEntitiesOfClass(
            ServerPlayer.class, search, other -> other != player && other.isAlive())) {{
            Optional<Vec3> hit = candidate.getBoundingBox().inflate(0.3D).clip(start, end);
            if (hit.isEmpty()) continue;
            double distance = start.distanceToSqr(hit.get());
            if (distance < nearest) {{
                nearest = distance;
                result = candidate;
            }}
        }}
        return result;
    }}

    @SubscribeEvent
    public static void onUseItem(PlayerInteractEvent.RightClickItem event) {{
        Player player = event.getEntity();
        if (player.level().isClientSide) return;
        if (CONTROLLERS_BY_TARGET.containsKey(player.getUUID())) {{
            event.setCanceled(true);
            event.setCancellationResult(InteractionResult.PASS);
            return;
        }}
        if (!isItem(event.getItemStack()) || !(player instanceof ServerPlayer controller)) return;
        ItemStack stack = event.getItemStack();
        var data = stack.getOrDefault(net.minecraft.core.component.DataComponents.CUSTOM_DATA,
            net.minecraft.world.item.component.CustomData.EMPTY).copyTag();
        long now = System.currentTimeMillis();
        if (now - data.getLong("lastUse") <= 50L) return;
        data.putLong("lastUse", now);
        stack.set(net.minecraft.core.component.DataComponents.CUSTOM_DATA,
            net.minecraft.world.item.component.CustomData.of(data));

        ServerPlayer target = tracePlayer(controller);
        if (target == null || target == controller) return;
        UUID previousTarget = TARGETS_BY_CONTROLLER.get(controller.getUUID());
        if (target.getUUID().equals(previousTarget)) return;

        // Each local client has one control state (NONE, CONTROLLED, or CONTROLLING).
        // End both players' existing relationships before creating a new pair so a target
        // cannot remain controller of somebody else while being controlled itself.
        endPair(controller.getUUID());
        endPair(target.getUUID());

        long sessionId = NEXT_SESSION_ID.incrementAndGet();
        if (sessionId == 0L) sessionId = NEXT_SESSION_ID.incrementAndGet();
        SESSIONS_BY_PLAYER.put(controller.getUUID(), sessionId);
        SESSIONS_BY_PLAYER.put(target.getUUID(), sessionId);
        TARGETS_BY_CONTROLLER.put(controller.getUUID(), target.getUUID());
        CONTROLLERS_BY_TARGET.put(target.getUUID(), controller.getUUID());
        sendState(target, CONTROLLED, sessionId, controller.getUUID());
        sendState(controller, CONTROLLING, sessionId, target.getUUID());
        sound(controller, "mind_control", 0.7F);
        sound(target, "entity_possess", 1.5F);
        if (controller.level() instanceof net.minecraft.server.level.ServerLevel level) {{
            level.sendParticles(ParticleTypes.END_ROD, target.getX(),
                target.getY() + target.getBbHeight() + 0.5D, target.getZ(), 1,
                0.0D, 0.0D, 0.0D, 0.0D);
        }}
    }}

    private static void cancelIfControlled(Player player, ICancellableEvent event) {{
        if (CONTROLLERS_BY_TARGET.containsKey(player.getUUID())) event.setCanceled(true);
    }}

    @SubscribeEvent
    public static void onUseBlock(PlayerInteractEvent.RightClickBlock event) {{
        if (!event.getEntity().level().isClientSide) cancelIfControlled(event.getEntity(), event);
    }}

    @SubscribeEvent
    public static void onUseEntity(PlayerInteractEvent.EntityInteract event) {{
        if (!event.getEntity().level().isClientSide) cancelIfControlled(event.getEntity(), event);
    }}

    @SubscribeEvent
    public static void onUseEntityAt(PlayerInteractEvent.EntityInteractSpecific event) {{
        if (!event.getEntity().level().isClientSide) cancelIfControlled(event.getEntity(), event);
    }}

    @SubscribeEvent
    public static void onPlayerTick(PlayerTickEvent.Post event) {{
        if (!(event.getEntity() instanceof ServerPlayer player)) return;

        UUID controlledId = TARGETS_BY_CONTROLLER.get(player.getUUID());
        if (controlledId != null) {{
            ServerPlayer controlled = online(controlledId);
            if (!player.isAlive() || !holdingItem(player) || controlled == null
                || !controlled.isAlive() || controlled.level() != player.level()) {{
                endPair(player.getUUID());
            }} else if (player.tickCount % 1 == 0 && player.level() instanceof net.minecraft.server.level.ServerLevel level) {{
                float rotation = (float)(player.tickCount / 10);
                double x = 1.5D * Math.cos(rotation);
                double z = 1.5D * Math.sin(rotation);
                level.sendParticles(ParticleTypes.WITCH,
                    controlled.getX() + x,
                    controlled.getY() + controlled.getBbHeight() * 0.5D,
                    controlled.getZ() + z,
                    1, 0.0D, 0.0D, 0.0D, 0.0D);
            }}
        }}

        UUID controllerId = CONTROLLERS_BY_TARGET.get(player.getUUID());
        if (controllerId != null) {{
            ServerPlayer controller = online(controllerId);
            if (!player.isAlive() || controller == null || !controller.isAlive()
                || controller.level() != player.level() || !holdingItem(controller)) {{
                endPair(player.getUUID());
            }}
        }}
    }}

    @SubscribeEvent
    public static void onDeath(LivingDeathEvent event) {{
        if (event.getEntity() instanceof ServerPlayer player) endPair(player.getUUID());
    }}

    @SubscribeEvent
    public static void onDimensionChange(PlayerEvent.PlayerChangedDimensionEvent event) {{
        endPair(event.getEntity().getUUID());
    }}

    @SubscribeEvent
    public static void onLogout(PlayerEvent.PlayerLoggedOutEvent event) {{
        endPair(event.getEntity().getUUID());
    }}
}}
"#, package=package, mod_id=mod_id, item_id=item)
}

pub fn generate_puppet_master_client_java(package: &str) -> String {
    format!(r#"package {package}.client;

import net.minecraft.ChatFormatting;
import java.util.UUID;
import net.minecraft.client.Minecraft;
import net.minecraft.client.player.Input;
import net.minecraft.world.entity.Entity;
import net.minecraft.network.chat.Component;
import net.neoforged.api.distmarker.Dist;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.client.event.InputEvent;
import net.neoforged.neoforge.client.event.MovementInputUpdateEvent;
import net.neoforged.neoforge.event.entity.player.ItemTooltipEvent;
import net.neoforged.neoforge.event.entity.player.PlayerInteractEvent;
import net.neoforged.neoforge.client.event.ClientTickEvent;
import net.neoforged.neoforge.network.PacketDistributor;
import {package}.NeoForgeMod;
import {package}.combat.PuppetMasterEvents;
import {package}.combat.PuppetMasterEvents.ControllerInputPayload;

@EventBusSubscriber(modid = NeoForgeMod.MOD_ID, value = Dist.CLIENT)
public final class PuppetMasterClient {{
    private static boolean havePrevious;
    private static int previousState = PuppetMasterEvents.NONE;
    private static long previousSessionId;
    private static float previousForward;
    private static float previousSide;
    private static boolean previousJump;
    private static boolean previousSneak;
    private static float previousYaw;
    private static float previousPitch;
    private static long cameraSessionId;
    private static Entity previousCameraEntity;
    private static long lookSessionId;
    private static boolean haveControllerBodyRotation;
    private static float controllerBodyYaw;
    private static float controllerBodyPitch;
    private static float controlledCameraYaw;
    private static float controlledCameraPitch;

    private PuppetMasterClient() {{}}

    private static void updateControllerCamera() {{
        Minecraft minecraft = Minecraft.getInstance();
        if (minecraft.player == null || minecraft.level == null) {{
            cameraSessionId = 0L;
            previousCameraEntity = null;
            return;
        }}

        int state = PuppetMasterEvents.clientState();
        long sessionId = PuppetMasterEvents.clientSessionId();
        if (state != PuppetMasterEvents.CONTROLLING || sessionId <= 0L) {{
            if (cameraSessionId != 0L) {{
                Entity restore = previousCameraEntity;
                if (restore == null || restore.level() != minecraft.level) restore = minecraft.player;
                minecraft.setCameraEntity(restore);
                previousCameraEntity = null;
                cameraSessionId = 0L;
            }}
            return;
        }}

        if (cameraSessionId != sessionId) {{
            previousCameraEntity = minecraft.getCameraEntity();
            cameraSessionId = sessionId;
        }}
        UUID targetId = PuppetMasterEvents.clientCounterpartId();
        if (targetId == null) return;
        Entity target = minecraft.level.getPlayerByUUID(targetId);
        if (target != null) {{
            if (target != minecraft.getCameraEntity()) minecraft.setCameraEntity(target);
        }}
    }}

    @SubscribeEvent
    public static void onClientTick(ClientTickEvent.Post event) {{
        if (Minecraft.getInstance().player == null
            && (PuppetMasterEvents.clientState() != PuppetMasterEvents.NONE
                || PuppetMasterEvents.clientSessionId() != 0L)) {{
            PuppetMasterEvents.resetClientState();
            havePrevious = false;
            previousState = PuppetMasterEvents.NONE;
            previousSessionId = 0L;
            lookSessionId = 0L;
            haveControllerBodyRotation = false;
        }}
        updateControllerCamera();
    }}

    @SubscribeEvent
    public static void onMovementInput(MovementInputUpdateEvent event) {{
        Input input = event.getInput();
        int state = PuppetMasterEvents.clientState();
        long sessionId = PuppetMasterEvents.clientSessionId();
        Minecraft minecraft = Minecraft.getInstance();
        if (state != previousState || sessionId != previousSessionId) {{
            havePrevious = false;
            previousState = state;
            previousSessionId = sessionId;
            haveControllerBodyRotation = false;
            lookSessionId = 0L;
        }}
        if (state == PuppetMasterEvents.CONTROLLED) {{
            float forward = PuppetMasterEvents.clientForward();
            float side = PuppetMasterEvents.clientSide();
            input.forwardImpulse = forward;
            input.leftImpulse = side;
            input.jumping = PuppetMasterEvents.clientJump();
            input.shiftKeyDown = PuppetMasterEvents.clientSneak();
            if (minecraft.player != null) {{
                minecraft.player.setYRot(PuppetMasterEvents.clientYaw());
                minecraft.player.setXRot(PuppetMasterEvents.clientPitch());
                minecraft.player.setYHeadRot(PuppetMasterEvents.clientYaw());
                minecraft.player.setYBodyRot(PuppetMasterEvents.clientYaw());
            }}
            input.up = forward > 0.0F;
            input.down = forward < 0.0F;
            input.left = side > 0.0F;
            input.right = side < 0.0F;
        }} else if (state == PuppetMasterEvents.CONTROLLING) {{
            if (minecraft.player != null && sessionId > 0L) {{
                // MouseHandler applies mouse deltas to the local controller Player,
                // not Minecraft's remote camera entity. Accumulate those deltas into
                // a separate remote look angle, then restore the controller body so
                // local yaw/pitch never leak into its own movement packets.
                if (!haveControllerBodyRotation || lookSessionId != sessionId) {{
                    controllerBodyYaw = minecraft.player.getYRot();
                    controllerBodyPitch = minecraft.player.getXRot();
                    controlledCameraYaw = controllerBodyYaw;
                    controlledCameraPitch = controllerBodyPitch;
                    lookSessionId = sessionId;
                    haveControllerBodyRotation = true;
                }}
                float localYaw = minecraft.player.getYRot();
                float localPitch = minecraft.player.getXRot();
                float yawDelta = net.minecraft.util.Mth.wrapDegrees(localYaw - controllerBodyYaw);
                float pitchDelta = localPitch - controllerBodyPitch;
                controlledCameraYaw = net.minecraft.util.Mth.wrapDegrees(controlledCameraYaw + yawDelta);
                controlledCameraPitch = net.minecraft.util.Mth.clamp(
                    controlledCameraPitch + pitchDelta, -90.0F, 90.0F);

                Entity cameraEntity = minecraft.getCameraEntity();
                if (cameraEntity != null && cameraEntity != minecraft.player) {{
                    cameraEntity.setYRot(controlledCameraYaw);
                    cameraEntity.setXRot(controlledCameraPitch);
                    cameraEntity.setYHeadRot(controlledCameraYaw);
                    cameraEntity.setYBodyRot(controlledCameraYaw);
                }}

                // The camera is attached to a remote player while the local player remains
                // the controller. Read configured key mappings directly instead of relying
                // on the local Player Input impulses, which can be zeroed by camera/input
                // ownership changes even while the movement keys are physically held.
                previousForward = (minecraft.options.keyUp.isDown() ? 1.0F : 0.0F)
                    - (minecraft.options.keyDown.isDown() ? 1.0F : 0.0F);
                previousSide = (minecraft.options.keyLeft.isDown() ? 1.0F : 0.0F)
                    - (minecraft.options.keyRight.isDown() ? 1.0F : 0.0F);
                previousJump = minecraft.options.keyJump.isDown();
                previousSneak = minecraft.options.keyShift.isDown();
                previousYaw = controlledCameraYaw;
                previousPitch = controlledCameraPitch;
                havePrevious = true;
                // A small fixed movement packet each client tick keeps held input and
                // release state synchronized even when the controller is not changing keys.
                PacketDistributor.sendToServer(new ControllerInputPayload(
                    sessionId, previousForward, previousSide, previousYaw, previousPitch,
                    previousJump, previousSneak));

                minecraft.player.setYRot(controllerBodyYaw);
                minecraft.player.setXRot(controllerBodyPitch);
                minecraft.player.setYHeadRot(controllerBodyYaw);
                minecraft.player.setYBodyRot(controllerBodyYaw);
            }}
            input.forwardImpulse = 0.0F;
            input.leftImpulse = 0.0F;
            input.jumping = false;
            input.shiftKeyDown = false;
            input.up = false;
            input.down = false;
            input.left = false;
            input.right = false;
        }} else {{
            havePrevious = false;
            haveControllerBodyRotation = false;
            lookSessionId = 0L;
        }}
    }}

    @SubscribeEvent
    public static void onPuppetMasterTooltip(ItemTooltipEvent event) {{
        if (!PuppetMasterEvents.isPuppetMaster(event.getItemStack())) return;
        event.getToolTip().removeIf(line ->
            line.getString().contains("Takes control of a target player.")
                || line.getString().contains("While you are holding this item, you remain in control of their body."));
        event.getToolTip().add(Component.literal("Takes control of a target player.")
            .withStyle(ChatFormatting.GOLD));
        event.getToolTip().add(Component.literal(
            "While you are holding this item, you remain in control of their body.")
            .withStyle(ChatFormatting.AQUA));
    }}

    private static boolean isControlled() {{
        return PuppetMasterEvents.clientState() == PuppetMasterEvents.CONTROLLED;
    }}

    @SubscribeEvent
    public static void onUseBlock(PlayerInteractEvent.RightClickBlock event) {{
        if (isControlled()) {{
            event.setCancellationResult(net.minecraft.world.InteractionResult.PASS);
            event.setCanceled(true);
        }}
    }}

    @SubscribeEvent
    public static void onUseEntity(PlayerInteractEvent.EntityInteract event) {{
        if (isControlled()) {{
            event.setCancellationResult(net.minecraft.world.InteractionResult.PASS);
            event.setCanceled(true);
        }}
    }}

    @SubscribeEvent
    public static void onUseEntityAt(PlayerInteractEvent.EntityInteractSpecific event) {{
        if (isControlled()) {{
            event.setCancellationResult(net.minecraft.world.InteractionResult.PASS);
            event.setCanceled(true);
        }}
    }}

    @SubscribeEvent
    public static void onUseInput(InputEvent.InteractionKeyMappingTriggered event) {{
        if (isControlled() && event.isUseItem()) event.setCanceled(true);
    }}
}}
"#, package=package)
}

fn enforce_puppet_master_single_stack(
    output_root: &Path,
    package: &str,
    registry_name: &str,
) -> anyhow::Result<String> {
    let package_path = package.replace('.', "/");
    let item_id = registry_name.rsplit(':').next().unwrap_or(registry_name);
    let registry_file = output_root.join("src/main/java")
        .join(&package_path).join("registry/ModItems.java");
    let mut source = fs::read_to_string(&registry_file)
        .with_context(|| format!("reading {}", registry_file.display()))?;

    let find_registration_line = |source: &str| -> Option<(usize, usize, String)> {
        source.match_indices('\n')
            .map(|(index, _)| index + 1)
            .chain(std::iter::once(0))
            .filter(|start| *start < source.len())
            .find_map(|start| {
                let end = source[start..].find('\n')
                    .map(|offset| start + offset).unwrap_or(source.len());
                let line = &source[start..end];
                (line.contains(&format!("registerSimpleItem(\"{item_id}\""))
                    || line.contains(&format!("register(\"{item_id}\"")))
                    .then(|| (start, end, line.to_owned()))
            })
    };

    let (line_start, line_end, line) = find_registration_line(&source)
        .context("Puppet Master was discovered but its ModItems registration was not emitted")?;
    let properties_marker = "new Item.Properties()";
    let properties_start = line.find(properties_marker)
        .context("Puppet Master registration has no inline Item.Properties factory")?;
    let properties_end = properties_start + properties_marker.len();

    let replacement = if let Some(stack_offset) = line[properties_end..].find(".stacksTo(") {
        let value_start = properties_end + stack_offset + ".stacksTo(".len();
        let value_end = line[value_start..].find(')')
            .map(|offset| value_start + offset)
            .context("Puppet Master stack-size property is not closed")?;
        format!("{}1{}", &line[..value_start], &line[value_end..])
    } else {
        format!("{}.stacksTo(1){}", &line[..properties_end], &line[properties_end..])
    };

    source.replace_range(line_start..line_end, &replacement);
    fs::write(&registry_file, source)?;
    Ok(format!("src/main/java/{package_path}/registry/ModItems.java"))
}

pub fn write_puppet_master_runtime_java(
    output_root: &Path,
    package: &str,
    mod_id: &str,
    item_id: &str,
) -> anyhow::Result<Vec<String>> {
    let registry_path = enforce_puppet_master_single_stack(output_root, package, item_id)?;
    let root = output_root.join("src/main/java").join(package.replace('.', "/"));
    let combat_root = root.join("combat");
    let client_root = root.join("client");
    fs::create_dir_all(&combat_root)?;
    fs::create_dir_all(&client_root)?;
    fs::write(combat_root.join("PuppetMasterEvents.java"),
        generate_puppet_master_events_java(package, mod_id, item_id))?;
    fs::write(client_root.join("PuppetMasterClient.java"),
        generate_puppet_master_client_java(package))?;
    Ok(vec![
        format!("src/main/java/{}/combat/PuppetMasterEvents.java", package.replace('.', "/")),
        format!("src/main/java/{}/client/PuppetMasterClient.java", package.replace('.', "/")),
        registry_path,
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enforces_single_stack_limit_in_puppet_master_registration() {
        let temp = tempfile::tempdir().unwrap();
        let registry_dir = temp.path().join("src/main/java/com/example/registry");
        std::fs::create_dir_all(&registry_dir).unwrap();
        std::fs::write(
            registry_dir.join("ModItems.java"),
            r#"package com.example.registry;
public final class ModItems {
    public static final DeferredItem<Item> PUPPET_MASTER =
        ITEMS.registerSimpleItem("puppet_master", new Item.Properties().stacksTo(64));
}
"#,
        ).unwrap();

        let generated = write_puppet_master_runtime_java(
            temp.path(), "com.example", "example", "lostinfinity:puppet_master"
        ).unwrap();
        assert!(generated.iter().any(|path| path.ends_with("registry/ModItems.java")));
        let registry = std::fs::read_to_string(registry_dir.join("ModItems.java")).unwrap();
        assert!(registry.contains("new Item.Properties().stacksTo(1)"));
        assert!(!registry.contains(".stacksTo(64)"));
    }

    #[test]
    fn emits_server_authoritative_controller_and_target_input_payloads() {
        let server = generate_puppet_master_events_java(
            "com.example", "lostinfinity", "lostinfinity:puppet_master"
        );
        let client = generate_puppet_master_client_java("com.example");
        assert!(server.contains("registrar.playToServer(ControllerInputPayload.TYPE"));
        assert!(server.contains("registrar.playToClient(TargetInputPayload.TYPE"));
        assert!(server.contains("registrar.playToClient(StatePayload.TYPE"));
        assert!(server.contains("applyClientState(payload)"));
        assert!(server.contains("applyTargetInput(payload)"));
        assert!(!client.contains("RegisterPayloadHandlersEvent"));
        assert!(client.contains("PuppetMasterEvents.clientState()"));
        assert!(client.contains("PuppetMasterEvents.resetClientState()"));
        assert!(client.contains("PlayerInteractEvent.RightClickBlock"));
        assert!(client.contains("PlayerInteractEvent.EntityInteract"));
        assert!(client.contains("onPuppetMasterTooltip(ItemTooltipEvent event)"));
        assert!(client.contains("Takes control of a target player."));
        assert!(server.contains("TARGETS_BY_CONTROLLER"));
        assert!(server.contains("CONTROLLERS_BY_TARGET"));
        assert!(server.contains("SESSIONS_BY_PLAYER"));
        assert!(server.contains("new StatePayload("));
        assert!(server.contains("StatePayload(int state, long sessionId, String pairedPlayerId)"));
        assert!(server.contains("ByteBufCodecs.STRING_UTF8, StatePayload::pairedPlayerId"));
        assert!(server.contains("private record InputMovement"));
        assert!(server.contains("private record InputButtons"));
        assert!(server.contains("INPUT_MOVEMENT_CODEC"));
        assert!(server.contains("INPUT_BUTTONS_CODEC"));
        assert!(server.contains("controller.getUUID()"));
        assert!(server.contains("target.getUUID()"));
        assert!(server.contains("payload.sessionId() != clientSessionId"));
        assert!(server.contains("session.longValue() != payload.sessionId()"));
        assert!(server.contains("!controllerId.equals(CONTROLLERS_BY_TARGET.get(targetId))"));
        assert!(server.contains("PlayerEvent.PlayerChangedDimensionEvent"));
        assert!(server.contains("tracePlayer(ServerPlayer player)"));
        assert!(server.contains("scale(60.0D)"));
        assert!(server.contains("PlayerEvent.PlayerLoggedOutEvent"));
        assert!(server.contains("LivingDeathEvent event"));
        assert!(server.contains("holdingItem(player)"));
        assert!(server.contains("Float.isFinite(payload.forward())"));
        assert!(server.contains("Float.isFinite(payload.yaw())"));
        assert!(server.contains("target.setYRot(yaw)"));
        assert!(client.contains("PuppetMasterEvents.clientYaw()"));
        assert!(client.contains("float yawDelta = net.minecraft.util.Mth.wrapDegrees(localYaw - controllerBodyYaw)"));
        assert!(client.contains("controlledCameraYaw = net.minecraft.util.Mth.wrapDegrees(controlledCameraYaw + yawDelta)"));
        assert!(client.contains("cameraEntity.setYRot(controlledCameraYaw)"));
        assert!(client.contains("previousYaw = controlledCameraYaw"));
        assert!(client.contains("minecraft.player.setYRot(controllerBodyYaw)"));
        assert!(client.contains("fixed movement packet each client tick"));
        assert!(server.contains("!controlled.isAlive()"));
        assert!(server.contains("CONTROLLERS_BY_TARGET.remove(id)"));
        assert!(server.contains("endPair(controller.getUUID())"));
        assert!(server.contains("endPair(target.getUUID())"));
        assert!(server.contains("ParticleTypes.WITCH"));
        assert!(client.contains("ClientTickEvent.Post"));
        assert!(client.contains("MovementInputUpdateEvent"));
        assert!(client.contains("minecraft.getCameraEntity()"));
        assert!(!client.contains("cameraEntity.setYRot(previousYaw)"));
        assert!(client.contains("float pitchDelta = localPitch - controllerBodyPitch"));
        assert!(client.contains("controlledCameraPitch = net.minecraft.util.Mth.clamp("));
        assert!(client.contains("controlledCameraPitch + pitchDelta, -90.0F, 90.0F"));
        assert!(client.contains("previousPitch = controlledCameraPitch"));
        assert!(client.contains("minecraft.player.setXRot(controllerBodyPitch)"));
        assert!(client.contains("minecraft.setCameraEntity(target)"));
        assert!(client.contains("Entity cameraEntity = minecraft.getCameraEntity()"));
        assert!(client.contains("cameraEntity.setXRot(controlledCameraPitch)"));
        assert!(client.contains("controllerBodyPitch = minecraft.player.getXRot()"));
        assert!(client.contains("PacketDistributor.sendToServer"));
        assert!(client.contains("minecraft.setCameraEntity(restore)"));
        assert!(client.contains("minecraft.level.getPlayerByUUID(targetId)"));
        assert!(client.contains("PuppetMasterEvents.clientCounterpartId()"));
        assert!(client.contains("PacketDistributor.sendToServer"));
        assert!(client.contains("clientSessionId()"));
        assert!(client.contains("previousSessionId"));
        assert!(client.contains("new ControllerInputPayload("));
        assert!(client.contains("minecraft.options.keyUp.isDown()"));
        assert!(client.contains("minecraft.options.keyDown.isDown()"));
        assert!(client.contains("minecraft.options.keyLeft.isDown()"));
        assert!(client.contains("minecraft.options.keyRight.isDown()"));
        assert!(client.contains("minecraft.options.keyJump.isDown()"));
        assert!(client.contains("minecraft.options.keyShift.isDown()"));
        assert!(!client.contains("previousForward = input.forwardImpulse"));
        assert!(!client.contains("previousSide = input.leftImpulse"));
        assert!(client.contains("event.isUseItem()"));
        assert!(client.contains("input.forwardImpulse = forward"));
        assert!(client.contains("input.forwardImpulse = 0.0F"));
    }
}
