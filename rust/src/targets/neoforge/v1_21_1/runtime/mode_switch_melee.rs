//! NeoForge 1.21.1 melee mode-switch ability runtime.

use crate::conversion::combat::plan::NativeModeSwitchMeleeRule;

pub fn generate_mode_switch_melee_java(
    package: &str,
    mod_id: &str,
    rules: &[NativeModeSwitchMeleeRule],
) -> String {
    let entries = rules.iter().map(|rule| {
        let y_min = rule.target_y_min.map(|value| format!("{value}D")).unwrap_or_else(|| "-4097D".to_owned());
        let area = rule.area_radius.map(|value| format!("{value}D")).unwrap_or_else(|| "0D".to_owned());
        let launch_area = rule.launch_area_radius.map(|value| format!("{value}D")).unwrap_or_else(|| "0D".to_owned());
        format!(
            "        new Rule(ResourceLocation.fromNamespaceAndPath(\"{mod_id}\", \"{}\"), \"{}\", {}, {}, {}, {}F, {}, {})",
            rule.registry_name.replace('"', "").replace('\\', ""),
            rule.mode_tag.replace('"', "").replace('\\', ""),
            rule.max_health_divisor, y_min, area, rule.launch_velocity_y, launch_area, rule.launch_attacker
        )
    }).collect::<Vec<_>>().join(",\n");
    format!(r#"package {package}.combat;

import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.UUID;
import net.minecraft.core.component.DataComponents;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.network.protocol.game.ClientboundSetEntityMotionPacket;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.component.CustomData;
import net.minecraft.world.item.component.CustomModelData;
import net.minecraft.world.phys.AABB;
import {package}.NeoForgeMod;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.entity.living.LivingKnockBackEvent;
import net.neoforged.neoforge.event.entity.player.AttackEntityEvent;
import net.neoforged.neoforge.event.tick.ServerTickEvent;

/** Recovered two-mode melee abilities with server-synchronized launch transitions. */
@EventBusSubscriber(modid = NeoForgeMod.MOD_ID)
public final class ModeSwitchMelee {{
    private static final List<Rule> RULES = List.of(
{entries}
    );
    private static final Map<UUID, Float> PENDING_LAUNCHES = new HashMap<>();
    private record Rule(ResourceLocation item, String modeTag, int divisor, double targetYMin,
        double attackRadius, float launchY, double launchRadius, boolean launchAttacker) {{}}

    private ModeSwitchMelee() {{}}

    private static void launch(LivingEntity entity, float velocityY) {{
        entity.setDeltaMovement(0.0D, velocityY, 0.0D);
        entity.hasImpulse = true;
        if (entity instanceof ServerPlayer serverPlayer) {{
            serverPlayer.connection.send(new ClientboundSetEntityMotionPacket(serverPlayer));
        }}
    }}

    @SubscribeEvent
    public static void preserveLaunchThroughVanillaKnockback(LivingKnockBackEvent event) {{
        Float velocityY = PENDING_LAUNCHES.remove(event.getEntity().getUUID());
        if (velocityY == null) return;
        // AttackEntityEvent runs before Player.attack applies vanilla knockback.
        // Cancel that later impulse and re-apply the blade's upward launch here.
        event.setCanceled(true);
        launch(event.getEntity(), velocityY);
    }}

    @SubscribeEvent
    public static void clearPendingLaunches(ServerTickEvent.Post event) {{
        // A target that is immune or otherwise never receives knockback keeps the
        // immediate launch, but must not inherit it on a later unrelated hit.
        PENDING_LAUNCHES.clear();
    }}

    @SubscribeEvent
    public static void onAttack(AttackEntityEvent event) {{
        if (event.isCanceled()) return;
        Player player = event.getEntity();
        if (player.level().isClientSide()) return;
        Entity entity = event.getTarget();
        if (!(entity instanceof LivingEntity directTarget)) return;
        ItemStack stack = player.getMainHandItem();
        if (stack.isEmpty()) return;
        ResourceLocation itemId = BuiltInRegistries.ITEM.getKey(stack.getItem());
        if (itemId == null) return;
        for (Rule rule : RULES) {{
            if (!itemId.equals(rule.item())) continue;
            CompoundTag tag = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
            boolean executionMode = tag.getBoolean(rule.modeTag());
            if (executionMode) {{
                if (rule.attackRadius() > 0.0D) {{
                    AABB bounds = player.getBoundingBox().inflate(rule.attackRadius());
                    for (LivingEntity target : player.level().getEntitiesOfClass(
                        LivingEntity.class, bounds,
                        candidate -> candidate != player && candidate.getY() > rule.targetYMin()
                    )) {{
                        CombatDamage.dealMaxHealthDamage(player, target, rule.divisor(), 1.0F);
                    }}
                }} else if (directTarget.getY() > rule.targetYMin()) {{
                    CombatDamage.dealMaxHealthDamage(player, directTarget, rule.divisor(), 1.0F);
                }}
            }} else {{
                if (rule.launchAttacker()) launch(player, rule.launchY());
                // Remember the direct target so vanilla's subsequent knockback cannot
                // replace its vertical launch with a horizontal hit impulse.
                PENDING_LAUNCHES.put(directTarget.getUUID(), rule.launchY());
                launch(directTarget, rule.launchY());
                if (rule.launchRadius() > 0.0D) {{
                    AABB bounds = player.getBoundingBox().inflate(rule.launchRadius());
                    for (LivingEntity target : player.level().getEntitiesOfClass(
                        LivingEntity.class, bounds,
                        candidate -> candidate != player && candidate != directTarget
                    )) {{
                        launch(target, rule.launchY());
                    }}
                }}
            }}
            boolean nextMode = !executionMode;
            tag.putBoolean(rule.modeTag(), nextMode);
            stack.set(DataComponents.CUSTOM_DATA, CustomData.of(tag));
            stack.set(DataComponents.CUSTOM_MODEL_DATA, new CustomModelData(nextMode ? 1 : 0));
            return;
        }}
    }}
}}
"#,
        entries=if entries.is_empty() {
            "        // No source-backed two-mode melee abilities were identified.".to_owned()
        } else { entries }
    )
}
