//! NeoForge 1.21.1 runtime for source-recovered ranged true-damage abilities.

use crate::conversion::combat::plan::NativeRightClickTrueDamageRule;
use crate::targets::neoforge::v1_21_1::runtime::java::java_string_literal;

pub fn generate_right_click_true_damage_java(
    package: &str,
    mod_id: &str,
    rules: &[NativeRightClickTrueDamageRule],
) -> String {
    let entries = rules.iter().map(|rule| {
        let ghost_entity = rule.ghost_entity_registry_name.as_deref().map(|id| {
            let path = id.rsplit(':').next().unwrap_or(id);
            format!("ResourceLocation.fromNamespaceAndPath(\"{mod_id}\", {})", java_string_literal(path))
        }).unwrap_or_else(|| "null".to_owned());
        format!(
            "        new Rule(ResourceLocation.fromNamespaceAndPath(\"{mod_id}\", \"{}\"), {}F, {}D, {}F, {}, {}, {}, {})",
            rule.registry_name.replace('"', "").replace('\\', ""),
            rule.max_health_multiplier, rule.range, rule.ray_tolerance, rule.cooldown_ticks,
            rule.target_players_only, rule.track_players_while_held, ghost_entity
        )
    }).collect::<Vec<_>>().join(",\n");
    format!(r#"package {package}.combat;

import java.util.List;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.phys.AABB;
import net.minecraft.world.phys.Vec3;
import {package}.NeoForgeMod;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.entity.player.PlayerInteractEvent;

/** Source-recovered ranged true-damage item abilities. */
@EventBusSubscriber(modid = NeoForgeMod.MOD_ID)
public final class RightClickTrueDamage {{
    public interface MultiversalGhostOwner {{ void initializeMultiversalOwner(String ownerId, int pose); }}
    private static final List<Rule> RULES = List.of(
{entries}
    );

    private record Rule(ResourceLocation item, float multiplier, double range,
        float tolerance, int cooldownTicks, boolean targetPlayersOnly,
        boolean trackPlayersWhileHeld, ResourceLocation ghostEntity) {{}}

    private RightClickTrueDamage() {{}}

    private static void renderTrace(Player player, Vec3 from, Vec3 to) {{
        if (!(player.level() instanceof net.minecraft.server.level.ServerLevel serverLevel)) return;
        Vec3 delta = to.subtract(from);
        int steps = Math.max(2, Math.min(200, (int)Math.ceil(delta.length() * 3.0D)));
        for (int step = 0; step <= steps; step++) {{
            Vec3 point = from.add(delta.scale(step / (double)steps));
            serverLevel.sendParticles(net.minecraft.core.particles.ParticleTypes.END_ROD,
                point.x, point.y, point.z, 1, 0.0D, 0.0D, 0.0D, 0.0D);
        }}
    }}

    @SubscribeEvent
    public static void onRightClickItem(PlayerInteractEvent.RightClickItem event) {{
        Player player = event.getEntity();
        if (player.level().isClientSide()) return;
        ItemStack stack = player.getItemInHand(event.getHand());
        if (stack.isEmpty()) return;
        ResourceLocation itemId = BuiltInRegistries.ITEM.getKey(stack.getItem());
        if (itemId == null) return;
        for (Rule rule : RULES) {{
            if (!itemId.equals(rule.item())) continue;
            if (rule.cooldownTicks() > 0) {{
                if (player.getCooldowns().isOnCooldown(stack.getItem())) return;
                player.getCooldowns().addCooldown(stack.getItem(), rule.cooldownTicks());
            }}
            Vec3 start = player.getEyePosition();
            Vec3 end = start.add(player.getLookAngle().scale(rule.range()));
            AABB searchBounds = player.getBoundingBox()
                .expandTowards(end.subtract(start)).inflate(rule.tolerance());
            if (rule.targetPlayersOnly()) {{
                // Head Hunter checks every connected player, including players
                // who are not currently loaded in the viewer's dimension.
                if (player.getServer() != null) {{
                    for (net.minecraft.server.level.ServerPlayer target
                            : player.getServer().getPlayerList().getPlayers()) {{
                        if (target == player) continue;
                        var intersection = target.getBoundingBox()
                            .inflate(rule.tolerance()).clip(start, end);
                        if (intersection.isPresent()) {{
                            renderTrace(player, start, target.getEyePosition());
                            CombatDamage.dealTrueDamage(
                                player, target, target.getMaxHealth() * rule.multiplier()
                            );
                        }}
                    }}
                }}
                return;
            }}
            LivingEntity selectedTarget = null;
            double closestHitDistance = Double.MAX_VALUE;
            for (LivingEntity target : player.level().getEntitiesOfClass(
                LivingEntity.class, searchBounds, candidate -> candidate != player
            )) {{
                var intersection = target.getBoundingBox().inflate(rule.tolerance()).clip(start, end);
                if (intersection.isPresent()) {{
                    double hitDistance = start.distanceToSqr(intersection.get());
                    if (hitDistance < closestHitDistance) {{
                        closestHitDistance = hitDistance;
                        selectedTarget = target;
                    }}
                }}
            }}
            net.minecraft.world.entity.Entity ghost = rule.ghostEntity() == null ? null
                : BuiltInRegistries.ENTITY_TYPE.get(rule.ghostEntity()).create(player.level());
            boolean spawnedGhost = ghost instanceof net.minecraft.world.entity.Mob;
            if (ghost instanceof net.minecraft.world.entity.Mob ghostMob) {{
                if (ghostMob instanceof MultiversalGhostOwner ghostOwner) {{
                    ghostOwner.initializeMultiversalOwner(player.getStringUUID(), player.getRandom().nextInt(3));
                }}
                Vec3 side = new Vec3(-player.getLookAngle().z, 0.0D, player.getLookAngle().x)
                    .scale(player.getRandom().nextBoolean() ? 2.5D : -2.5D);
                Vec3 spawn = player.position().add(side).add(0.0D, -0.5D, 0.0D);
                Vec3 destination = selectedTarget == null ? end
                    : selectedTarget.position().add(0.0D, 1.5D, 0.0D);
                Vec3 motion = destination.subtract(spawn).normalize().scale(0.1D);
                ghost.getPersistentData().putString("modport_multiversal_owner", player.getStringUUID());
                ghost.getPersistentData().putDouble("modport_multiversal_motion_x", motion.x);
                ghost.getPersistentData().putDouble("modport_multiversal_motion_y", motion.y);
                ghost.getPersistentData().putDouble("modport_multiversal_motion_z", motion.z);
                ghost.moveTo(spawn.x, spawn.y, spawn.z, player.getYRot(), 0.0F);
                ghostMob.setItemSlot(net.minecraft.world.entity.EquipmentSlot.MAINHAND, stack.copy());
                player.level().addFreshEntity(ghost);
            }}
            if (!spawnedGhost && selectedTarget != null) {{
                renderTrace(player, start, selectedTarget.getEyePosition());
                CombatDamage.dealTrueDamage(
                    player, selectedTarget, selectedTarget.getMaxHealth() * rule.multiplier()
                );
            }}
            return;
        }}
    }}
}}
"#,
        entries=if entries.is_empty() {
            "        // No source-backed right-click true-damage attacks were identified.".to_owned()
        } else {
            entries
        }
    )
}
