//! NeoForge 1.21.1 runtime generation for recovered world-splitter rules.

use std::fs;
use std::path::Path;

use crate::conversion::combat::world_splitter::{
    discover_compiled_world_splitters, NativeWorldSplitterRule,
};

fn split_registry(value: &str, fallback_namespace: &str) -> (String, String) {
    value.split_once(':').map(|(namespace, path)| (namespace.to_owned(), path.to_owned()))
        .unwrap_or_else(|| (fallback_namespace.to_owned(), value.to_owned()))
}

fn resource_location(namespace: &str, path: &str) -> String {
    format!(
        "ResourceLocation.fromNamespaceAndPath({}, {})",
        java_string_literal(namespace),
        java_string_literal(path)
    )
}

fn java_string_literal(value: &str) -> String {
    format!("\"{}\"",
        value.replace('\\', "\\\\").replace('"', "\\\"")
            .replace('\n', "\\n").replace('\r', "\\r"))
}

pub fn generate_world_splitter_java(
    package: &str,
    mod_id: &str,
    rules: &[NativeWorldSplitterRule],
) -> String {
    let entries = rules.iter().map(|rule| {
        let (item_namespace, item_path) = split_registry(&rule.item_registry_name, mod_id);
        let (entity_namespace, entity_path) = split_registry(&rule.entity_registry_name, mod_id);
        let (ultra_ns, ultra_path) = split_registry(&rule.ultraheavy_effect, mod_id);
        let (intangible_ns, intangible_path) = split_registry(&rule.intangible_effect, mod_id);
        let (phased_ns, phased_path) = split_registry(&rule.phased_effect, mod_id);
        format!(
            "        new Rule({}, {}, {}, {}, {}D, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}F, {}F, {}F)",
            resource_location(&item_namespace, &item_path),
            resource_location(&entity_namespace, &entity_path),
            rule.block_trace_range,
            rule.cooldown_ticks,
            rule.aura_radius,
            rule.aura_interval_ticks,
            rule.effect_duration_ticks,
            rule.ultraheavy_amplifier,
            resource_location(&ultra_ns, &ultra_path),
            resource_location(&intangible_ns, &intangible_path),
            resource_location(&phased_ns, &phased_path),
            rule.lifetime_ticks,
            rule.sound_registry_name.as_deref().map(|value| {
                let (namespace, path) = split_registry(value, mod_id);
                resource_location(&namespace, &path)
            }).unwrap_or_else(|| "null".to_owned()),
            rule.sound_interval_ticks.unwrap_or(0),
            format!("net.minecraft.sounds.SoundSource.{}", rule.sound_category),
            rule.sound_volume,
            rule.sound_pitch_base,
            rule.sound_pitch_random_range,
        )
    }).collect::<Vec<_>>().join(",\n");

    format!(r#"package {package}.combat;

import java.util.List;
import java.util.UUID;
import net.minecraft.core.Holder;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.core.registries.Registries;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.resources.ResourceKey;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.InteractionResult;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.Mob;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.effect.MobEffect;
import net.minecraft.world.effect.MobEffectInstance;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.level.ClipContext;
import net.minecraft.world.phys.AABB;
import net.minecraft.world.phys.BlockHitResult;
import net.minecraft.world.phys.HitResult;
import net.minecraft.world.phys.Vec3;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.tick.EntityTickEvent;
import net.neoforged.neoforge.event.entity.player.PlayerInteractEvent;
import {package}.NeoForgeMod;

@EventBusSubscriber(modid = NeoForgeMod.MOD_ID)
public final class WorldSplitterAbility {{
    private static final String OWNER_TAG = "modport_world_splitter_owner";
    private static final List<Rule> RULES = List.of(
{entries}
    );
    private record Rule(ResourceLocation item, ResourceLocation entity, int traceRange,
        int cooldownTicks, double auraRadius, int auraInterval, int effectDuration,
        int ultraheavyAmplifier, ResourceLocation ultraheavy, ResourceLocation intangible,
        ResourceLocation phased, int lifetimeTicks, ResourceLocation sound,
        int soundInterval, net.minecraft.sounds.SoundSource soundCategory,
        float soundVolume, float soundPitchBase,
        float soundPitchRandomRange) {{}}

    private WorldSplitterAbility() {{}}

    private static Rule matchingItem(ItemStack stack) {{
        if (stack.isEmpty()) return null;
        ResourceLocation item = BuiltInRegistries.ITEM.getKey(stack.getItem());
        if (item == null) return null;
        for (Rule rule : RULES) if (rule.item().equals(item)) return rule;
        return null;
    }}

    private static void cancel(PlayerInteractEvent.RightClickItem event) {{
        event.setCanceled(true);
        event.setCancellationResult(InteractionResult.SUCCESS);
    }}

    private static void cancel(PlayerInteractEvent.RightClickBlock event) {{
        event.setCanceled(true);
        event.setCancellationResult(InteractionResult.SUCCESS);
    }}

    @SubscribeEvent
    public static void onRightClickItem(PlayerInteractEvent.RightClickItem event) {{
        if (handle(event.getEntity(), event.getItemStack())) cancel(event);
    }}

    @SubscribeEvent
    public static void onRightClickBlock(PlayerInteractEvent.RightClickBlock event) {{
        if (handle(event.getEntity(), event.getItemStack())) cancel(event);
    }}

    private static boolean handle(Player player, ItemStack stack) {{
        Rule rule = matchingItem(stack);
        if (rule == null) return false;
        if (player.level().isClientSide) return true;
        if (player.getCooldowns().isOnCooldown(stack.getItem())) return true;
        player.getCooldowns().addCooldown(stack.getItem(), rule.cooldownTicks());

        Vec3 start = player.getEyePosition();
        Vec3 end = start.add(player.getLookAngle().scale(rule.traceRange()));
        BlockHitResult hit = player.level().clip(new ClipContext(
            start, end, ClipContext.Block.COLLIDER, ClipContext.Fluid.NONE, player
        ));
        if (hit.getType() != HitResult.Type.BLOCK) return true;

        Entity splitter = BuiltInRegistries.ENTITY_TYPE.getOptional(rule.entity())
            .map(type -> type.create(player.level())).orElse(null);
        if (splitter == null) return true;
        splitter.setPos(hit.getBlockPos().getX(), hit.getBlockPos().getY(), hit.getBlockPos().getZ());
        splitter.getPersistentData().putUUID(OWNER_TAG, player.getUUID());
        if (splitter instanceof Mob mob) mob.setNoAi(true);
        player.level().addFreshEntity(splitter);
        return true;
    }}

    @SubscribeEvent
    public static void onEntityTick(EntityTickEvent.Post event) {{
        Entity splitter = event.getEntity();
        if (splitter.level().isClientSide) return;
        ResourceLocation type = BuiltInRegistries.ENTITY_TYPE.getKey(splitter.getType());
        for (Rule rule : RULES) {{
            if (!rule.entity().equals(type)) continue;
            tickSplitter(splitter, rule);
            return;
        }}
    }}

    private static void tickSplitter(Entity splitter, Rule rule) {{
        CompoundTag data = splitter.getPersistentData();
        if (!data.hasUUID(OWNER_TAG)) {{
            splitter.discard();
            return;
        }}
        UUID owner = data.getUUID(OWNER_TAG);
        if (splitter.tickCount > rule.lifetimeTicks()) {{
            splitter.discard();
            return;
        }}
        if (splitter.tickCount % rule.auraInterval() == 0) {{
            AABB area = splitter.getBoundingBox().inflate(rule.auraRadius());
            for (Player player : splitter.level().getEntitiesOfClass(
                Player.class, area,
                candidate -> !candidate.isCreative() && !candidate.getUUID().equals(owner)
            )) {{
                applyEffect(player, rule.ultraheavy(), rule.effectDuration(), rule.ultraheavyAmplifier());
                applyEffect(player, rule.intangible(), rule.effectDuration(), 0);
                applyEffect(player, rule.phased(), rule.effectDuration(), 0);
            }}
        }}

        if (rule.sound() != null && rule.soundInterval() > 0
            && splitter.tickCount % rule.soundInterval() == 0) {{
            BuiltInRegistries.SOUND_EVENT.getOptional(rule.sound()).ifPresent(sound ->
                splitter.level().playSound(null, splitter.blockPosition(), sound,
                    rule.soundCategory(), rule.soundVolume(),
                    rule.soundPitchBase() + splitter.getRandom().nextFloat() * rule.soundPitchRandomRange())
            );
        }}
    }}

    private static void applyEffect(Player player, ResourceLocation id, int duration, int amplifier) {{
        var registry = player.level().registryAccess().registryOrThrow(Registries.MOB_EFFECT);
        registry.getHolder(ResourceKey.create(Registries.MOB_EFFECT, id)).ifPresent(holder ->
            player.addEffect(new MobEffectInstance(holder, duration, amplifier))
        );
    }}
}}
"#)
}

pub fn write_world_splitter_java(
    output_root: &Path,
    package: &str,
    mod_id: &str,
    rules: &[NativeWorldSplitterRule],
) -> anyhow::Result<Vec<String>> {
    if rules.is_empty() { return Ok(Vec::new()); }
    let relative = format!("src/main/java/{}/combat/WorldSplitterAbility.java", package.replace('.', "/"));
    let path = output_root.join(&relative);
    if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
    fs::write(path, generate_world_splitter_java(package, mod_id, rules))?;
    Ok(vec![relative])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::conversion::combat::plan::NativeHeldItemReductionInput;
    use crate::conversion::combat::world_splitter::discover_compiled_world_splitters;
    use std::collections::BTreeMap;
    use std::path::PathBuf;
    use tempfile::tempdir;

    #[test]
    fn recovers_compiled_world_splitter_summon_aura_and_lifetime() {
        let directory = tempdir().unwrap();
        let item_path = directory.path().join("ItemWorldSplitter.class");
        let entity_path = directory.path().join("EntityTotemSplitter.class");
        fs::write(&item_path, include_bytes!(
            "../../../../../tests/fixtures/lost-infinity-1.12.2/xol/lostinfinity/item/weapon/ItemWorldSplitter.class"
        )).unwrap();
        fs::write(&entity_path, include_bytes!(
            "../../../../../tests/fixtures/lost-infinity-1.12.2/xol/lostinfinity/mob/entity/misc/EntityTotemSplitter.class"
        )).unwrap();
        let class_files = BTreeMap::from([
            ("ItemWorldSplitter".to_owned(), item_path),
            ("EntityTotemSplitter".to_owned(), entity_path),
        ]);
        let items = vec![NativeHeldItemReductionInput {
            registry_name: "lostinfinity:world_splitter".to_owned(),
            class_name: "ItemWorldSplitter".to_owned(),
            source_text: String::new(),
        }];
        let entities = BTreeMap::from([
            ("EntityTotemSplitter".to_owned(), "lostinfinity:totem_splitter".to_owned())
        ]);
        let effects = BTreeMap::from([
            ("ULTRAHEAVY".to_owned(), "lostinfinity:ultraheavy".to_owned()),
            ("INTANGIBLE".to_owned(), "lostinfinity:intangible".to_owned()),
            ("PHASED".to_owned(), "lostinfinity:phased".to_owned()),
        ]);
        let rules = discover_compiled_world_splitters(&items, &class_files, &entities, &effects);
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].block_trace_range, 40);
        assert_eq!(rules[0].cooldown_ticks, 440);
        assert_eq!(rules[0].aura_radius, 20.0);
        assert_eq!(rules[0].aura_interval_ticks, 4);
        assert_eq!(rules[0].effect_duration_ticks, 10);
        assert_eq!(rules[0].ultraheavy_amplifier, 2);
        assert_eq!(rules[0].lifetime_ticks, 400);
        assert_eq!(rules[0].sound_registry_name.as_deref(), Some("infuser"));
        assert_eq!(rules[0].sound_interval_ticks, Some(40));
        assert_eq!(rules[0].sound_category, "BLOCKS");
        assert!((rules[0].sound_volume - 1.5).abs() < 0.0001);
        assert!((rules[0].sound_pitch_base - 0.5).abs() < 0.0001);
        assert!((rules[0].sound_pitch_random_range - 1.0).abs() < 0.0001);

        let java = generate_world_splitter_java("com.example", "lostinfinity", &rules);
        assert!(java.contains("EntityTickEvent.Post"));
        assert!(java.contains("cancel(PlayerInteractEvent.RightClickItem event)"));
        assert!(java.contains("cancel(PlayerInteractEvent.RightClickBlock event)"));
        assert!(!java.contains("cancel(PlayerInteractEvent event)"));
        assert!(java.contains("splitter.tickCount > rule.lifetimeTicks()"));
        assert!(java.contains("!candidate.isCreative()"));
        assert!(java.contains("!candidate.getUUID().equals(owner)"));
        assert!(java.contains("rule.auraRadius()"));
        assert!(java.contains("new MobEffectInstance(holder, duration, amplifier)"));
        assert!(java.contains("ResourceLocation.fromNamespaceAndPath(\"lostinfinity\", \"infuser\")"));
        assert!(java.contains("net.minecraft.sounds.SoundSource.BLOCKS"));
        assert!(java.contains("rule.soundCategory()"));
        assert!(java.contains("splitter.tickCount % rule.soundInterval() == 0"));
        assert!(java.contains("rule.soundPitchBase() + splitter.getRandom().nextFloat() * rule.soundPitchRandomRange()"));
        assert!(!java.contains("if (splitter.tickCount % rule.auraInterval() != 0) return;"));
    }
}

