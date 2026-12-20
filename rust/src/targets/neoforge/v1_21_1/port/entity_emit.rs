//! NeoForge 1.21.1 entity registration and entity Java emitters.
//!
//! This module owns target-side entity type, attribute, spawn-placement,
//! renderer-facing class, and behavior Java generation. Discovery and entity
//! metadata recovery remain in shared source/conversion modules.

use super::*;

pub(super) fn generated_entity_class(entity: &EntityMetadata) -> String {
    format!("Converted{}", java_type_identifier(&entity.class_name))
}

pub(super) fn entity_category(entity: &EntityMetadata) -> &'static str {
    let combined = format!("{} {} {}", entity.class_name, entity.superclass, entity.ai_classes.join(" "))
        .to_ascii_lowercase();
    if entity.water_mob {
        return "WATER_CREATURE";
    }
    if ["animal", "passive", "creature", "ambient", "wateranimal", "fish"]
        .iter().any(|token| combined.contains(token)) {
        if combined.contains("ambient") { "AMBIENT" }
        else if combined.contains("water") || combined.contains("fish") { "WATER_CREATURE" }
        else { "CREATURE" }
    } else {
        "MONSTER"
    }
}

pub(super) fn generate_entities_java(
    package: &str,
    _mod_id: &str,
    entities: &[EntityMetadata],
    projectiles: &[ProjectileRecord],
    raw_cube_pickups: &[NativeRawCubePickupPlan],
    additional_sound_ids: &BTreeSet<String>,
) -> String {
    let mut body = format!(r#"package {package}.registry;

import {package}.NeoForgeMod;
import {package}.entity.*;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.sounds.SoundEvent;
import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.MobCategory;
import net.neoforged.bus.api.IEventBus;
import net.neoforged.neoforge.registries.DeferredHolder;
import net.neoforged.neoforge.registries.DeferredRegister;

public final class ModEntities {{
    public static final DeferredRegister<EntityType<?>> ENTITY_TYPES = DeferredRegister.create(Registries.ENTITY_TYPE, NeoForgeMod.MOD_ID);
    public static final DeferredRegister<SoundEvent> SOUND_EVENTS = DeferredRegister.create(Registries.SOUND_EVENT, NeoForgeMod.MOD_ID);
"#);
    let mut sound_ids = entity_sound_ids(entities);
    sound_ids.extend(additional_sound_ids.iter().cloned());
    for sound in sound_ids {
        body.push_str(&format!(
            "    public static final DeferredHolder<SoundEvent, SoundEvent> {} = SOUND_EVENTS.register(\"{sound}\", () -> SoundEvent.createVariableRangeEvent(ResourceLocation.fromNamespaceAndPath(NeoForgeMod.MOD_ID, \"{sound}\")));\n",
            entity_sound_field(&sound)
        ));
    }
    for entity in entities {
        let field = java_field_name(&entity.registry_name, "ENTITY");
        let class_name = generated_entity_class(entity);
        let category = if raw_cube_pickups.iter().any(|pickup| pickup.entity_registry_name == normalized_id(&entity.registry_name)) {
            "MISC"
        } else {
            entity_category(entity)
        };
        let width = entity.width.clamp(0.1, 16.0);
        let height = entity.height.clamp(0.1, 32.0);
        body.push_str(&format!(
            r#"    public static final DeferredHolder<EntityType<?>, EntityType<{class_name}>> {field} = ENTITY_TYPES.register("{id}", () -> EntityType.Builder.<{class_name}>of({class_name}::new, MobCategory.{category}).sized({width}F, {height}F).build("{id}"));
"#,
            id = entity.registry_name
        ));
    }
    for projectile in projectiles {
        let field = projectile_entity_field(projectile);
        let class_name = generated_projectile_class(projectile);
        body.push_str(&format!(
            r#"    public static final DeferredHolder<EntityType<?>, EntityType<{class_name}>> {field} = ENTITY_TYPES.register("{id}", () -> EntityType.Builder.<{class_name}>of({class_name}::new, MobCategory.MISC).sized(0.25F, 0.25F).clientTrackingRange(4).updateInterval(10).build("{id}"));
"#,
            id = projectile.id
        ));
    }
    body.push_str(r#"
    private ModEntities() {}

    public static void register(IEventBus modEventBus) {
        ENTITY_TYPES.register(modEventBus);
        SOUND_EVENTS.register(modEventBus);
    }
}
"#);
    body
}



/// Shared legacy sound normalization, also used by conversion-side projectile recovery.
pub(super) fn entity_sound_id(raw: &str) -> Option<String> {
    crate::conversion::sounds::normalize_legacy_sound_id(raw)
}

pub(super) fn entity_sound_field(sound: &str) -> String {
    java_field_name(&sound.replace(['.', '/', '-'], "_"), "SND")
}

pub(super) fn legacy_sound_event_expression(package: &str, raw: &str) -> Option<String> {
    if let Some(constant) = crate::source::forge::v1_12_2::audio::sound_events::vanilla_sound_constant(raw) {
        return Some(format!(
            "{package}.registry.LegacySounds.vanilla({})",
            java_string_literal(&constant)
        ));
    }
    let sound_id = entity_sound_id(raw)?;
    Some(format!(
        "{package}.registry.ModEntities.{}.get()",
        entity_sound_field(&sound_id)
    ))
}

pub(super) fn entity_sound_ids(entities: &[EntityMetadata]) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for e in entities {
        for s in [&e.behavior.living_sound, &e.behavior.hurt_sound, &e.behavior.death_sound, &e.behavior.step_sound].into_iter().flatten() {
            if let Some(id) = entity_sound_id(s) { out.insert(id); }
        }
        for cue in &e.behavior.sound_cues {
            if let Some(id) = entity_sound_id(&cue.sound) { out.insert(id); }
        }
    }
    out
}

/// Translate explicit vanilla legacy entity class literals into their 1.21.1
/// Mojmap type. Unknown/mod-owned targets deliberately stay LivingEntity.
pub(super) fn legacy_target_entity_class(name: &str) -> &'static str {
    match name.rsplit(['.', '/', '$']).next().unwrap_or(name) {
        "EntityPlayer" | "EntityPlayerMP" | "ServerPlayer" | "Player" => "net.minecraft.world.entity.player.Player.class",
        "EntityVillager" | "Villager" => "net.minecraft.world.entity.npc.Villager.class",
        "EntityAnimal" | "Animal" => "net.minecraft.world.entity.animal.Animal.class",
        "EntityMob" | "EntityMonster" | "Monster" => "net.minecraft.world.entity.monster.Monster.class",
        "EntityCreeper" | "Creeper" => "net.minecraft.world.entity.monster.Creeper.class",
        "EntityZombie" | "Zombie" => "net.minecraft.world.entity.monster.Zombie.class",
        "EntitySkeleton" | "Skeleton" => "net.minecraft.world.entity.monster.Skeleton.class",
        "EntitySpider" | "Spider" => "net.minecraft.world.entity.monster.Spider.class",
        "EntityEnderman" | "EnderMan" => "net.minecraft.world.entity.monster.EnderMan.class",
        "EntityPigZombie" | "EntityZombiePigman" | "ZombifiedPiglin" => "net.minecraft.world.entity.monster.ZombifiedPiglin.class",
        "EntityGhast" | "Ghast" => "net.minecraft.world.entity.monster.Ghast.class",
        "EntityBlaze" | "Blaze" => "net.minecraft.world.entity.monster.Blaze.class",
        "EntitySlime" | "Slime" => "net.minecraft.world.entity.monster.Slime.class",
        "EntityMagmaCube" | "MagmaCube" => "net.minecraft.world.entity.monster.MagmaCube.class",
        "EntityWitch" | "Witch" => "net.minecraft.world.entity.monster.Witch.class",
        "EntityIronGolem" | "IronGolem" => "net.minecraft.world.entity.animal.IronGolem.class",
        "EntityWolf" | "Wolf" => "net.minecraft.world.entity.animal.Wolf.class",
        "EntityOcelot" | "Ocelot" => "net.minecraft.world.entity.animal.Ocelot.class",
        "EntityHorse" | "Horse" => "net.minecraft.world.entity.animal.horse.Horse.class",
        "EntityBat" | "Bat" => "net.minecraft.world.entity.ambient.Bat.class",
        "EntitySquid" | "Squid" => "net.minecraft.world.entity.animal.Squid.class",
        "EntityCow" | "Cow" => "net.minecraft.world.entity.animal.Cow.class",
        "EntityPig" | "Pig" => "net.minecraft.world.entity.animal.Pig.class",
        "EntitySheep" | "Sheep" => "net.minecraft.world.entity.animal.Sheep.class",
        "EntityChicken" | "Chicken" => "net.minecraft.world.entity.animal.Chicken.class",
        "EntityRabbit" | "Rabbit" => "net.minecraft.world.entity.animal.Rabbit.class",
        "EntityPolarBear" | "PolarBear" => "net.minecraft.world.entity.animal.PolarBear.class",
        "EntityFox" | "Fox" => "net.minecraft.world.entity.animal.Fox.class",
        "EntityTurtle" | "Turtle" => "net.minecraft.world.entity.animal.Turtle.class",
        "EntityDolphin" | "Dolphin" => "net.minecraft.world.entity.animal.Dolphin.class",
        "EntityGuardian" | "Guardian" => "net.minecraft.world.entity.monster.Guardian.class",
        "EntityElderGuardian" | "ElderGuardian" => "net.minecraft.world.entity.monster.ElderGuardian.class",
        "EntityCaveSpider" | "CaveSpider" => "net.minecraft.world.entity.monster.CaveSpider.class",
        "EntitySilverfish" | "Silverfish" => "net.minecraft.world.entity.monster.Silverfish.class",
        "EntityEndermite" | "Endermite" => "net.minecraft.world.entity.monster.Endermite.class",
        "EntityPhantom" | "Phantom" => "net.minecraft.world.entity.monster.Phantom.class",
        "EntityDrowned" | "Drowned" => "net.minecraft.world.entity.monster.Drowned.class",
        "EntityHusk" | "Husk" => "net.minecraft.world.entity.monster.Husk.class",
        "EntityStray" | "Stray" => "net.minecraft.world.entity.monster.Stray.class",
        "EntityWitherSkeleton" | "WitherSkeleton" => "net.minecraft.world.entity.monster.WitherSkeleton.class",
        "EntityVex" | "Vex" => "net.minecraft.world.entity.monster.Vex.class",
        "EntityEvoker" | "Evoker" => "net.minecraft.world.entity.monster.Evoker.class",
        "EntityVindicator" | "Vindicator" => "net.minecraft.world.entity.monster.Vindicator.class",
        "EntityPillager" | "Pillager" => "net.minecraft.world.entity.monster.Pillager.class",
        "EntityRavager" | "Ravager" => "net.minecraft.world.entity.monster.Ravager.class",
        "EntityShulker" | "Shulker" => "net.minecraft.world.entity.monster.Shulker.class",
        "EntityPiglin" | "Piglin" => "net.minecraft.world.entity.monster.piglin.Piglin.class",
        "EntityPiglinBrute" | "PiglinBrute" => "net.minecraft.world.entity.monster.piglin.PiglinBrute.class",
        "EntityHoglin" | "Hoglin" => "net.minecraft.world.entity.monster.hoglin.Hoglin.class",
        "EntityZoglin" | "Zoglin" => "net.minecraft.world.entity.monster.hoglin.Zoglin.class",
        "EntityStrider" | "Strider" => "net.minecraft.world.entity.monster.Strider.class",
        "EntityLlama" | "Llama" => "net.minecraft.world.entity.animal.horse.Llama.class",
        _ => "net.minecraft.world.entity.LivingEntity.class",
    }
}

/// Resolve target classes against the current import graph before falling back to
/// the broad LivingEntity base. Registered modded targets are emitted using their
/// own generated entity class, preserving the source's target selector semantics.
pub(super) fn legacy_target_entity_class_with_entities(
    name: &str,
    entities: &[EntityMetadata],
) -> String {
    let simple = name.rsplit(|ch| ch == '.' || ch == '/' || ch == '$')
        .next().unwrap_or(name);
    let vanilla = legacy_target_entity_class(simple);
    if vanilla != "net.minecraft.world.entity.LivingEntity.class" {
        return vanilla.to_owned();
    }
    entities.iter()
        .find(|entity| {
            entity.class_name.rsplit(|ch| ch == '.' || ch == '/' || ch == '$')
                .next().unwrap_or(&entity.class_name) == simple
        })
        .map(|entity| format!("{}.class", generated_entity_class(entity)))
        .unwrap_or_else(|| vanilla.to_owned())
}

/// Returns (Java expression, note); unsupported tasks remain visible as TODO comments and in analysis.
pub(super) fn map_ai_task(task: &AiTask) -> (Option<String>, String) {
    map_ai_task_with_entities(task, &[])
}

pub(super) fn map_ai_task_with_entities(
    task: &AiTask,
    entities: &[EntityMetadata],
) -> (Option<String>, String) {
    let numbers: Vec<f64> = task.args.iter().filter_map(|arg| arg.parse::<f64>().ok()).collect();
    let class_arg = task.args.iter().find(|arg| {
        arg.starts_with("Entity")
            || arg.ends_with("Player")
            || arg.ends_with("Villager")
            || legacy_target_entity_class(arg) != "net.minecraft.world.entity.LivingEntity.class"
    });
    let target_class = match class_arg {
        Some(value) => legacy_target_entity_class_with_entities(value, entities),
        None => "net.minecraft.world.entity.LivingEntity.class".to_owned(),
    };
    let g = "net.minecraft.world.entity.ai.goal";
    let name = task.class_name.as_str();
    let lower = name.to_ascii_lowercase();
    let speed = |index: usize, default: f64| numbers.get(index).copied().unwrap_or(default);

    let check_no_action_time = task.args.iter()
        .find(|arg| arg.as_str() == "true" || arg.as_str() == "false")
        .is_some_and(|arg| arg == "true");
    let expression = if task.target {
        match name {
            "EntityAIHurtByTarget" | "HurtByTargetGoal" =>
                Some(format!("new {g}.target.HurtByTargetGoal(this)")),
            "EntityAIOwnerHurtByTarget" | "OwnerHurtByTargetGoal" =>
                Some(format!("new {g}.target.OwnerHurtByTargetGoal(this)")),
            "EntityAIOwnerHurtTarget" | "OwnerHurtTargetGoal" =>
                Some(format!("new {g}.target.OwnerHurtTargetGoal(this)")),
            // Tamed companions go after rival (untamed) members of their own kind within range.
            "MyEntityAIJealousy" if numbers.len() >= 2 =>
                Some(format!(
                    "new {g}.target.NearestAttackableTargetGoal<net.minecraft.world.entity.LivingEntity>(this, net.minecraft.world.entity.LivingEntity.class, {}, true, false, rival -> ((net.minecraft.world.entity.Entity) this) instanceof net.minecraft.world.entity.TamableAnimal self && self.isTame() && !self.isOrderedToSit() && self.getOwner() != null && rival.getClass() == this.getClass() && rival instanceof net.minecraft.world.entity.TamableAnimal other && !other.isTame() && this.distanceToSqr(rival) < {:?}D)",
                    numbers[1] as i32, numbers[0] * numbers[0])),
            // Girlfriend turns on players/Boyfriends on Valentine's Day (Feb 14) unless she has "feelingBetter".
            "MyValentineTarget" => {
                let want_player = task.args.iter().any(|arg| arg.contains("EntityPlayer") || arg.contains("Player"));
                let range = numbers.first().copied().unwrap_or(16.0);
                let check = if want_player { "t instanceof net.minecraft.world.entity.player.Player".to_owned() }
                    else { "net.minecraft.core.registries.BuiltInRegistries.ENTITY_TYPE.getKey(t.getType()).getPath().equals(\"boyfriend\")".to_owned() };
                Some(format!(
                    "new {g}.target.NearestAttackableTargetGoal<net.minecraft.world.entity.LivingEntity>(this, net.minecraft.world.entity.LivingEntity.class, 0, true, true, t -> java.time.LocalDate.now().getMonthValue() == 2 && java.time.LocalDate.now().getDayOfMonth() == 14 && {check} && this.distanceToSqr(t) < {:?}D)",
                    range * range))
            }
            "EntityAINearestAttackableTarget" | "EntityAINearestAttackableTargetOld" |
            "NearestAttackableTargetGoal" =>
                Some(format!("new {g}.target.NearestAttackableTargetGoal<>(this, {target_class}, true)")),
            _ if lower.contains("hurtby") =>
                Some(format!("new {g}.target.HurtByTargetGoal(this)")),
            _ if lower.contains("nearestattackabletarget") || lower.contains("targetgoal") =>
                Some(format!("new {g}.target.NearestAttackableTargetGoal<>(this, {target_class}, true)")),
            _ => None,
        }
    } else {
        match name {
            "EntityAISwimming" | "FloatGoal" =>
                Some(format!("new {g}.FloatGoal(this)")),
            "EntityAIWander" | "RandomStrollGoal" =>
                Some(format!("new {g}.RandomStrollGoal(this, {:?}D)", speed(0, 1.0))),
            "EntityAIWanderAvoidWater" | "WaterAvoidingRandomStrollGoal" =>
                Some(format!("new {g}.WaterAvoidingRandomStrollGoal(this, {:?}D)", speed(0, 1.0))),
            "WaterAvoidingRandomFlyingGoal" =>
                Some(format!("new {g}.WaterAvoidingRandomFlyingGoal(this, {:?}D)", speed(0, 1.0))),
            "EntityAIRandomFly" | "RandomFlyingGoal" =>
                Some(format!("new {g}.WaterAvoidingRandomFlyingGoal(this, {:?}D)", speed(0, 1.0))),
            "EntityAIWatchClosest" | "EntityAIWatchClosest2" | "LookAtPlayerGoal" =>
                Some(format!("new {g}.LookAtPlayerGoal(this, {target_class}, {:?}F)", speed(0, 8.0))),
            "EntityAILookAround" | "EntityAILookIdle" | "RandomLookAroundGoal" =>
                Some(format!("new {g}.RandomLookAroundGoal(this)")),
            "EntityAIPanic" | "PanicGoal" =>
                Some(format!("new {g}.PanicGoal(this, {:?}D)", speed(0, 1.25))),
            "EntityAIAttackOnCollide" | "EntityAIAttackMelee" | "MeleeAttackGoal" =>
                Some(format!("new {g}.MeleeAttackGoal(this, {:?}D, true)", speed(0, 1.0))),
            "MyEntityAIFollowOwner" | "EntityAIFollowOwner" | "FollowOwnerGoal" =>
                Some(format!("new {g}.FollowOwnerGoal(this, {:?}D, {:?}F, {:?}F)", speed(0, 1.0), speed(1, 10.0), speed(2, 2.0))),
            "EntityAIMate" | "BreedGoal" =>
                Some(format!("new {g}.BreedGoal(this, {:?}D)", speed(0, 1.0))),
            "EntityAIMoveThroughVillage" | "MoveThroughVillageGoal" =>
                Some(format!(
                    "net.minecraft.world.entity.ai.util.GoalUtils.hasGroundPathNavigation(this) ? new {g}.MoveThroughVillageGoal(this, {:?}D, {}, 4, () -> false) : new {g}.RandomLookAroundGoal(this)",
                    speed(0, 1.0), numbers.get(1).copied().unwrap_or(0.0) != 0.0)),
            "EntityAIMoveIndoors" | "MoveIndoorsGoal" =>
                Some(format!(
                    "net.minecraft.world.entity.ai.util.GoalUtils.hasGroundPathNavigation(this) ? new {g}.MoveTowardsRestrictionGoal(this, 1.0D) : new {g}.RandomLookAroundGoal(this)")),
            "EntityAITempt" | "TemptGoal" => {
                // Keep the real Items/Blocks field from source or bytecode. An unresolved
                // item is not silently replaced with an unrelated vanilla food.
                let item = task.args.iter().find_map(|arg| {
                    if arg == "Blocks.field_150328_O" || arg == "field_150328_O" {
                        return Some("minecraft:poppy".to_owned());
                    }
                    if arg.starts_with("Items.") || arg.starts_with("Blocks.") {
                        return crate::source::forge::v1_7_10::mappings::vanilla_item_for_field(arg);
                    }
                    let start = arg.find("field_")?;
                    let field: String = arg[start..].chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
                    if field == "field_150328_O" { return Some("minecraft:poppy".to_owned()); }
                    crate::source::forge::v1_7_10::mappings::vanilla_item_for_field(&field)
                });
                item.map(|item| format!(
                    "new {g}.TemptGoal(this, {:?}D, net.minecraft.world.item.crafting.Ingredient.of(net.minecraft.core.registries.BuiltInRegistries.ITEM.get(net.minecraft.resources.ResourceLocation.parse({item:?}))), {})",
                    speed(0, 1.0), numbers.get(1).copied().unwrap_or(0.0) != 0.0))
            }
            "EntityAIOpenDoor" | "OpenDoorGoal" =>
                Some(format!("new {g}.OpenDoorGoal(this, true)")),
            "EntityAIMoveTowardsRestriction" | "MoveTowardsRestrictionGoal" =>
                Some(format!("new {g}.MoveTowardsRestrictionGoal(this, {:?}D)", speed(0, 1.0))),
            "EntityAIMoveTowardsTarget" | "MoveTowardsTargetGoal" =>
                Some(format!("new {g}.MoveTowardsTargetGoal(this, {:?}D, {})",
                    speed(0, 1.0), numbers.get(1).copied().unwrap_or(8.0) as i32)),
            "EntityAIFollowParent" | "FollowParentGoal" =>
                Some(format!("new {g}.FollowParentGoal(this, {:?}D)", speed(0, 1.0))),
            "EntityAISit" | "SitWhenOrderedToGoal" =>
                Some(format!("new {g}.SitWhenOrderedToGoal(this)")),
            "EntityAIFleeSun" | "FleeSunGoal" =>
                Some(format!("new {g}.FleeSunGoal(this, {:?}D)", speed(0, 1.0))),
            "EntityAILeapAtTarget" | "LeapAtTargetGoal" =>
                Some(format!("new {g}.LeapAtTargetGoal(this, {:?}F)", speed(0, 0.4))),
            "EntityAIAvoidEntity" | "MyEntityAIAvoidEntity" | "AvoidEntityGoal" if numbers.len() >= 3 =>
                Some(format!("new {g}.AvoidEntityGoal<>(this, {target_class}, {:?}F, {:?}D, {:?}D)",
                    numbers[0], numbers[1], numbers[2])),
            "EntityAIRandomSwimming" | "RandomSwimmingGoal" =>
                Some(format!("new {g}.RandomSwimmingGoal(this, {:?}D, {})",
                    speed(0, 1.0), numbers.get(1).copied().unwrap_or(40.0) as i32)),
            // The following goals accept the generated Mob/PathfinderMob base classes,
            // so they can be used without pretending a custom LIS mob is a vanilla
            // Creeper, Wolf, Horse, Dolphin, or other specialized entity subtype.
            "EntityAIBreakDoor" | "BreakDoorGoal" => {
                let difficulty = "difficulty -> difficulty == net.minecraft.world.Difficulty.HARD";
                if let Some(time) = numbers.first() {
                    Some(format!("new {g}.BreakDoorGoal(this, {}, {difficulty})", time.round() as i32))
                } else {
                    Some(format!("new {g}.BreakDoorGoal(this, {difficulty})"))
                }
            }
            "EntityAIFollowMob" | "FollowMobGoal" => Some(format!(
                "new {g}.FollowMobGoal(this, {:?}D, {:?}F, {:?}F)",
                speed(0, 1.0), speed(1, 2.0), speed(2, 10.0)
            )),
            "EntityAIFollowBoat" | "FollowBoatGoal" =>
                Some(format!("new {g}.FollowBoatGoal(this)")),
            "EntityAIRestrictSun" | "RestrictSunGoal" =>
                Some(format!("new {g}.RestrictSunGoal(this)")),
            "EntityAITryFindWater" | "EntityAIFindWater" | "TryFindWaterGoal" =>
                Some(format!("new {g}.TryFindWaterGoal(this)")),
            "EntityAIBreathAir" | "BreathAirGoal" =>
                Some(format!("new {g}.BreathAirGoal(this)")),
            "EntityAIStrollThroughVillage" | "StrollThroughVillageGoal" => {
                let interval = numbers.first().copied().unwrap_or(10.0).round().clamp(1.0, 1200.0) as i32;
                Some(format!("new {g}.StrollThroughVillageGoal(this, {interval})"))
            }
            "EntityAIMoveBackToVillage" | "MoveBackToVillageGoal" => Some(format!(
                "new {g}.MoveBackToVillageGoal(this, {:?}D, {check_no_action_time})",
                speed(0, 1.0)
            )),
            "EntityAIOcelotAttack" | "OcelotAttackGoal" =>
                Some(format!("new {g}.OcelotAttackGoal(this)")),
            "EntityAIClimbOnTopOfPowderSnow" | "ClimbOnTopOfPowderSnowGoal" =>
                Some(format!("new {g}.ClimbOnTopOfPowderSnowGoal(this, this.level())")),
            "EatBlockGoal" =>
                Some(format!("new {g}.EatBlockGoal(this)")),
            _ if lower.contains("wander") || lower.contains("stroll") =>
                Some(format!("new {g}.RandomStrollGoal(this, 1.0D)")),
            _ if lower.contains("attack") || lower.contains("melee") =>
                Some(format!("new {g}.MeleeAttackGoal(this, 1.0D, true)")),
            _ if lower.contains("swim") =>
                Some(format!("new {g}.FloatGoal(this)")),
            _ => None,
        }
    };

    let note = match &expression {
        Some(_) if name.starts_with("EntityAI") || name.ends_with("Goal") => String::new(),
        Some(_) => format!(" // approximates custom AI {name}"),
        None => format!(" // TODO: no 1.21 equivalent mapped for {name}"),
    };
    (expression, note)
}



pub(super) fn generate_raw_cube_entity_java(
    package: &str,
    entity: &EntityMetadata,
    pickup: &NativeRawCubePickupPlan,
) -> String {
    let class_name = generated_entity_class(entity);
    let default_item = pickup.item_ids.first().cloned().unwrap_or_default();
    let mut item_cases = String::new();
    for item_id in &pickup.item_ids {
        let field = java_field_name(item_id, "ITEM");
        item_cases.push_str(&format!(
            "            case \"{item_id}\" -> new ItemStack(ModItems.{field}.get(), this.getRawCubeCount());\n"
        ));
    }
    format!(r#"package {package}.entity;

import {package}.registry.ModItems;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.network.syncher.EntityDataAccessor;
import net.minecraft.network.syncher.EntityDataSerializers;
import net.minecraft.network.syncher.SynchedEntityData;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.InteractionResult;
import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.PathfinderMob;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.level.Level;

public final class {class_name} extends PathfinderMob {{
    private static final EntityDataAccessor<String> RAW_CUBE_ITEM =
        SynchedEntityData.defineId({class_name}.class, EntityDataSerializers.STRING);
    private static final EntityDataAccessor<Integer> RAW_CUBE_COUNT =
        SynchedEntityData.defineId({class_name}.class, EntityDataSerializers.INT);

    public {class_name}(EntityType<? extends PathfinderMob> entityType, Level level) {{
        super(entityType, level);
        this.setNoAi(true);
        // Keep vanilla gravity so dropped raw cubes fall and settle naturally.
        this.setInvulnerable(true);
    }}

    @Override
    protected void defineSynchedData(SynchedEntityData.Builder builder) {{
        super.defineSynchedData(builder);
        builder.define(RAW_CUBE_ITEM, "{default_item}");
        builder.define(RAW_CUBE_COUNT, 1);
    }}

    public void setRawCubeItemId(String itemId) {{
        this.entityData.set(RAW_CUBE_ITEM, itemId == null ? "{default_item}" : itemId);
    }}

    public String getRawCubeItemId() {{
        return this.entityData.get(RAW_CUBE_ITEM);
    }}

    public void setRawCubeCount(int count) {{
        this.entityData.set(RAW_CUBE_COUNT, Math.max(1, Math.min(64, count)));
    }}

    public int getRawCubeCount() {{
        return this.entityData.get(RAW_CUBE_COUNT);
    }}

    private ItemStack createRawCubeStack() {{
        return switch (this.getRawCubeItemId()) {{
{item_cases}            default -> ItemStack.EMPTY;
        }};
    }}

    @Override
    public void addAdditionalSaveData(CompoundTag tag) {{
        super.addAdditionalSaveData(tag);
        tag.putString("RawCubeItem", this.getRawCubeItemId());
        tag.putInt("RawCubeCount", this.getRawCubeCount());
    }}

    @Override
    public void readAdditionalSaveData(CompoundTag tag) {{
        super.readAdditionalSaveData(tag);
        if (tag.contains("RawCubeItem")) this.setRawCubeItemId(tag.getString("RawCubeItem"));
        if (tag.contains("RawCubeCount")) this.setRawCubeCount(tag.getInt("RawCubeCount"));
    }}

    @Override
    public InteractionResult mobInteract(Player player, InteractionHand hand) {{
        if (this.level().isClientSide) return InteractionResult.SUCCESS;
        ItemStack stack = this.createRawCubeStack();
        if (stack.isEmpty()) {{
            this.discard();
            return InteractionResult.CONSUME;
        }}
        boolean inserted = player.getInventory().add(stack);
        if (inserted || stack.isEmpty()) {{
            this.discard();
        }} else {{
            this.setRawCubeCount(stack.getCount());
        }}
        return InteractionResult.CONSUME;
    }}

    @Override
    public boolean isPickable() {{
        return !this.isRemoved();
    }}

    @Override
    protected void registerGoals() {{
        // The original pickup cube is stationary and has no AI goals.
    }}
}}
"#)
}

pub(super) fn generate_raw_cube_item_java(
    package: &str,
    entity: &EntityMetadata,
    _pickup: &NativeRawCubePickupPlan,
) -> String {
    let class_name = generated_entity_class(entity);
    let entity_field = java_field_name(&entity.registry_name, "ENTITY");
    format!(r#"package {package}.item;

import {package}.entity.{class_name};
import {package}.registry.ModEntities;
import java.util.List;
import net.minecraft.network.chat.Component;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.level.Level;

public final class RawCubeItem extends Item {{
    private final String rawCubeId;
    private final List<Component> legacyLore;

    public RawCubeItem(Item.Properties properties, String rawCubeId, List<Component> legacyLore) {{
        super(properties);
        this.rawCubeId = rawCubeId;
        this.legacyLore = List.copyOf(legacyLore);
    }}

    @Override
    public boolean hasCustomEntity(ItemStack stack) {{
        return true;
    }}

    @Override
    public Entity createEntity(Level level, Entity location, ItemStack stack) {{
        {class_name} cube = new {class_name}(ModEntities.{entity_field}.get(), level);
        cube.setRawCubeItemId(this.rawCubeId);
        cube.setRawCubeCount(stack.getCount());
        cube.moveTo(location.getX(), location.getY(), location.getZ(), location.getYRot(), 0.0F);
        cube.setDeltaMovement(location.getDeltaMovement());
        cube.hasImpulse = true;
        return cube;
    }}

    @Override
    public void appendHoverText(
        ItemStack stack,
        Item.TooltipContext context,
        List<Component> tooltipComponents,
        TooltipFlag tooltipFlag
    ) {{
        super.appendHoverText(stack, context, tooltipComponents, tooltipFlag);
        tooltipComponents.addAll(this.legacyLore);
    }}
}}
"#)
}

pub(super) fn generate_entity_java(
    package: &str,
    entity: &EntityMetadata,
    raw_cube_pickup: Option<&NativeRawCubePickupPlan>,
    deviant_input: Option<&LegacyDeviantEntityInput>,
) -> String {
    generate_entity_java_with_mutation(package, entity, raw_cube_pickup, deviant_input, false, false, false, None, None, None, None, &[])
}

pub(super) fn generate_entity_java_with_mutation(
    package: &str,
    entity: &EntityMetadata,
    raw_cube_pickup: Option<&NativeRawCubePickupPlan>,
    deviant_input: Option<&LegacyDeviantEntityInput>,
    has_mutation_state: bool,
    is_imax_attack_immune: bool,
    is_conditional_damage_immune: bool,
    max_attack_entity_hooks: Option<&crate::conversion::entities::legacy_interactions::LegacyMaxAttackEntityHooks>,
    mutation_attack: Option<&LegacyMutationAttackBehavior>,
    supermutation_ai: Option<&crate::conversion::entities::legacy_interactions::LegacySupermutationAiBehavior>,
    ranged_projectile: Option<&ProjectileRecord>,
    registered_entities: &[EntityMetadata],
) -> String {
    if let Some(pickup) = raw_cube_pickup {
        return generate_raw_cube_entity_java(package, entity, pickup);
    }
    let class_name = generated_entity_class(entity);
    let multiversal_ghost = compact(&entity.class_name).contains("multiverseghost");
    let multiversal_ghost_members = if multiversal_ghost {
        r#"
    private static final net.minecraft.network.syncher.EntityDataAccessor<String> MODPORT_GHOST_OWNER =
        net.minecraft.network.syncher.SynchedEntityData.defineId(CLASS_NAME.class, net.minecraft.network.syncher.EntityDataSerializers.STRING);
    private static final net.minecraft.network.syncher.EntityDataAccessor<Integer> MODPORT_GHOST_POSE =
        net.minecraft.network.syncher.SynchedEntityData.defineId(CLASS_NAME.class, net.minecraft.network.syncher.EntityDataSerializers.INT);
    private final java.util.Set<java.util.UUID> modportGhostHits = new java.util.HashSet<>();

    @Override
    protected void defineSynchedData(net.minecraft.network.syncher.SynchedEntityData.Builder builder) {
        super.defineSynchedData(builder);
        builder.define(MODPORT_GHOST_OWNER, "");
        builder.define(MODPORT_GHOST_POSE, 0);
    }

    public int getMultiversalPose() {
        return this.entityData.get(MODPORT_GHOST_POSE);
    }

    public String getMultiversalOwner() {
        return this.entityData.get(MODPORT_GHOST_OWNER);
    }

    @Override
    public void initializeMultiversalOwner(String ownerId, int pose) {
        this.entityData.set(MODPORT_GHOST_OWNER, ownerId);
        this.entityData.set(MODPORT_GHOST_POSE, net.minecraft.util.Mth.clamp(pose, 0, 2));
        if (!this.level().isClientSide()) {
            this.getPersistentData().putString("modport_multiversal_owner", ownerId);
        }
    }

    @Override
    public void tick() {
        super.tick();
        if (this.level().isClientSide()) return;
        net.minecraft.nbt.CompoundTag data = this.getPersistentData();
        if (this.tickCount >= 30) {
            this.discard();
            return;
        }
        String ownerId = data.getString("modport_multiversal_owner");
        if (!ownerId.isEmpty() && this.entityData.get(MODPORT_GHOST_OWNER).isEmpty()) {
            this.entityData.set(MODPORT_GHOST_OWNER, ownerId);
            this.entityData.set(MODPORT_GHOST_POSE, this.getRandom().nextInt(3));
        }
        net.minecraft.world.phys.Vec3 motion = new net.minecraft.world.phys.Vec3(
            data.getDouble("modport_multiversal_motion_x"),
            data.getDouble("modport_multiversal_motion_y"),
            data.getDouble("modport_multiversal_motion_z")
        );
        this.setDeltaMovement(motion);
        this.hasImpulse = true;
        data.putDouble("modport_multiversal_motion_x", motion.x * 1.15D);
        data.putDouble("modport_multiversal_motion_y", motion.y * 1.15D);
        data.putDouble("modport_multiversal_motion_z", motion.z * 1.15D);
        net.minecraft.world.phys.AABB sweptBounds = this.getBoundingBox().expandTowards(motion).inflate(0.8D);
        if (ownerId.isEmpty()) return;
        java.util.UUID ownerUuid;
        try {
            ownerUuid = java.util.UUID.fromString(ownerId);
        } catch (IllegalArgumentException ignored) {
            return;
        }
        net.minecraft.world.entity.player.Player owner = this.level().getPlayerByUUID(ownerUuid);
        if (owner == null) return;
        net.minecraft.world.phys.Vec3 sweepStart = this.position().add(0.0D, this.getBbHeight() * 0.5D, 0.0D);
        net.minecraft.world.phys.Vec3 sweepEnd = sweepStart.add(motion);
        for (net.minecraft.world.entity.LivingEntity target : this.level().getEntitiesOfClass(
            net.minecraft.world.entity.LivingEntity.class, sweptBounds,
            candidate -> candidate != owner && candidate != this
        )) {
            boolean crossed = target.getBoundingBox().inflate(0.45D).clip(sweepStart, sweepEnd).isPresent();
            if (!crossed || !this.modportGhostHits.add(target.getUUID())) continue;
            PACKAGE_NAME.combat.CombatDamage.dealTrueDamage(
                owner, target, (float)(target.getMaxHealth() * 0.7D)
            );
        }
    }
"#.replace("CLASS_NAME", &class_name).replace("PACKAGE_NAME", package)
    } else {
        String::new()
    };
    let imax_attack_immune_constructor = if is_imax_attack_immune {
        "        this.getPersistentData().putBoolean(\"modport_legacy_imax_attack_immune\", true);\n"
    } else {
        ""
    };
    let conditional_damage_immune_constructor = if is_conditional_damage_immune {
        "        this.getPersistentData().putBoolean(\"modport_legacy_conditional_damage_immune\", true);\n"
    } else { "" };
    let max_attack_entity_hooks_constructor = max_attack_entity_hooks.map(|hooks| {
        let mut code = String::new();
        if let Some(multiplier) = hooks.hit_effect_multiplier {
            code.push_str(&format!(
                "        this.getPersistentData().putFloat(\"modport_legacy_hit_effect_multiplier\", {:.6}F);\n",
                multiplier
            ));
        }
        if let Some(additive) = hooks.hit_effect_additive {
            code.push_str(&format!(
                "        this.getPersistentData().putFloat(\"modport_legacy_hit_effect_additive\", {:.6}F);\n",
                additive
            ));
        }
        if let Some(resistance) = hooks.knockback_resistance {
            code.push_str(&format!(
                "        this.getPersistentData().putFloat(\"modport_legacy_knockback_resistance\", {:.6}F);\n",
                resistance
            ));
        }
        if let Some(owner_only) = hooks.conditional_damage_owner_only {
            code.push_str(&format!(
                "        this.getPersistentData().putBoolean(\"modport_legacy_conditional_damage_owner_only\", {});\n",
                owner_only
            ));
        }
        code
    }).unwrap_or_default();
    let ghost_interface = if multiversal_ghost {
        format!(" implements {package}.combat.RightClickTrueDamage.MultiversalGhostOwner")
    } else {
        String::new()
    };
    let ghost_constructor = if multiversal_ghost {
        "        this.setNoAi(true);\n        this.setNoGravity(true);\n        this.setInvulnerable(true);\n        this.noPhysics = true;\n".to_owned()
    } else {
        String::new()
    };
    let mutation_state = if has_mutation_state {
        r#"
    private static final net.minecraft.network.syncher.EntityDataAccessor<Integer> LEGACY_MUTATION =
        net.minecraft.network.syncher.SynchedEntityData.defineId(CLASS_NAME.class, net.minecraft.network.syncher.EntityDataSerializers.INT);

    @Override
    protected void defineSynchedData(net.minecraft.network.syncher.SynchedEntityData.Builder builder) {
        super.defineSynchedData(builder);
        builder.define(LEGACY_MUTATION, 0);
    }

    public int getLegacyMutation() {
        return this.entityData.get(LEGACY_MUTATION);
    }

    public void setLegacyMutation(int mutation) {
        int value = net.minecraft.util.Mth.clamp(mutation, 0, 3);
        this.entityData.set(LEGACY_MUTATION, value);
        if (!this.level().isClientSide()) {
            this.getPersistentData().putInt("modport_legacy_mutation", value);
        }
    }

    @Override
    public void tick() {
        super.tick();
        if (this.level().isClientSide() || this.getLegacyMutation() <= 0
                || this.getLegacyMutation() >= 3 || this.getMaxHealth() <= 0.0F) return;
        double healthRatio = this.getHealth() / this.getMaxHealth();
        int nextStage = healthRatio <= 0.33D ? 3 : healthRatio <= 0.66D ? 2 : 1;
        if (nextStage > this.getLegacyMutation()) this.setLegacyMutation(nextStage);
    }

    @Override
    public void addAdditionalSaveData(net.minecraft.nbt.CompoundTag tag) {
        super.addAdditionalSaveData(tag);
        tag.putInt("LegacyMutation", this.getLegacyMutation());
    }

    @Override
    public void readAdditionalSaveData(net.minecraft.nbt.CompoundTag tag) {
        super.readAdditionalSaveData(tag);
        this.setLegacyMutation(tag.contains("LegacyMutation")
            ? tag.getInt("LegacyMutation") : tag.getInt("modport_legacy_mutation"));
    }
"#.replace("CLASS_NAME", &class_name)
    } else { String::new() };
    let behavior = &entity.behavior;
    let ranged_delay = supermutation_ai.and_then(|ai| {
        Some((
            ai.ranged_attack_delay_base?,
            ai.ranged_attack_delay_per_mutation?,
            ai.ranged_attack_delay_default.unwrap_or(ai.ranged_attack_delay_base?),
        ))
    }).filter(|_| has_mutation_state);
    let ranged_attack_goal_members = if ranged_delay.is_some() {
        r#"
    private static final class LegacyMutableRangedAttackGoal extends net.minecraft.world.entity.ai.goal.Goal {
        private final net.minecraft.world.entity.Mob mob;
        private final java.util.function.IntSupplier attackDelay;
        private final java.util.function.Consumer<net.minecraft.world.entity.LivingEntity> attack;
        private final Runnable beforeShoot;
        private final double maxDistance;
        private int attackTimer;

        private LegacyMutableRangedAttackGoal(
            net.minecraft.world.entity.Mob mob,
            java.util.function.IntSupplier attackDelay,
            double maxDistance,
            java.util.function.Consumer<net.minecraft.world.entity.LivingEntity> attack,
            Runnable beforeShoot
        ) {
            this.mob = mob;
            this.attackDelay = attackDelay;
            this.maxDistance = maxDistance;
            this.attack = attack;
            this.beforeShoot = beforeShoot;
            this.setFlags(java.util.EnumSet.noneOf(net.minecraft.world.entity.ai.goal.Goal.Flag.class));
        }

        @Override
        public boolean canUse() {
            return this.mob.getTarget() != null;
        }

        @Override
        public boolean canContinueToUse() {
            return this.mob.getTarget() != null;
        }

        @Override
        public void start() {
            this.attackTimer = 0;
        }

        @Override
        public void stop() {
            this.mob.setTarget(null);
        }

        @Override
        public void tick() {
            net.minecraft.world.entity.LivingEntity target = this.mob.getTarget();
            if (target == null) return;
            int delay = Math.max(1, this.attackDelay.getAsInt());
            if (Math.sqrt(this.mob.distanceToSqr(target)) < this.maxDistance
                    && this.mob.getSensing().hasLineOfSight(target)) {
                ++this.attackTimer;
                if (this.attackTimer == delay - 10) this.beforeShoot.run();
                if (this.attackTimer == delay) {
                    this.attack.accept(target);
                    this.attackTimer = delay * -2;
                }
            } else if (this.attackTimer > 0) {
                --this.attackTimer;
            }
        }
    }

"#.to_owned()
    } else {
        String::new()
    };
    let ranged_before_shoot_method = supermutation_ai
        .and_then(|behavior| behavior.ranged_before_shoot_sound.as_deref())
        .and_then(|sound| legacy_sound_event_expression(package, sound))
        .map(|sound_expression| format!(
            "    private void playLegacyRangedBeforeShootSound() {{\n        net.minecraft.sounds.SoundEvent beforeSound = {sound_expression};\n        if (beforeSound != null) {{\n            float beforePitch = (this.getRandom().nextFloat() - this.getRandom().nextFloat()) * 0.2F + 1.0F;\n            this.level().playSound(null, this.blockPosition(), beforeSound, net.minecraft.sounds.SoundSource.HOSTILE, 10.0F, beforePitch);\n        }}\n    }}\n",
        ))
        .unwrap_or_default();
    let ranged_attack_projectile_method = if ranged_delay.is_some() {
        let shot_sound = supermutation_ai
            .and_then(|behavior| behavior.ranged_attack_sound.as_deref())
            .and_then(|sound| legacy_sound_event_expression(package, sound))
            .map(|sound_expression| format!(
                "        net.minecraft.sounds.SoundEvent shotSound = {sound_expression};\n        if (shotSound != null) {{\n            float shotPitch = (this.getRandom().nextFloat() - this.getRandom().nextFloat()) * 0.2F + 1.0F;\n            this.level().playSound(null, this.blockPosition(), shotSound, net.minecraft.sounds.SoundSource.HOSTILE, 10.0F, shotPitch);\n        }}\n",
            ))
            .unwrap_or_default();
        let factory_arguments = supermutation_ai
            .map(|behavior| behavior.ranged_projectile_factory_arguments.as_slice())
            .unwrap_or(&[]);
        let factory_prefix_supported = factory_arguments.len() >= 7
            && (factory_arguments[0].to_ascii_lowercase().contains("world")
                || factory_arguments[0].contains("field_70170_p"))
            && (factory_arguments[1].contains("parent") || factory_arguments[1].contains("owner"))
            && factory_arguments[2].trim() == "x"
            && factory_arguments[3].trim() == "y"
            && factory_arguments[4].trim() == "z";
        let factory_comment = if factory_arguments.is_empty() {
            "// Original projectile factory was unavailable (compiled-only or unsupported); using the generated fallback.\n".to_owned()
        } else {
            format!(
                "// Recovered source projectile factory arguments: {}\n",
                factory_arguments.join(", ").replace("*/", "* /").replace('\r', " ").replace('\n', " ")
            )
        };
        let spawn_expression = ranged_projectile
            .filter(|projectile| projectile.is_fireball && factory_prefix_supported)
            .map(|projectile| {
                let generated_class = generated_projectile_class(projectile);
                let field = projectile_entity_field(projectile);
                let power = supermutation_ai
                    .and_then(|behavior| behavior.ranged_projectile_explosion_power)
                    .unwrap_or(4);
                let divisor = supermutation_ai
                    .and_then(|behavior| behavior.ranged_projectile_damage_divisor)
                    .unwrap_or(0);
                format!(
                    "        {generated_class} projectile = new {generated_class}({package}.registry.ModEntities.{field}.get(), this.level(), this, direction, {power}, {divisor});\n"
                )
            })
            .unwrap_or_else(|| {
                "        net.minecraft.world.entity.projectile.LargeFireball projectile = new net.minecraft.world.entity.projectile.LargeFireball(this.level(), this, direction, 4);\n".to_owned()
            });
        format!(
            r#"
    private void fireLegacyRangedProjectile(net.minecraft.world.entity.LivingEntity target) {{
        if (this.level().isClientSide()) return;
        net.minecraft.world.phys.Vec3 look = this.getLookAngle();
        double spawnX = this.getX() + look.x * 4.0D;
        double spawnY = this.getY() + this.getBbHeight() / 2.0D + 0.5D;
        double spawnZ = this.getZ() + look.z * 4.0D;
        net.minecraft.world.phys.Vec3 direction = new net.minecraft.world.phys.Vec3(
            target.getX() - spawnX,
            target.getY() + target.getBbHeight() / 2.0D - spawnY,
            target.getZ() - spawnZ
        );
{shot_sound}{factory_comment}{spawn_expression}        projectile.setPos(spawnX, spawnY, spawnZ);
        this.level().addFreshEntity(projectile);
    }}
"#,
            spawn_expression = spawn_expression,
            shot_sound = shot_sound,
            factory_comment = factory_comment
        )
    } else {
        String::new()
    };
    let mutation_attack_code = mutation_attack.map(|attack| {
        if attack.deals_true_damage {
            format!(
                "        if (!this.level().isClientSide() && target instanceof net.minecraft.world.entity.LivingEntity livingTarget) {{\n            var damageResult = {package}.combat.CombatDamage.dealTrueDamage(this, livingTarget, (float)(livingTarget.getMaxHealth() * ({base}D + {per}D * this.getLegacyMutation())));\n            hit = damageResult.didSuccessfulHit();\n        }}\n",
                base = attack.divisor_base,
                per = attack.divisor_per_mutation,
            )
        } else {
            format!(
                "        if (!this.level().isClientSide() && target instanceof net.minecraft.world.entity.LivingEntity livingTarget) {{\n            var damageResult = {package}.combat.CombatDamage.dealMaxHealthDamage(this, livingTarget, Math.max(1, (int)Math.round({base}D + {per}D * this.getLegacyMutation())), 1.0F);\n            hit = damageResult.didSuccessfulHit();\n        }}\n",
                base = attack.divisor_base,
                per = attack.divisor_per_mutation,
            )
        }
    }).unwrap_or_default();
    let ai = entity.ai_classes.join(" ").to_ascii_lowercase();
    let has_melee = behavior.tasks.iter().any(|task| {
        let name = task.class_name.to_ascii_lowercase();
        name.contains("melee") || name.contains("attackoncollide") || name.contains("attackmelee")
    }) || ["melee", "attackoncollide", "attackmelee"].iter().any(|t| ai.contains(t));
    let has_ranged = behavior.tasks.iter().any(|task| {
        let name = task.class_name.to_ascii_lowercase();
        name.contains("ranged") || name.contains("floatattack")
            || name.contains("arrowattack") || name.contains("projectile")
    }) || ["ranged", "floatattack", "arrowattack", "projectile"].iter()
        .any(|marker| ai.contains(marker));
    let has_player_target = behavior.tasks.iter().any(|task| {
        task.target && (
            task.args.iter().any(|argument| argument == "Player" || argument == "EntityPlayer" || argument.ends_with("Player"))
            || (task.class_name.to_ascii_lowercase().contains("nearestattackabletarget")
                && !task.args.iter().any(|argument| argument.starts_with("Entity") || argument.ends_with("Player")))
        )
    });
    let has_nearest_target = behavior.tasks.iter().any(|task| {
        task.target && task.class_name.to_ascii_lowercase().contains("nearestattackabletarget")
    }) || ai.contains("nearestattackabletarget");
    let has_hurt_target = behavior.tasks.iter().any(|task| {
        task.target && task.class_name.to_ascii_lowercase().contains("hurtby")
    });
    let hostile_mob = entity_category(entity) == "MONSTER";
    // Some legacy monsters inherit their attack and target selectors from
    // EntityMob/EntityDeviantMob. Those parent tasks are not repeated in every
    // concrete class, so recover a conservative melee/player-target fallback.
    let hostile_melee_fallback = hostile_mob && entity.attack_damage > 0.0
        && !has_melee && !has_ranged && ranged_delay.is_none();
    let mut goals = String::new();
    if behavior.tasks.is_empty() {
        let has_target = ["nearestattackabletarget", "hurtbytarget"].iter().any(|t| ai.contains(t))
            || has_melee || has_ranged || hostile_mob;
        let g = "net.minecraft.world.entity.ai.goal";
        goals.push_str(&format!("        this.goalSelector.addGoal(0, new {g}.FloatGoal(this));\n"));
        if has_melee || hostile_melee_fallback {
            goals.push_str(&format!("        this.goalSelector.addGoal(2, new {g}.MeleeAttackGoal(this, 1.0D, true));\n"));
        }
        goals.push_str(&format!("        this.goalSelector.addGoal(5, new {g}.RandomStrollGoal(this, 1.0D));\n"));
        goals.push_str(&format!("        this.goalSelector.addGoal(6, new {g}.LookAtPlayerGoal(this, net.minecraft.world.entity.player.Player.class, 8.0F));\n"));
        goals.push_str(&format!("        this.goalSelector.addGoal(7, new {g}.RandomLookAroundGoal(this));\n"));
        if has_target {
            goals.push_str(&format!("        this.targetSelector.addGoal(1, new {g}.target.HurtByTargetGoal(this));\n"));
            goals.push_str(&format!("        this.targetSelector.addGoal(2, new {g}.target.NearestAttackableTargetGoal<>(this, net.minecraft.world.entity.player.Player.class, true));\n"));
        }
    } else {
        for task in &behavior.tasks {
            let (expr, note) = map_ai_task_with_entities(task, registered_entities);
            let selector = if task.target { "targetSelector" } else { "goalSelector" };
            let expr = expr.filter(|e| {
                (!e.contains("FollowOwnerGoal") || behavior.tameable)
                    && (!e.contains("SitWhenOrderedToGoal") || behavior.tameable)
                    && (!e.contains("OwnerHurt") || behavior.tameable)
                    && (!e.contains("BreedGoal") || behavior.breedable)
                    && (!e.contains("FollowParentGoal") || behavior.breedable)
            });
            match expr {
                Some(expr) => goals.push_str(&format!("        this.{selector}.addGoal({}, {expr});{note}\n", task.priority)),
                None => goals.push_str(&format!("        //{note} (priority {}, args {:?})\n", task.priority, task.args)),
            }
        }
        if hostile_melee_fallback {
            let g = "net.minecraft.world.entity.ai.goal";
            goals.push_str(&format!("        this.goalSelector.addGoal(2, new {g}.MeleeAttackGoal(this, 1.0D, true));\n"));
        }
        if has_melee || has_ranged || hostile_melee_fallback || ranged_delay.is_some() {
            let g = "net.minecraft.world.entity.ai.goal";
            if !has_hurt_target {
                goals.push_str(&format!("        this.targetSelector.addGoal(1, new {g}.target.HurtByTargetGoal(this));\n"));
            }
            if !behavior.tameable && !has_nearest_target && !has_player_target {
                goals.push_str(&format!("        this.targetSelector.addGoal(2, new {g}.target.NearestAttackableTargetGoal<>(this, net.minecraft.world.entity.player.Player.class, true));\n"));
            }
        }
    }
    if let Some((base, per_mutation, default_delay)) = ranged_delay {
        let before_callback = if supermutation_ai
            .and_then(|behavior| behavior.ranged_before_shoot_sound.as_deref())
            .and_then(|sound| legacy_sound_event_expression(package, sound))
            .is_some() {
                "this::playLegacyRangedBeforeShootSound"
            } else {
                "() -> {}"
            };
        goals.push_str(&format!(
            "        this.goalSelector.addGoal(7, new LegacyMutableRangedAttackGoal(this, () -> {{ int mutation = Math.max(0, this.getLegacyMutation()); return mutation == 0 ? {default_delay} : Math.max(1, (int)Math.round({base}D + {per_mutation}D * mutation)); }}, 64.0D, this::fireLegacyRangedProjectile, {before_callback}));\n",
        ));
    }
    let mut sounds = String::new();
    let sound_method = |value: &Option<String>, signature: &str| -> String {
        if let Some(constant) = value.as_deref().and_then(crate::source::forge::v1_12_2::audio::sound_events::vanilla_sound_constant) {
            return format!(
                "\n    @Override\n    {signature} {{\n        return {package}.registry.LegacySounds.vanilla(\"{constant}\");\n    }}\n"
            );
        }
        match value.as_deref().and_then(entity_sound_id) {
            Some(id) => format!(
                "\n    @Override\n    {signature} {{\n        return {package}.registry.ModEntities.{}.get();\n    }}\n",
                entity_sound_field(&id)
            ),
            None => String::new(),
        }
    };
    sounds.push_str(&sound_method(&behavior.living_sound, "protected net.minecraft.sounds.SoundEvent getAmbientSound()"));
    sounds.push_str(&sound_method(&behavior.hurt_sound, "protected net.minecraft.sounds.SoundEvent getHurtSound(net.minecraft.world.damagesource.DamageSource source)"));
    sounds.push_str(&sound_method(&behavior.death_sound, "protected net.minecraft.sounds.SoundEvent getDeathSound()"));
    let (movement_members, movement_ctor) = if entity.flying_mob {
        goals = goals.replace(
            "new net.minecraft.world.entity.ai.goal.RandomStrollGoal(this, 1.0D)",
            "new net.minecraft.world.entity.ai.goal.WaterAvoidingRandomFlyingGoal(this, 1.0D)",
        );
        if !goals.contains("WaterAvoidingRandomFlyingGoal") {
            goals.push_str("        this.goalSelector.addGoal(5, new net.minecraft.world.entity.ai.goal.WaterAvoidingRandomFlyingGoal(this, 1.0D));\n");
        }
        ("
    @Override
    protected net.minecraft.world.entity.ai.navigation.PathNavigation createNavigation(Level level) {
        net.minecraft.world.entity.ai.navigation.FlyingPathNavigation navigation =
            new net.minecraft.world.entity.ai.navigation.FlyingPathNavigation(this, level);
        navigation.setCanOpenDoors(false);
        navigation.setCanFloat(true);
        navigation.setCanPassDoors(true);
        return navigation;
    }

    @Override
    public boolean isNoGravity() {
        return true;
    }

    @Override
    public boolean causeFallDamage(float distance, float multiplier, net.minecraft.world.damagesource.DamageSource source) {
        return false;
    }

    @Override
    protected void checkFallDamage(double y, boolean onGround, net.minecraft.world.level.block.state.BlockState state, net.minecraft.core.BlockPos pos) {
    }
".to_owned(), "        this.moveControl = new net.minecraft.world.entity.ai.control.FlyingMoveControl(this, 20, true);\n".to_owned())
    } else if entity.water_mob {
        goals = goals.replace(
            "new net.minecraft.world.entity.ai.goal.RandomStrollGoal(this, 1.0D)",
            "new net.minecraft.world.entity.ai.goal.RandomSwimmingGoal(this, 1.0D, 40)",
        );
        if !goals.contains("RandomSwimmingGoal") {
            goals.push_str("        this.goalSelector.addGoal(5, new net.minecraft.world.entity.ai.goal.RandomSwimmingGoal(this, 1.0D, 40));\n");
        }
        ("
    @Override
    protected net.minecraft.world.entity.ai.navigation.PathNavigation createNavigation(Level level) {
        net.minecraft.world.entity.ai.navigation.WaterBoundPathNavigation navigation =
            new net.minecraft.world.entity.ai.navigation.WaterBoundPathNavigation(this, level);
        navigation.setCanFloat(true);
        return navigation;
    }
".to_owned(),
"        this.moveControl = new net.minecraft.world.entity.ai.control.SmoothSwimmingMoveControl(this, 85, 10, 1.0F, 1.0F, false);\n".to_owned())
    } else { (String::new(), String::new()) };

    let supported_path_types = [
        "BLOCKED", "OPEN", "WALKABLE", "WATER", "LAVA", "DANGER_FIRE", "DAMAGE_FIRE",
        "DANGER_OTHER", "DAMAGE_OTHER", "DOOR_WOOD_CLOSED", "DOOR_IRON_CLOSED",
        "FENCE", "RAIL", "UNPASSABLE_RAIL", "POWDER_SNOW"
    ];
    let pathfinding_malus = behavior.pathfinding_malus.iter()
        .filter(|(kind, value)| supported_path_types.contains(&kind.as_str()) && value.is_finite())
        .map(|(kind, value)| format!(
            "        this.setPathfindingMalus(net.minecraft.world.level.pathfinder.PathType.{kind}, {value}F);\n"
        )).collect::<String>();

    let deviant_interaction = if let Some(trade) = deviant_input {
        let input_field = java_field_name(&trade.input_item, "ITEM");
        let output_field = java_field_name(&trade.output_item, "ITEM");
        let source = r#"
    @Override
    public net.minecraft.world.InteractionResult mobInteract(
        net.minecraft.world.entity.player.Player player,
        net.minecraft.world.InteractionHand hand
    ) {
        net.minecraft.world.item.ItemStack input = player.getItemInHand(hand);
        if (this.getPersistentData().getInt("modport_legacy_mutation") >= 3
                && input.is(__INPUT_ITEM__)) {
            if (!this.level().isClientSide()) {
                this.spawnAtLocation(new net.minecraft.world.item.ItemStack(__OUTPUT_ITEM__));
                this.setLegacyMutation(1);
            }
            input.shrink(1);
            return net.minecraft.world.InteractionResult.sidedSuccess(this.level().isClientSide());
        }
        return super.mobInteract(player, hand);
    }
"#;
        source
            .replace("__INPUT_ITEM__", &format!("{package}.registry.ModItems.{input_field}.get()"))
            .replace("__OUTPUT_ITEM__", &format!("{package}.registry.ModItems.{output_field}.get()"))
    } else {
        String::new()
    };
    let (base_import, base_class, base_members) = if behavior.tameable {
        ("net.minecraft.world.entity.TamableAnimal", "TamableAnimal", "")
    } else if behavior.breedable {
        ("net.minecraft.world.entity.animal.Animal", "Animal", "")
    } else {
        ("net.minecraft.world.entity.PathfinderMob", "PathfinderMob", "")
    };
    let _ = base_members;
    let breed_offspring = if behavior.tameable || behavior.breedable {
        let breeding_food = if behavior.breeding_items.is_empty() {
            "false".to_owned()
        } else {
            behavior.breeding_items.iter().map(|item| format!(
                "stack.is(net.minecraft.core.registries.BuiltInRegistries.ITEM.get(net.minecraft.resources.ResourceLocation.parse({item:?})))"
            )).collect::<Vec<_>>().join(" || ")
        };
        format!(r#"
    @Override
    public boolean isFood(net.minecraft.world.item.ItemStack stack) {{
        return {breeding_food};
    }}

    @Override
    public net.minecraft.world.entity.AgeableMob getBreedOffspring(net.minecraft.server.level.ServerLevel level, net.minecraft.world.entity.AgeableMob partner) {{
        net.minecraft.world.entity.Entity child = this.getType().create(level);
        return child instanceof net.minecraft.world.entity.AgeableMob ageable ? ageable : null;
    }}
"#)
    } else { String::new() };
    let sound_cue_code = {
        let mut attack = String::new();
        let mut ambient = String::new();
        for cue in &behavior.sound_cues {
            let event = if let Some(constant) = crate::source::forge::v1_12_2::audio::sound_events::vanilla_sound_constant(&cue.sound) {
                format!("{package}.registry.LegacySounds.vanilla(\"{constant}\")")
            } else if let Some(id) = entity_sound_id(&cue.sound) {
                format!("{package}.registry.ModEntities.{}.get()", entity_sound_field(&id))
            } else { continue };
            let play = |at: &str| format!(
                "this.level().playSound(null, {at}, {event}, net.minecraft.sounds.SoundSource.NEUTRAL, {:?}F, {:?}F)",
                cue.volume, cue.pitch
            );
            if cue.on_attack {
                attack.push_str(&format!(
                    "            if (this.random.nextFloat() < {:?}F) {play};\n", cue.chance, play = play("target.blockPosition()")
                ));
            } else {
                let guard = if cue.requires_passenger { "this.isVehicle() && " } else { "" };
                ambient.push_str(&format!(
                    "        if ({guard}this.random.nextFloat() < {:?}F) {play};\n", cue.chance, play = play("this.blockPosition()")
                ));
            }
        }
        let mut code = String::new();
        if !attack.is_empty() || !mutation_attack_code.is_empty() {
            code.push_str(&format!(r#"
    @Override
    public boolean doHurtTarget(net.minecraft.world.entity.Entity target) {{
        boolean hit = super.doHurtTarget(target);
        if (!this.level().isClientSide()) {{
{mutation_attack_code}        }}
        if (hit && !this.level().isClientSide()) {{
{attack}        }}
        return hit;
    }}
"#));
        }
        if !ambient.is_empty() {
            code.push_str(&format!(r#"
    @Override
    public void customServerAiStep() {{
        super.customServerAiStep();
{ambient}    }}
"#));
        }
        code
    };
    let taming_interaction = if behavior.tameable && !behavior.taming.is_empty() && deviant_interaction.is_empty() {
        let mut checks = String::new();
        for (token, chance) in &behavior.taming {
            if let Some(id) = crate::source::forge::v1_7_10::mappings::vanilla_item_for_field(token) {
                checks.push_str(&format!(
                    "        if (!this.isTame() && stack.is(net.minecraft.core.registries.BuiltInRegistries.ITEM.get(net.minecraft.resources.ResourceLocation.parse(\"{id}\")))) {{\n            return this.legacyTameAttempt(player, stack, {chance});\n        }}\n"
                ));
            }
        }
        if checks.is_empty() { String::new() } else {
            format!(r#"
    @Override
    public net.minecraft.world.InteractionResult mobInteract(net.minecraft.world.entity.player.Player player, net.minecraft.world.InteractionHand hand) {{
        net.minecraft.world.item.ItemStack stack = player.getItemInHand(hand);
{checks}        return super.mobInteract(player, hand);
    }}

    private net.minecraft.world.InteractionResult legacyTameAttempt(net.minecraft.world.entity.player.Player player, net.minecraft.world.item.ItemStack stack, int oneIn) {{
        if (!this.level().isClientSide()) {{
            if (this.random.nextInt(oneIn) == 0) {{
                this.tame(player);
                this.heal(this.getMaxHealth());
                this.level().broadcastEntityEvent(this, (byte) 7);
            }} else {{
                this.level().broadcastEntityEvent(this, (byte) 6);
            }}
        }}
        if (!player.getAbilities().instabuild) stack.shrink(1);
        return net.minecraft.world.InteractionResult.sidedSuccess(this.level().isClientSide());
    }}
"#)
        }
    } else { String::new() };
    format!(r#"package {package}.entity;

import net.minecraft.world.entity.EntityType;
import {base_import};
import net.minecraft.world.level.Level;

public final class {class_name} extends {base_class}{ghost_interface} {{
{mutation_state}{multiversal_ghost_members}{ranged_attack_goal_members}
    public {class_name}(EntityType<? extends {base_class}> entityType, Level level) {{
        super(entityType, level);
{movement_ctor}{ghost_constructor}{imax_attack_immune_constructor}{conditional_damage_immune_constructor}{max_attack_entity_hooks_constructor}{pathfinding_malus}    }}
{movement_members}{breed_offspring}{taming_interaction}{sound_cue_code}
{deviant_interaction}{ranged_attack_projectile_method}{ranged_before_shoot_method}
    @Override
    protected void registerGoals() {{
        super.registerGoals();
{goals}    }}
{sounds}}}
"#,
        ranged_attack_goal_members = ranged_attack_goal_members,
        ghost_interface = ghost_interface,
        ranged_before_shoot_method = ranged_before_shoot_method,
        max_attack_entity_hooks_constructor = max_attack_entity_hooks_constructor,
        conditional_damage_immune_constructor = conditional_damage_immune_constructor,
    )
}

pub(super) fn generate_entity_spawn_placements_java(package: &str, entities: &[EntityMetadata]) -> String {
    let mut body = format!(r#"package {package}.entity;

import {package}.NeoForgeMod;
import {package}.registry.ModEntities;
import net.minecraft.core.BlockPos;
import net.minecraft.util.RandomSource;
import net.minecraft.world.Difficulty;
import net.minecraft.world.entity.Mob;
import net.minecraft.world.entity.SpawnPlacementTypes;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.levelgen.Heightmap;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.entity.RegisterSpawnPlacementsEvent;

@EventBusSubscriber(modid = NeoForgeMod.MOD_ID, bus = EventBusSubscriber.Bus.MOD)
public final class ModEntitySpawnPlacements {{
    private ModEntitySpawnPlacements() {{}}

    @SubscribeEvent
    public static void register(RegisterSpawnPlacementsEvent event) {{
"#);
    for entity in entities {
        let field = java_field_name(&entity.registry_name, "ENTITY");
        let (placement, heightmap) = if entity.flying_mob {
            ("NO_RESTRICTIONS", "WORLD_SURFACE")
        } else if entity.water_mob {
            ("IN_WATER", "OCEAN_FLOOR")
        } else {
            ("ON_GROUND", "MOTION_BLOCKING_NO_LEAVES")
        };
        let mut conditions = vec![
            "Mob.checkMobSpawnRules(type, level, reason, pos, random)".to_owned()
        ];
        let spawn = &entity.behavior.spawn_rules;
        if spawn.reject_peaceful {
            conditions.push("level.getDifficulty() != Difficulty.PEACEFUL".to_owned());
        }
        if spawn.dimension_id == Some(0) {
            conditions.push("level.getLevel().dimension() == Level.OVERWORLD".to_owned());
        }
        if let Some(chance) = spawn.random_chance_one_in.filter(|value| *value > 0) {
            conditions.push(format!("random.nextInt({chance}) == 0"));
        }
        let predicate = conditions.join(" &&\n                ");
        body.push_str(&format!(
            "        event.register(ModEntities.{field}.get(), SpawnPlacementTypes.{placement}, Heightmap.Types.{heightmap},\n            (type, level, reason, pos, random) -> {predicate},\n            RegisterSpawnPlacementsEvent.Operation.REPLACE);\n"
        ));
    }
    body.push_str("    }\n}\n");
    body
}

pub(super) fn generate_entity_attributes_java(package: &str, entities: &[EntityMetadata]) -> String {
    let mut body = format!(r#"package {package}.entity;

import {package}.registry.ModEntities;
import net.minecraft.world.entity.Mob;
import net.minecraft.world.entity.ai.attributes.Attributes;
import net.neoforged.neoforge.event.entity.EntityAttributeCreationEvent;

public final class ModEntityAttributes {{
    private ModEntityAttributes() {{}}

    public static void createAttributes(EntityAttributeCreationEvent event) {{
"#);
    for entity in entities {
        let field = java_field_name(&entity.registry_name, "ENTITY");
        let health = entity.health.clamp(1.0, 2048.0);
        let speed = entity.movement_speed.clamp(0.0, 10.0);
        let attack = entity.attack_damage.clamp(0.0, 2048.0);
        let follow = entity.follow_range.clamp(0.0, 2048.0);
        let armor = entity.armor.clamp(0.0, 2048.0);
        body.push_str(&format!(
            r#"        event.put(ModEntities.{field}.get(), Mob.createMobAttributes()
                .add(Attributes.MAX_HEALTH, {health}D)
                .add(Attributes.MOVEMENT_SPEED, {speed}D)
                .add(Attributes.ATTACK_DAMAGE, {attack}D)
                .add(Attributes.FOLLOW_RANGE, {follow}D)
                .add(Attributes.ARMOR, {armor}D)
{flying}                .build());
"#, flying = if entity.flying_mob { format!("                .add(Attributes.FLYING_SPEED, {}D)\n", speed.max(0.4)) } else { String::new() }));
    }
    body.push_str("    }\n}\n");
    body
}

pub(super) fn generate_entity_renderers_java(
    package: &str,
    mod_id: &str,
    resources_root: &Path,
    entities: &[EntityMetadata],
    projectiles: &[ProjectileRecord],
    models: &[NativeEntityModelSource],
    projectile_models: &[NativeProjectileModelSource],
    raw_cube_pickups: &[NativeRawCubePickupPlan],
    renderer_registrations: &[crate::discovery::mod_graph::RendererRegistration],
) -> String {
    let mut body = format!(r#"package {package}.client;

import {package}.NeoForgeMod;
import {package}.entity.*;
import {package}.registry.ModEntities;
"#);
    if !models.is_empty() || !projectile_models.is_empty() {
        body.push_str(&format!("import {package}.client.model.*;\n"));
    }
    body.push_str(r#"import com.mojang.blaze3d.vertex.PoseStack;
import net.minecraft.client.model.HumanoidModel;
import net.minecraft.client.model.geom.ModelLayerLocation;
import net.minecraft.client.model.geom.builders.CubeDeformation;
import net.minecraft.client.model.geom.builders.LayerDefinition;
import net.minecraft.client.renderer.entity.MobRenderer;
import net.minecraft.client.renderer.entity.ThrownItemRenderer;
import net.minecraft.client.renderer.entity.ArrowRenderer;
import net.minecraft.resources.ResourceLocation;
import net.neoforged.api.distmarker.Dist;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.client.event.EntityRenderersEvent;

@EventBusSubscriber(modid = NeoForgeMod.MOD_ID, bus = EventBusSubscriber.Bus.MOD, value = Dist.CLIENT)
public final class ModEntityRenderers {
    private ModEntityRenderers() {}

    // Legacy ModelBiped textures are 64x32; the vanilla player layer expects a 64x64 skin
    // and would sample empty space for the left limbs. Fallback humanoids bake one
    // of these layers, picked from the texture's real height.
    public static final ModelLayerLocation LEGACY_BIPED_64X32 = new ModelLayerLocation(ResourceLocation.fromNamespaceAndPath(NeoForgeMod.MOD_ID, "legacy_biped_64x32"), "main");
    public static final ModelLayerLocation LEGACY_BIPED_64X64 = new ModelLayerLocation(ResourceLocation.fromNamespaceAndPath(NeoForgeMod.MOD_ID, "legacy_biped_64x64"), "main");

    @SubscribeEvent
    public static void registerLayerDefinitions(EntityRenderersEvent.RegisterLayerDefinitions event) {
        event.registerLayerDefinition(LEGACY_BIPED_64X32, () -> LayerDefinition.create(HumanoidModel.createMesh(CubeDeformation.NONE, 0.0F), 64, 32));
        event.registerLayerDefinition(LEGACY_BIPED_64X64, () -> LayerDefinition.create(HumanoidModel.createMesh(CubeDeformation.NONE, 0.0F), 64, 64));
"#);
    for model in models {
        body.push_str(&format!(
            "        event.registerLayerDefinition({class_name}.LAYER_LOCATION, {class_name}::createBodyLayer);\n",
            class_name = model.plan.generated_class
        ));
    }
    for model in projectile_models {
        body.push_str(&format!(
            "        event.registerLayerDefinition({class_name}.LAYER_LOCATION, {class_name}::createBodyLayer);\n",
            class_name = model.generated_class
        ));
    }
    body.push_str("    }\n\n    @SubscribeEvent\n    public static void register(EntityRenderersEvent.RegisterRenderers event) {\n");
    for entity in entities {
        let field = java_field_name(&entity.registry_name, "ENTITY");
        let class_name = generated_entity_class(entity);
        let raw_pickup = raw_cube_pickups.iter()
            .find(|pickup| pickup.entity_registry_name == normalized_id(&entity.registry_name));
        let texture_path = entity_texture_from_hint(resources_root, mod_id, entity)
            .or_else(|| find_entity_texture(resources_root, mod_id, entity));
        // Never borrow the zombie/player skin for an unrelated custom entity.
        // A dedicated checker texture makes missing source skins obvious.
        let texture = texture_path.as_ref()
            .map(|path| format!("ResourceLocation.fromNamespaceAndPath(\"{mod_id}\", \"{path}\")"))
            .unwrap_or_else(|| format!("ResourceLocation.fromNamespaceAndPath(\"{mod_id}\", \"textures/entity/missing.png\")"));
        // `getTexture()` skins: resolve every candidate and pick one per entity (stable by UUID).
        let variant_paths: Vec<String> = if texture_path.is_none() {
            let root = resources_root.join("assets").join(mod_id);
            entity.behavior.texture_variants.iter().filter_map(|raw| {
                let raw = raw.replace('\\', "/");
                let name = raw.rsplit('/').next().unwrap_or(&raw).to_owned();
                let source = find_case_insensitive_file(&root, &name)
                    .or_else(|| find_case_insensitive_file(&root.join("textures/entity"), &name))?;
                stage_loose_entity_texture(&root, &source)
            }).collect::<BTreeSet<_>>().into_iter().collect()
        } else { Vec::new() };
        let texture = if let (None, Some(first)) = (texture_path.as_ref(), variant_paths.first()) {
            format!("ResourceLocation.fromNamespaceAndPath(\"{mod_id}\", \"{first}\")")
        } else { texture };
        let texture_return = if raw_pickup.is_none() && variant_paths.len() > 1 {
            let list = variant_paths.iter().map(|p| format!("\"{p}\"")).collect::<Vec<_>>().join(", ");
            format!("ResourceLocation.fromNamespaceAndPath(\"{mod_id}\", new String[]{{{list}}}[Math.floorMod(entity.getUUID().hashCode(), {})])", variant_paths.len())
        } else if let Some(pickup) = raw_pickup {
            let default_path = pickup.texture_paths.values().next()
                .cloned().unwrap_or_else(|| "textures/stone/cube_duality.png".to_owned());
            let mut arms = String::new();
            for item_id in &pickup.item_ids {
                let path = pickup.texture_paths.get(item_id).unwrap_or(&default_path);
                arms.push_str(&format!(
                    "                    case \"{item_id}\" -> ResourceLocation.fromNamespaceAndPath(\"{mod_id}\", \"{path}\");\n"
                ));
            }
            format!(
                "switch (entity.getRawCubeItemId()) {{\n{arms}                    default -> ResourceLocation.fromNamespaceAndPath(\"{mod_id}\", \"{default_path}\");\n                }}"
            )
        } else {
            texture.clone()
        };
        let render_scale = raw_pickup.map(|pickup| pickup.visual_scale)
            .or(entity.behavior.render_scale)
            .filter(|scale| scale.is_finite() && *scale > 0.0)
            .unwrap_or(1.0)
            .clamp(0.01, 8.0);
        let scale_override = if (render_scale - 1.0).abs() > 1e-6 {
            format!(
                r#"
            @Override
            protected void scale({class_name} entity, PoseStack poseStack, float partialTickTime) {{
                poseStack.scale({render_scale}F, {render_scale}F, {render_scale}F);
            }}
"#)
        } else {
            String::new()
        };
        let biped_layer = match texture_path.as_ref() {
            None => "LEGACY_BIPED_64X64",
            Some(path) => match png_dimensions(&resources_root.join("assets").join(mod_id).join(path)) {
                Some((width, height)) if height >= width => "LEGACY_BIPED_64X64",
                _ => "LEGACY_BIPED_64X32",
            },
        };
        let mutation_texture_refs = models.iter()
            .find(|model| model.plan.entity_registry_name == normalized_id(&entity.registry_name))
            .map(|model| &model.mutation_texture_refs)
            .filter(|references| !references.is_empty())
            .or_else(|| renderer_registrations.iter()
                .find(|registration| {
                    compact(&registration.entity_class) == compact(&entity.class_name)
                        && !registration.mutation_texture_refs.is_empty()
                })
                .map(|registration| &registration.mutation_texture_refs));
        let texture_return = if let Some(references) = mutation_texture_refs {
            let mut cases = String::new();
            for (stage, raw_path) in references {
                let raw_path = raw_path.split_once(':').map(|(_, path)| path).unwrap_or(raw_path);
                let raw_path = raw_path.trim_start_matches('/');
                let path = if raw_path.starts_with("textures/") {
                    raw_path.to_owned()
                } else {
                    format!("textures/entity/{raw_path}")
                };
                cases.push_str(&format!(
                    "                    case {stage} -> ResourceLocation.fromNamespaceAndPath(\"{mod_id}\", \"{path}\");\n"
                ));
            }
            format!("switch (entity.getLegacyMutation()) {{\n{cases}                    default -> {texture_return};\n                }}")
        } else {
            texture_return
        };
        if compact(&entity.class_name).contains("multiverseghost") {
            body.push_str(&format!(r#"        event.registerEntityRenderer(ModEntities.{field}.get(), context -> {{
            net.minecraft.client.model.PlayerModel<{class_name}> ghostModel =
                new net.minecraft.client.model.PlayerModel<>(context.bakeLayer(net.minecraft.client.model.geom.ModelLayers.PLAYER), false) {{
                    @Override
                    public void renderToBuffer(com.mojang.blaze3d.vertex.PoseStack poseStack,
                            com.mojang.blaze3d.vertex.VertexConsumer buffer, int packedLight,
                            int packedOverlay, int color) {{
                        super.renderToBuffer(poseStack, buffer, packedLight, packedOverlay, 0x80FFFFFF);
                    }}
                    @Override
                    public void setupAnim({class_name} entity, float limbSwing, float limbSwingAmount,
                            float ageInTicks, float netHeadYaw, float headPitch) {{
                        super.setupAnim(entity, limbSwing, 0.0F, ageInTicks, netHeadYaw, headPitch);
                        switch (entity.getMultiversalPose()) {{
                            case 0 -> {{ this.rightArm.xRot = -1.1F; this.leftArm.xRot = -1.1F; }}
                            case 1 -> {{ this.rightArm.xRot = -2.3F; this.leftArm.xRot = -2.3F; }}
                            default -> {{ this.rightArm.xRot = -1.8F; this.leftArm.xRot = 0.35F; this.body.xRot = 0.12F; }}
                        }}
                    }}
                }};
            return new net.minecraft.client.renderer.entity.MobRenderer<{class_name}, net.minecraft.client.model.PlayerModel<{class_name}>>(context, ghostModel, 0.5F) {{
                {{
                    this.addLayer(new net.minecraft.client.renderer.entity.layers.ItemInHandLayer<>(
                        this, context.getItemInHandRenderer()
                    ));
                }}
                @Override
                public ResourceLocation getTextureLocation({class_name} entity) {{
                    try {{
                        java.util.UUID ownerId = java.util.UUID.fromString(entity.getMultiversalOwner());
                        var connection = net.minecraft.client.Minecraft.getInstance().getConnection();
                        var playerInfo = connection == null ? null : connection.getPlayerInfo(ownerId);
                        if (playerInfo != null) return playerInfo.getSkin().texture();
                        return net.minecraft.client.resources.DefaultPlayerSkin.get(ownerId).texture();
                    }} catch (IllegalArgumentException ignored) {{
                        return net.minecraft.client.resources.DefaultPlayerSkin.get(entity.getUUID()).texture();
                    }}
                }}
                @Override
                protected net.minecraft.client.renderer.RenderType getRenderType({class_name} entity,
                        boolean bodyVisible, boolean translucent, boolean glowing) {{
                    return net.minecraft.client.renderer.RenderType.entityTranslucent(this.getTextureLocation(entity));
                }}
            }};
        }});
"#, field = field, class_name = class_name));
            continue;
        }
        if let Some(model) = models.iter().find(|model| model.plan.entity_registry_name == normalized_id(&entity.registry_name)) {
            body.push_str(&format!(
                r#"        event.registerEntityRenderer(ModEntities.{field}.get(), context -> new MobRenderer<{class_name}, {model_class}<{class_name}>>(context, new {model_class}<>(context.bakeLayer({model_class}.LAYER_LOCATION)), {shadow}F) {{
            @Override
            public ResourceLocation getTextureLocation({class_name} entity) {{
                return {texture_return};
            }}
{scale_override}        }});
"#,
                model_class = model.plan.generated_class,
                shadow = model.shadow_size.clamp(0.0, 8.0),
                texture_return = texture_return,
            ));
        } else if let Some((vanilla_class, layer)) = match entity.behavior.vanilla_model.as_deref() {
            Some("ModelCow") => Some(("CowModel", "ModelLayers.COW")),
            Some("ModelPig") => Some(("PigModel", "ModelLayers.PIG")),
            Some("ModelChicken") => Some(("ChickenModel", "ModelLayers.CHICKEN")),
            Some("ModelCreeper") => Some(("CreeperModel", "ModelLayers.CREEPER")),
            Some("ModelSpider") => Some(("SpiderModel", "ModelLayers.SPIDER")),
            Some("ModelSlime") => Some(("SlimeModel", "ModelLayers.SLIME")),
            Some("ModelWitch") => Some(("WitchModel", "ModelLayers.WITCH")),
            Some("ModelBlaze") => Some(("BlazeModel", "ModelLayers.BLAZE")),
            Some("ModelGhast") => Some(("GhastModel", "ModelLayers.GHAST")),
            _ => None,
        } {
            body.push_str(&format!(
                r#"        event.registerEntityRenderer(ModEntities.{field}.get(), context -> new MobRenderer<{class_name}, net.minecraft.client.model.{vanilla_class}<{class_name}>>(context, new net.minecraft.client.model.{vanilla_class}<>(context.bakeLayer(net.minecraft.client.model.geom.{layer})), 0.5F) {{
            @Override
            public ResourceLocation getTextureLocation({class_name} entity) {{
                return {texture_return};
            }}
{scale_override}        }});
"#
            ));
        } else {
            body.push_str(&format!(
                r#"        event.registerEntityRenderer(ModEntities.{field}.get(), context -> new MobRenderer<{class_name}, HumanoidModel<{class_name}>>(context, new HumanoidModel<>(context.bakeLayer({biped_layer})), 0.5F) {{
            @Override
            public ResourceLocation getTextureLocation({class_name} entity) {{
                return {texture_return};
            }}
{scale_override}        }});
"#
            ));
        }
    }
    for projectile in projectiles {
        let field = projectile_entity_field(projectile);
        let class_name = generated_projectile_class(projectile);
        if let Some(model) = projectile_models.iter()
            .find(|model| model.registry_name == projectile.id) {
            let energy_burst_axis_fix = if compact(&projectile.class_name).contains("energyburst") {
                "                poseStack.mulPose(com.mojang.math.Axis.XP.rotationDegrees(90.0F));\n"
            } else {
                ""
            };
            body.push_str(&format!(
                r#"        event.registerEntityRenderer(ModEntities.{field}.get(), context -> new net.minecraft.client.renderer.entity.EntityRenderer<{class_name}>(context) {{
            private final {model_class}<{class_name}> model = new {model_class}<>(context.bakeLayer({model_class}.LAYER_LOCATION));
            private final ResourceLocation texture = ResourceLocation.fromNamespaceAndPath("{mod_id}", "{texture_path}");

            @Override
            public void render({class_name} entity, float entityYaw, float partialTicks, PoseStack poseStack, net.minecraft.client.renderer.MultiBufferSource bufferSource, int packedLight) {{
                poseStack.pushPose();
                poseStack.mulPose(com.mojang.math.Axis.YP.rotationDegrees(net.minecraft.util.Mth.rotLerp(partialTicks, entity.yRotO, entity.getYRot()) - 90.0F));
                poseStack.mulPose(com.mojang.math.Axis.ZP.rotationDegrees(net.minecraft.util.Mth.lerp(partialTicks, entity.xRotO, entity.getXRot())));
{energy_burst_axis_fix}                this.model.setupAnim(entity, 0.0F, 0.0F, entity.tickCount + partialTicks, 0.0F, 0.0F);
                this.model.renderToBuffer(poseStack, bufferSource.getBuffer(this.model.renderType(this.texture)), packedLight, net.minecraft.client.renderer.texture.OverlayTexture.NO_OVERLAY, -1);
                poseStack.popPose();
                super.render(entity, entityYaw, partialTicks, poseStack, bufferSource, packedLight);
            }}

            @Override
            public ResourceLocation getTextureLocation({class_name} entity) {{
                return this.texture;
            }}
        }});
"#,
                model_class = model.generated_class,
                texture_path = model.texture_path,
                energy_burst_axis_fix = energy_burst_axis_fix,
            ));
        } else if projectile.is_arrow {
            body.push_str(&format!(
                r#"        event.registerEntityRenderer(ModEntities.{field}.get(), context -> new ArrowRenderer<{class_name}>(context) {{
            @Override
            public ResourceLocation getTextureLocation({class_name} entity) {{
                return ResourceLocation.withDefaultNamespace("textures/entity/projectiles/arrow.png");
            }}
        }});
"#
            ));
        } else {
            body.push_str(&format!(
                "        event.registerEntityRenderer(ModEntities.{field}.get(), ThrownItemRenderer<{class_name}>::new);\n"
            ));
        }
    }
    body.push_str("    }\n}\n");
    body
}
]).next().unwrap_or(name);
    let vanilla = legacy_target_entity_class(simple);
    if vanilla != "net.minecraft.world.entity.LivingEntity.class" {
        return vanilla.to_owned();
    }
    entities.iter()
        .find(|entity| entity.class_name.rsplit(['.', '/', '
/// Returns (Java expression, note); unsupported tasks remain visible as TODO comments and in analysis.
pub(super) fn map_ai_task(task: &AiTask) -> (Option<String>, String) {
    let numbers: Vec<f64> = task.args.iter().filter_map(|arg| arg.parse::<f64>().ok()).collect();
    let class_arg = task.args.iter().find(|arg| {
        arg.starts_with("Entity")
            || arg.ends_with("Player")
            || arg.ends_with("Villager")
            || legacy_target_entity_class(arg) != "net.minecraft.world.entity.LivingEntity.class"
    });
    let target_class = match class_arg {
        Some(value) => legacy_target_entity_class(value),
        None => "net.minecraft.world.entity.LivingEntity.class",
    };
    let g = "net.minecraft.world.entity.ai.goal";
    let name = task.class_name.as_str();
    let lower = name.to_ascii_lowercase();
    let speed = |index: usize, default: f64| numbers.get(index).copied().unwrap_or(default);

    let check_no_action_time = task.args.iter()
        .find(|arg| arg.as_str() == "true" || arg.as_str() == "false")
        .is_some_and(|arg| arg == "true");
    let expression = if task.target {
        match name {
            "EntityAIHurtByTarget" | "HurtByTargetGoal" =>
                Some(format!("new {g}.target.HurtByTargetGoal(this)")),
            "EntityAIOwnerHurtByTarget" | "OwnerHurtByTargetGoal" =>
                Some(format!("new {g}.target.OwnerHurtByTargetGoal(this)")),
            "EntityAIOwnerHurtTarget" | "OwnerHurtTargetGoal" =>
                Some(format!("new {g}.target.OwnerHurtTargetGoal(this)")),
            // Tamed companions go after rival (untamed) members of their own kind within range.
            "MyEntityAIJealousy" if numbers.len() >= 2 =>
                Some(format!(
                    "new {g}.target.NearestAttackableTargetGoal<net.minecraft.world.entity.LivingEntity>(this, net.minecraft.world.entity.LivingEntity.class, {}, true, false, rival -> ((net.minecraft.world.entity.Entity) this) instanceof net.minecraft.world.entity.TamableAnimal self && self.isTame() && !self.isOrderedToSit() && self.getOwner() != null && rival.getClass() == this.getClass() && rival instanceof net.minecraft.world.entity.TamableAnimal other && !other.isTame() && this.distanceToSqr(rival) < {:?}D)",
                    numbers[1] as i32, numbers[0] * numbers[0])),
            // Girlfriend turns on players/Boyfriends on Valentine's Day (Feb 14) unless she has "feelingBetter".
            "MyValentineTarget" => {
                let want_player = task.args.iter().any(|arg| arg.contains("EntityPlayer") || arg.contains("Player"));
                let range = numbers.first().copied().unwrap_or(16.0);
                let check = if want_player { "t instanceof net.minecraft.world.entity.player.Player".to_owned() }
                    else { "net.minecraft.core.registries.BuiltInRegistries.ENTITY_TYPE.getKey(t.getType()).getPath().equals(\"boyfriend\")".to_owned() };
                Some(format!(
                    "new {g}.target.NearestAttackableTargetGoal<net.minecraft.world.entity.LivingEntity>(this, net.minecraft.world.entity.LivingEntity.class, 0, true, true, t -> java.time.LocalDate.now().getMonthValue() == 2 && java.time.LocalDate.now().getDayOfMonth() == 14 && {check} && this.distanceToSqr(t) < {:?}D)",
                    range * range))
            }
            "EntityAINearestAttackableTarget" | "EntityAINearestAttackableTargetOld" |
            "NearestAttackableTargetGoal" =>
                Some(format!("new {g}.target.NearestAttackableTargetGoal<>(this, {target_class}, true)")),
            _ if lower.contains("hurtby") =>
                Some(format!("new {g}.target.HurtByTargetGoal(this)")),
            _ if lower.contains("nearestattackabletarget") || lower.contains("targetgoal") =>
                Some(format!("new {g}.target.NearestAttackableTargetGoal<>(this, {target_class}, true)")),
            _ => None,
        }
    } else {
        match name {
            "EntityAISwimming" | "FloatGoal" =>
                Some(format!("new {g}.FloatGoal(this)")),
            "EntityAIWander" | "RandomStrollGoal" =>
                Some(format!("new {g}.RandomStrollGoal(this, {:?}D)", speed(0, 1.0))),
            "EntityAIWanderAvoidWater" | "WaterAvoidingRandomStrollGoal" =>
                Some(format!("new {g}.WaterAvoidingRandomStrollGoal(this, {:?}D)", speed(0, 1.0))),
            "WaterAvoidingRandomFlyingGoal" =>
                Some(format!("new {g}.WaterAvoidingRandomFlyingGoal(this, {:?}D)", speed(0, 1.0))),
            "EntityAIRandomFly" | "RandomFlyingGoal" =>
                Some(format!("new {g}.WaterAvoidingRandomFlyingGoal(this, {:?}D)", speed(0, 1.0))),
            "EntityAIWatchClosest" | "EntityAIWatchClosest2" | "LookAtPlayerGoal" =>
                Some(format!("new {g}.LookAtPlayerGoal(this, {target_class}, {:?}F)", speed(0, 8.0))),
            "EntityAILookAround" | "EntityAILookIdle" | "RandomLookAroundGoal" =>
                Some(format!("new {g}.RandomLookAroundGoal(this)")),
            "EntityAIPanic" | "PanicGoal" =>
                Some(format!("new {g}.PanicGoal(this, {:?}D)", speed(0, 1.25))),
            "EntityAIAttackOnCollide" | "EntityAIAttackMelee" | "MeleeAttackGoal" =>
                Some(format!("new {g}.MeleeAttackGoal(this, {:?}D, true)", speed(0, 1.0))),
            "MyEntityAIFollowOwner" | "EntityAIFollowOwner" | "FollowOwnerGoal" =>
                Some(format!("new {g}.FollowOwnerGoal(this, {:?}D, {:?}F, {:?}F)", speed(0, 1.0), speed(1, 10.0), speed(2, 2.0))),
            "EntityAIMate" | "BreedGoal" =>
                Some(format!("new {g}.BreedGoal(this, {:?}D)", speed(0, 1.0))),
            "EntityAIMoveThroughVillage" | "MoveThroughVillageGoal" =>
                Some(format!(
                    "net.minecraft.world.entity.ai.util.GoalUtils.hasGroundPathNavigation(this) ? new {g}.MoveThroughVillageGoal(this, {:?}D, {}, 4, () -> false) : new {g}.RandomLookAroundGoal(this)",
                    speed(0, 1.0), numbers.get(1).copied().unwrap_or(0.0) != 0.0)),
            "EntityAIMoveIndoors" | "MoveIndoorsGoal" =>
                Some(format!(
                    "net.minecraft.world.entity.ai.util.GoalUtils.hasGroundPathNavigation(this) ? new {g}.MoveTowardsRestrictionGoal(this, 1.0D) : new {g}.RandomLookAroundGoal(this)")),
            "EntityAITempt" | "TemptGoal" => {
                // Keep the real Items/Blocks field from source or bytecode. An unresolved
                // item is not silently replaced with an unrelated vanilla food.
                let item = task.args.iter().find_map(|arg| {
                    if arg == "Blocks.field_150328_O" || arg == "field_150328_O" {
                        return Some("minecraft:poppy".to_owned());
                    }
                    if arg.starts_with("Items.") || arg.starts_with("Blocks.") {
                        return crate::source::forge::v1_7_10::mappings::vanilla_item_for_field(arg);
                    }
                    let start = arg.find("field_")?;
                    let field: String = arg[start..].chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
                    if field == "field_150328_O" { return Some("minecraft:poppy".to_owned()); }
                    crate::source::forge::v1_7_10::mappings::vanilla_item_for_field(&field)
                });
                item.map(|item| format!(
                    "new {g}.TemptGoal(this, {:?}D, net.minecraft.world.item.crafting.Ingredient.of(net.minecraft.core.registries.BuiltInRegistries.ITEM.get(net.minecraft.resources.ResourceLocation.parse({item:?}))), {})",
                    speed(0, 1.0), numbers.get(1).copied().unwrap_or(0.0) != 0.0))
            }
            "EntityAIOpenDoor" | "OpenDoorGoal" =>
                Some(format!("new {g}.OpenDoorGoal(this, true)")),
            "EntityAIMoveTowardsRestriction" | "MoveTowardsRestrictionGoal" =>
                Some(format!("new {g}.MoveTowardsRestrictionGoal(this, {:?}D)", speed(0, 1.0))),
            "EntityAIMoveTowardsTarget" | "MoveTowardsTargetGoal" =>
                Some(format!("new {g}.MoveTowardsTargetGoal(this, {:?}D, {})",
                    speed(0, 1.0), numbers.get(1).copied().unwrap_or(8.0) as i32)),
            "EntityAIFollowParent" | "FollowParentGoal" =>
                Some(format!("new {g}.FollowParentGoal(this, {:?}D)", speed(0, 1.0))),
            "EntityAISit" | "SitWhenOrderedToGoal" =>
                Some(format!("new {g}.SitWhenOrderedToGoal(this)")),
            "EntityAIFleeSun" | "FleeSunGoal" =>
                Some(format!("new {g}.FleeSunGoal(this, {:?}D)", speed(0, 1.0))),
            "EntityAILeapAtTarget" | "LeapAtTargetGoal" =>
                Some(format!("new {g}.LeapAtTargetGoal(this, {:?}F)", speed(0, 0.4))),
            "EntityAIAvoidEntity" | "MyEntityAIAvoidEntity" | "AvoidEntityGoal" if numbers.len() >= 3 =>
                Some(format!("new {g}.AvoidEntityGoal<>(this, {target_class}, {:?}F, {:?}D, {:?}D)",
                    numbers[0], numbers[1], numbers[2])),
            "EntityAIRandomSwimming" | "RandomSwimmingGoal" =>
                Some(format!("new {g}.RandomSwimmingGoal(this, {:?}D, {})",
                    speed(0, 1.0), numbers.get(1).copied().unwrap_or(40.0) as i32)),
            // The following goals accept the generated Mob/PathfinderMob base classes,
            // so they can be used without pretending a custom LIS mob is a vanilla
            // Creeper, Wolf, Horse, Dolphin, or other specialized entity subtype.
            "EntityAIBreakDoor" | "BreakDoorGoal" => {
                let difficulty = "difficulty -> difficulty == net.minecraft.world.Difficulty.HARD";
                if let Some(time) = numbers.first() {
                    Some(format!("new {g}.BreakDoorGoal(this, {}, {difficulty})", time.round() as i32))
                } else {
                    Some(format!("new {g}.BreakDoorGoal(this, {difficulty})"))
                }
            }
            "EntityAIFollowMob" | "FollowMobGoal" => Some(format!(
                "new {g}.FollowMobGoal(this, {:?}D, {:?}F, {:?}F)",
                speed(0, 1.0), speed(1, 2.0), speed(2, 10.0)
            )),
            "EntityAIFollowBoat" | "FollowBoatGoal" =>
                Some(format!("new {g}.FollowBoatGoal(this)")),
            "EntityAIRestrictSun" | "RestrictSunGoal" =>
                Some(format!("new {g}.RestrictSunGoal(this)")),
            "EntityAITryFindWater" | "EntityAIFindWater" | "TryFindWaterGoal" =>
                Some(format!("new {g}.TryFindWaterGoal(this)")),
            "EntityAIBreathAir" | "BreathAirGoal" =>
                Some(format!("new {g}.BreathAirGoal(this)")),
            "EntityAIStrollThroughVillage" | "StrollThroughVillageGoal" => {
                let interval = numbers.first().copied().unwrap_or(10.0).round().clamp(1.0, 1200.0) as i32;
                Some(format!("new {g}.StrollThroughVillageGoal(this, {interval})"))
            }
            "EntityAIMoveBackToVillage" | "MoveBackToVillageGoal" => Some(format!(
                "new {g}.MoveBackToVillageGoal(this, {:?}D, {check_no_action_time})",
                speed(0, 1.0)
            )),
            "EntityAIOcelotAttack" | "OcelotAttackGoal" =>
                Some(format!("new {g}.OcelotAttackGoal(this)")),
            "EntityAIClimbOnTopOfPowderSnow" | "ClimbOnTopOfPowderSnowGoal" =>
                Some(format!("new {g}.ClimbOnTopOfPowderSnowGoal(this, this.level())")),
            "EatBlockGoal" =>
                Some(format!("new {g}.EatBlockGoal(this)")),
            _ if lower.contains("wander") || lower.contains("stroll") =>
                Some(format!("new {g}.RandomStrollGoal(this, 1.0D)")),
            _ if lower.contains("attack") || lower.contains("melee") =>
                Some(format!("new {g}.MeleeAttackGoal(this, 1.0D, true)")),
            _ if lower.contains("swim") =>
                Some(format!("new {g}.FloatGoal(this)")),
            _ => None,
        }
    };

    let note = match &expression {
        Some(_) if name.starts_with("EntityAI") || name.ends_with("Goal") => String::new(),
        Some(_) => format!(" // approximates custom AI {name}"),
        None => format!(" // TODO: no 1.21 equivalent mapped for {name}"),
    };
    (expression, note)
}



pub(super) fn generate_raw_cube_entity_java(
    package: &str,
    entity: &EntityMetadata,
    pickup: &NativeRawCubePickupPlan,
) -> String {
    let class_name = generated_entity_class(entity);
    let default_item = pickup.item_ids.first().cloned().unwrap_or_default();
    let mut item_cases = String::new();
    for item_id in &pickup.item_ids {
        let field = java_field_name(item_id, "ITEM");
        item_cases.push_str(&format!(
            "            case \"{item_id}\" -> new ItemStack(ModItems.{field}.get(), this.getRawCubeCount());\n"
        ));
    }
    format!(r#"package {package}.entity;

import {package}.registry.ModItems;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.network.syncher.EntityDataAccessor;
import net.minecraft.network.syncher.EntityDataSerializers;
import net.minecraft.network.syncher.SynchedEntityData;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.InteractionResult;
import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.PathfinderMob;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.level.Level;

public final class {class_name} extends PathfinderMob {{
    private static final EntityDataAccessor<String> RAW_CUBE_ITEM =
        SynchedEntityData.defineId({class_name}.class, EntityDataSerializers.STRING);
    private static final EntityDataAccessor<Integer> RAW_CUBE_COUNT =
        SynchedEntityData.defineId({class_name}.class, EntityDataSerializers.INT);

    public {class_name}(EntityType<? extends PathfinderMob> entityType, Level level) {{
        super(entityType, level);
        this.setNoAi(true);
        // Keep vanilla gravity so dropped raw cubes fall and settle naturally.
        this.setInvulnerable(true);
    }}

    @Override
    protected void defineSynchedData(SynchedEntityData.Builder builder) {{
        super.defineSynchedData(builder);
        builder.define(RAW_CUBE_ITEM, "{default_item}");
        builder.define(RAW_CUBE_COUNT, 1);
    }}

    public void setRawCubeItemId(String itemId) {{
        this.entityData.set(RAW_CUBE_ITEM, itemId == null ? "{default_item}" : itemId);
    }}

    public String getRawCubeItemId() {{
        return this.entityData.get(RAW_CUBE_ITEM);
    }}

    public void setRawCubeCount(int count) {{
        this.entityData.set(RAW_CUBE_COUNT, Math.max(1, Math.min(64, count)));
    }}

    public int getRawCubeCount() {{
        return this.entityData.get(RAW_CUBE_COUNT);
    }}

    private ItemStack createRawCubeStack() {{
        return switch (this.getRawCubeItemId()) {{
{item_cases}            default -> ItemStack.EMPTY;
        }};
    }}

    @Override
    public void addAdditionalSaveData(CompoundTag tag) {{
        super.addAdditionalSaveData(tag);
        tag.putString("RawCubeItem", this.getRawCubeItemId());
        tag.putInt("RawCubeCount", this.getRawCubeCount());
    }}

    @Override
    public void readAdditionalSaveData(CompoundTag tag) {{
        super.readAdditionalSaveData(tag);
        if (tag.contains("RawCubeItem")) this.setRawCubeItemId(tag.getString("RawCubeItem"));
        if (tag.contains("RawCubeCount")) this.setRawCubeCount(tag.getInt("RawCubeCount"));
    }}

    @Override
    public InteractionResult mobInteract(Player player, InteractionHand hand) {{
        if (this.level().isClientSide) return InteractionResult.SUCCESS;
        ItemStack stack = this.createRawCubeStack();
        if (stack.isEmpty()) {{
            this.discard();
            return InteractionResult.CONSUME;
        }}
        boolean inserted = player.getInventory().add(stack);
        if (inserted || stack.isEmpty()) {{
            this.discard();
        }} else {{
            this.setRawCubeCount(stack.getCount());
        }}
        return InteractionResult.CONSUME;
    }}

    @Override
    public boolean isPickable() {{
        return !this.isRemoved();
    }}

    @Override
    protected void registerGoals() {{
        // The original pickup cube is stationary and has no AI goals.
    }}
}}
"#)
}

pub(super) fn generate_raw_cube_item_java(
    package: &str,
    entity: &EntityMetadata,
    _pickup: &NativeRawCubePickupPlan,
) -> String {
    let class_name = generated_entity_class(entity);
    let entity_field = java_field_name(&entity.registry_name, "ENTITY");
    format!(r#"package {package}.item;

import {package}.entity.{class_name};
import {package}.registry.ModEntities;
import java.util.List;
import net.minecraft.network.chat.Component;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.level.Level;

public final class RawCubeItem extends Item {{
    private final String rawCubeId;
    private final List<Component> legacyLore;

    public RawCubeItem(Item.Properties properties, String rawCubeId, List<Component> legacyLore) {{
        super(properties);
        this.rawCubeId = rawCubeId;
        this.legacyLore = List.copyOf(legacyLore);
    }}

    @Override
    public boolean hasCustomEntity(ItemStack stack) {{
        return true;
    }}

    @Override
    public Entity createEntity(Level level, Entity location, ItemStack stack) {{
        {class_name} cube = new {class_name}(ModEntities.{entity_field}.get(), level);
        cube.setRawCubeItemId(this.rawCubeId);
        cube.setRawCubeCount(stack.getCount());
        cube.moveTo(location.getX(), location.getY(), location.getZ(), location.getYRot(), 0.0F);
        cube.setDeltaMovement(location.getDeltaMovement());
        cube.hasImpulse = true;
        return cube;
    }}

    @Override
    public void appendHoverText(
        ItemStack stack,
        Item.TooltipContext context,
        List<Component> tooltipComponents,
        TooltipFlag tooltipFlag
    ) {{
        super.appendHoverText(stack, context, tooltipComponents, tooltipFlag);
        tooltipComponents.addAll(this.legacyLore);
    }}
}}
"#)
}

pub(super) fn generate_entity_java(
    package: &str,
    entity: &EntityMetadata,
    raw_cube_pickup: Option<&NativeRawCubePickupPlan>,
    deviant_input: Option<&LegacyDeviantEntityInput>,
) -> String {
    generate_entity_java_with_mutation(package, entity, raw_cube_pickup, deviant_input, false, false, false, None, None, None, None)
}

pub(super) fn generate_entity_java_with_mutation(
    package: &str,
    entity: &EntityMetadata,
    raw_cube_pickup: Option<&NativeRawCubePickupPlan>,
    deviant_input: Option<&LegacyDeviantEntityInput>,
    has_mutation_state: bool,
    is_imax_attack_immune: bool,
    is_conditional_damage_immune: bool,
    max_attack_entity_hooks: Option<&crate::conversion::entities::legacy_interactions::LegacyMaxAttackEntityHooks>,
    mutation_attack: Option<&LegacyMutationAttackBehavior>,
    supermutation_ai: Option<&crate::conversion::entities::legacy_interactions::LegacySupermutationAiBehavior>,
    ranged_projectile: Option<&ProjectileRecord>,
) -> String {
    if let Some(pickup) = raw_cube_pickup {
        return generate_raw_cube_entity_java(package, entity, pickup);
    }
    let class_name = generated_entity_class(entity);
    let multiversal_ghost = compact(&entity.class_name).contains("multiverseghost");
    let multiversal_ghost_members = if multiversal_ghost {
        r#"
    private static final net.minecraft.network.syncher.EntityDataAccessor<String> MODPORT_GHOST_OWNER =
        net.minecraft.network.syncher.SynchedEntityData.defineId(CLASS_NAME.class, net.minecraft.network.syncher.EntityDataSerializers.STRING);
    private static final net.minecraft.network.syncher.EntityDataAccessor<Integer> MODPORT_GHOST_POSE =
        net.minecraft.network.syncher.SynchedEntityData.defineId(CLASS_NAME.class, net.minecraft.network.syncher.EntityDataSerializers.INT);
    private final java.util.Set<java.util.UUID> modportGhostHits = new java.util.HashSet<>();

    @Override
    protected void defineSynchedData(net.minecraft.network.syncher.SynchedEntityData.Builder builder) {
        super.defineSynchedData(builder);
        builder.define(MODPORT_GHOST_OWNER, "");
        builder.define(MODPORT_GHOST_POSE, 0);
    }

    public int getMultiversalPose() {
        return this.entityData.get(MODPORT_GHOST_POSE);
    }

    public String getMultiversalOwner() {
        return this.entityData.get(MODPORT_GHOST_OWNER);
    }

    @Override
    public void initializeMultiversalOwner(String ownerId, int pose) {
        this.entityData.set(MODPORT_GHOST_OWNER, ownerId);
        this.entityData.set(MODPORT_GHOST_POSE, net.minecraft.util.Mth.clamp(pose, 0, 2));
        if (!this.level().isClientSide()) {
            this.getPersistentData().putString("modport_multiversal_owner", ownerId);
        }
    }

    @Override
    public void tick() {
        super.tick();
        if (this.level().isClientSide()) return;
        net.minecraft.nbt.CompoundTag data = this.getPersistentData();
        if (this.tickCount >= 30) {
            this.discard();
            return;
        }
        String ownerId = data.getString("modport_multiversal_owner");
        if (!ownerId.isEmpty() && this.entityData.get(MODPORT_GHOST_OWNER).isEmpty()) {
            this.entityData.set(MODPORT_GHOST_OWNER, ownerId);
            this.entityData.set(MODPORT_GHOST_POSE, this.getRandom().nextInt(3));
        }
        net.minecraft.world.phys.Vec3 motion = new net.minecraft.world.phys.Vec3(
            data.getDouble("modport_multiversal_motion_x"),
            data.getDouble("modport_multiversal_motion_y"),
            data.getDouble("modport_multiversal_motion_z")
        );
        this.setDeltaMovement(motion);
        this.hasImpulse = true;
        data.putDouble("modport_multiversal_motion_x", motion.x * 1.15D);
        data.putDouble("modport_multiversal_motion_y", motion.y * 1.15D);
        data.putDouble("modport_multiversal_motion_z", motion.z * 1.15D);
        net.minecraft.world.phys.AABB sweptBounds = this.getBoundingBox().expandTowards(motion).inflate(0.8D);
        if (ownerId.isEmpty()) return;
        java.util.UUID ownerUuid;
        try {
            ownerUuid = java.util.UUID.fromString(ownerId);
        } catch (IllegalArgumentException ignored) {
            return;
        }
        net.minecraft.world.entity.player.Player owner = this.level().getPlayerByUUID(ownerUuid);
        if (owner == null) return;
        net.minecraft.world.phys.Vec3 sweepStart = this.position().add(0.0D, this.getBbHeight() * 0.5D, 0.0D);
        net.minecraft.world.phys.Vec3 sweepEnd = sweepStart.add(motion);
        for (net.minecraft.world.entity.LivingEntity target : this.level().getEntitiesOfClass(
            net.minecraft.world.entity.LivingEntity.class, sweptBounds,
            candidate -> candidate != owner && candidate != this
        )) {
            boolean crossed = target.getBoundingBox().inflate(0.45D).clip(sweepStart, sweepEnd).isPresent();
            if (!crossed || !this.modportGhostHits.add(target.getUUID())) continue;
            PACKAGE_NAME.combat.CombatDamage.dealTrueDamage(
                owner, target, (float)(target.getMaxHealth() * 0.7D)
            );
        }
    }
"#.replace("CLASS_NAME", &class_name).replace("PACKAGE_NAME", package)
    } else {
        String::new()
    };
    let imax_attack_immune_constructor = if is_imax_attack_immune {
        "        this.getPersistentData().putBoolean(\"modport_legacy_imax_attack_immune\", true);\n"
    } else {
        ""
    };
    let conditional_damage_immune_constructor = if is_conditional_damage_immune {
        "        this.getPersistentData().putBoolean(\"modport_legacy_conditional_damage_immune\", true);\n"
    } else { "" };
    let max_attack_entity_hooks_constructor = max_attack_entity_hooks.map(|hooks| {
        let mut code = String::new();
        if let Some(multiplier) = hooks.hit_effect_multiplier {
            code.push_str(&format!(
                "        this.getPersistentData().putFloat(\"modport_legacy_hit_effect_multiplier\", {:.6}F);\n",
                multiplier
            ));
        }
        if let Some(additive) = hooks.hit_effect_additive {
            code.push_str(&format!(
                "        this.getPersistentData().putFloat(\"modport_legacy_hit_effect_additive\", {:.6}F);\n",
                additive
            ));
        }
        if let Some(resistance) = hooks.knockback_resistance {
            code.push_str(&format!(
                "        this.getPersistentData().putFloat(\"modport_legacy_knockback_resistance\", {:.6}F);\n",
                resistance
            ));
        }
        if let Some(owner_only) = hooks.conditional_damage_owner_only {
            code.push_str(&format!(
                "        this.getPersistentData().putBoolean(\"modport_legacy_conditional_damage_owner_only\", {});\n",
                owner_only
            ));
        }
        code
    }).unwrap_or_default();
    let ghost_interface = if multiversal_ghost {
        format!(" implements {package}.combat.RightClickTrueDamage.MultiversalGhostOwner")
    } else {
        String::new()
    };
    let ghost_constructor = if multiversal_ghost {
        "        this.setNoAi(true);\n        this.setNoGravity(true);\n        this.setInvulnerable(true);\n        this.noPhysics = true;\n".to_owned()
    } else {
        String::new()
    };
    let mutation_state = if has_mutation_state {
        r#"
    private static final net.minecraft.network.syncher.EntityDataAccessor<Integer> LEGACY_MUTATION =
        net.minecraft.network.syncher.SynchedEntityData.defineId(CLASS_NAME.class, net.minecraft.network.syncher.EntityDataSerializers.INT);

    @Override
    protected void defineSynchedData(net.minecraft.network.syncher.SynchedEntityData.Builder builder) {
        super.defineSynchedData(builder);
        builder.define(LEGACY_MUTATION, 0);
    }

    public int getLegacyMutation() {
        return this.entityData.get(LEGACY_MUTATION);
    }

    public void setLegacyMutation(int mutation) {
        int value = net.minecraft.util.Mth.clamp(mutation, 0, 3);
        this.entityData.set(LEGACY_MUTATION, value);
        if (!this.level().isClientSide()) {
            this.getPersistentData().putInt("modport_legacy_mutation", value);
        }
    }

    @Override
    public void tick() {
        super.tick();
        if (this.level().isClientSide() || this.getLegacyMutation() <= 0
                || this.getLegacyMutation() >= 3 || this.getMaxHealth() <= 0.0F) return;
        double healthRatio = this.getHealth() / this.getMaxHealth();
        int nextStage = healthRatio <= 0.33D ? 3 : healthRatio <= 0.66D ? 2 : 1;
        if (nextStage > this.getLegacyMutation()) this.setLegacyMutation(nextStage);
    }

    @Override
    public void addAdditionalSaveData(net.minecraft.nbt.CompoundTag tag) {
        super.addAdditionalSaveData(tag);
        tag.putInt("LegacyMutation", this.getLegacyMutation());
    }

    @Override
    public void readAdditionalSaveData(net.minecraft.nbt.CompoundTag tag) {
        super.readAdditionalSaveData(tag);
        this.setLegacyMutation(tag.contains("LegacyMutation")
            ? tag.getInt("LegacyMutation") : tag.getInt("modport_legacy_mutation"));
    }
"#.replace("CLASS_NAME", &class_name)
    } else { String::new() };
    let behavior = &entity.behavior;
    let ranged_delay = supermutation_ai.and_then(|ai| {
        Some((
            ai.ranged_attack_delay_base?,
            ai.ranged_attack_delay_per_mutation?,
            ai.ranged_attack_delay_default.unwrap_or(ai.ranged_attack_delay_base?),
        ))
    }).filter(|_| has_mutation_state);
    let ranged_attack_goal_members = if ranged_delay.is_some() {
        r#"
    private static final class LegacyMutableRangedAttackGoal extends net.minecraft.world.entity.ai.goal.Goal {
        private final net.minecraft.world.entity.Mob mob;
        private final java.util.function.IntSupplier attackDelay;
        private final java.util.function.Consumer<net.minecraft.world.entity.LivingEntity> attack;
        private final Runnable beforeShoot;
        private final double maxDistance;
        private int attackTimer;

        private LegacyMutableRangedAttackGoal(
            net.minecraft.world.entity.Mob mob,
            java.util.function.IntSupplier attackDelay,
            double maxDistance,
            java.util.function.Consumer<net.minecraft.world.entity.LivingEntity> attack,
            Runnable beforeShoot
        ) {
            this.mob = mob;
            this.attackDelay = attackDelay;
            this.maxDistance = maxDistance;
            this.attack = attack;
            this.beforeShoot = beforeShoot;
            this.setFlags(java.util.EnumSet.noneOf(net.minecraft.world.entity.ai.goal.Goal.Flag.class));
        }

        @Override
        public boolean canUse() {
            return this.mob.getTarget() != null;
        }

        @Override
        public boolean canContinueToUse() {
            return this.mob.getTarget() != null;
        }

        @Override
        public void start() {
            this.attackTimer = 0;
        }

        @Override
        public void stop() {
            this.mob.setTarget(null);
        }

        @Override
        public void tick() {
            net.minecraft.world.entity.LivingEntity target = this.mob.getTarget();
            if (target == null) return;
            int delay = Math.max(1, this.attackDelay.getAsInt());
            if (Math.sqrt(this.mob.distanceToSqr(target)) < this.maxDistance
                    && this.mob.getSensing().hasLineOfSight(target)) {
                ++this.attackTimer;
                if (this.attackTimer == delay - 10) this.beforeShoot.run();
                if (this.attackTimer == delay) {
                    this.attack.accept(target);
                    this.attackTimer = delay * -2;
                }
            } else if (this.attackTimer > 0) {
                --this.attackTimer;
            }
        }
    }

"#.to_owned()
    } else {
        String::new()
    };
    let ranged_before_shoot_method = supermutation_ai
        .and_then(|behavior| behavior.ranged_before_shoot_sound.as_deref())
        .and_then(|sound| legacy_sound_event_expression(package, sound))
        .map(|sound_expression| format!(
            "    private void playLegacyRangedBeforeShootSound() {{\n        net.minecraft.sounds.SoundEvent beforeSound = {sound_expression};\n        if (beforeSound != null) {{\n            float beforePitch = (this.getRandom().nextFloat() - this.getRandom().nextFloat()) * 0.2F + 1.0F;\n            this.level().playSound(null, this.blockPosition(), beforeSound, net.minecraft.sounds.SoundSource.HOSTILE, 10.0F, beforePitch);\n        }}\n    }}\n",
        ))
        .unwrap_or_default();
    let ranged_attack_projectile_method = if ranged_delay.is_some() {
        let shot_sound = supermutation_ai
            .and_then(|behavior| behavior.ranged_attack_sound.as_deref())
            .and_then(|sound| legacy_sound_event_expression(package, sound))
            .map(|sound_expression| format!(
                "        net.minecraft.sounds.SoundEvent shotSound = {sound_expression};\n        if (shotSound != null) {{\n            float shotPitch = (this.getRandom().nextFloat() - this.getRandom().nextFloat()) * 0.2F + 1.0F;\n            this.level().playSound(null, this.blockPosition(), shotSound, net.minecraft.sounds.SoundSource.HOSTILE, 10.0F, shotPitch);\n        }}\n",
            ))
            .unwrap_or_default();
        let factory_arguments = supermutation_ai
            .map(|behavior| behavior.ranged_projectile_factory_arguments.as_slice())
            .unwrap_or(&[]);
        let factory_prefix_supported = factory_arguments.len() >= 7
            && (factory_arguments[0].to_ascii_lowercase().contains("world")
                || factory_arguments[0].contains("field_70170_p"))
            && (factory_arguments[1].contains("parent") || factory_arguments[1].contains("owner"))
            && factory_arguments[2].trim() == "x"
            && factory_arguments[3].trim() == "y"
            && factory_arguments[4].trim() == "z";
        let factory_comment = if factory_arguments.is_empty() {
            "// Original projectile factory was unavailable (compiled-only or unsupported); using the generated fallback.\n".to_owned()
        } else {
            format!(
                "// Recovered source projectile factory arguments: {}\n",
                factory_arguments.join(", ").replace("*/", "* /").replace('\r', " ").replace('\n', " ")
            )
        };
        let spawn_expression = ranged_projectile
            .filter(|projectile| projectile.is_fireball && factory_prefix_supported)
            .map(|projectile| {
                let generated_class = generated_projectile_class(projectile);
                let field = projectile_entity_field(projectile);
                let power = supermutation_ai
                    .and_then(|behavior| behavior.ranged_projectile_explosion_power)
                    .unwrap_or(4);
                let divisor = supermutation_ai
                    .and_then(|behavior| behavior.ranged_projectile_damage_divisor)
                    .unwrap_or(0);
                format!(
                    "        {generated_class} projectile = new {generated_class}({package}.registry.ModEntities.{field}.get(), this.level(), this, direction, {power}, {divisor});\n"
                )
            })
            .unwrap_or_else(|| {
                "        net.minecraft.world.entity.projectile.LargeFireball projectile = new net.minecraft.world.entity.projectile.LargeFireball(this.level(), this, direction, 4);\n".to_owned()
            });
        format!(
            r#"
    private void fireLegacyRangedProjectile(net.minecraft.world.entity.LivingEntity target) {{
        if (this.level().isClientSide()) return;
        net.minecraft.world.phys.Vec3 look = this.getLookAngle();
        double spawnX = this.getX() + look.x * 4.0D;
        double spawnY = this.getY() + this.getBbHeight() / 2.0D + 0.5D;
        double spawnZ = this.getZ() + look.z * 4.0D;
        net.minecraft.world.phys.Vec3 direction = new net.minecraft.world.phys.Vec3(
            target.getX() - spawnX,
            target.getY() + target.getBbHeight() / 2.0D - spawnY,
            target.getZ() - spawnZ
        );
{shot_sound}{factory_comment}{spawn_expression}        projectile.setPos(spawnX, spawnY, spawnZ);
        this.level().addFreshEntity(projectile);
    }}
"#,
            spawn_expression = spawn_expression,
            shot_sound = shot_sound,
            factory_comment = factory_comment
        )
    } else {
        String::new()
    };
    let mutation_attack_code = mutation_attack.map(|attack| {
        if attack.deals_true_damage {
            format!(
                "        if (!this.level().isClientSide() && target instanceof net.minecraft.world.entity.LivingEntity livingTarget) {{\n            var damageResult = {package}.combat.CombatDamage.dealTrueDamage(this, livingTarget, (float)(livingTarget.getMaxHealth() * ({base}D + {per}D * this.getLegacyMutation())));\n            hit = damageResult.didSuccessfulHit();\n        }}\n",
                base = attack.divisor_base,
                per = attack.divisor_per_mutation,
            )
        } else {
            format!(
                "        if (!this.level().isClientSide() && target instanceof net.minecraft.world.entity.LivingEntity livingTarget) {{\n            var damageResult = {package}.combat.CombatDamage.dealMaxHealthDamage(this, livingTarget, Math.max(1, (int)Math.round({base}D + {per}D * this.getLegacyMutation())), 1.0F);\n            hit = damageResult.didSuccessfulHit();\n        }}\n",
                base = attack.divisor_base,
                per = attack.divisor_per_mutation,
            )
        }
    }).unwrap_or_default();
    let ai = entity.ai_classes.join(" ").to_ascii_lowercase();
    let has_melee = behavior.tasks.iter().any(|task| {
        let name = task.class_name.to_ascii_lowercase();
        name.contains("melee") || name.contains("attackoncollide") || name.contains("attackmelee")
    }) || ["melee", "attackoncollide", "attackmelee"].iter().any(|t| ai.contains(t));
    let has_ranged = behavior.tasks.iter().any(|task| {
        let name = task.class_name.to_ascii_lowercase();
        name.contains("ranged") || name.contains("floatattack")
            || name.contains("arrowattack") || name.contains("projectile")
    }) || ["ranged", "floatattack", "arrowattack", "projectile"].iter()
        .any(|marker| ai.contains(marker));
    let has_player_target = behavior.tasks.iter().any(|task| {
        task.target && (
            task.args.iter().any(|argument| argument == "Player" || argument == "EntityPlayer" || argument.ends_with("Player"))
            || (task.class_name.to_ascii_lowercase().contains("nearestattackabletarget")
                && !task.args.iter().any(|argument| argument.starts_with("Entity") || argument.ends_with("Player")))
        )
    });
    let has_nearest_target = behavior.tasks.iter().any(|task| {
        task.target && task.class_name.to_ascii_lowercase().contains("nearestattackabletarget")
    }) || ai.contains("nearestattackabletarget");
    let has_hurt_target = behavior.tasks.iter().any(|task| {
        task.target && task.class_name.to_ascii_lowercase().contains("hurtby")
    });
    let hostile_mob = entity_category(entity) == "MONSTER";
    // Some legacy monsters inherit their attack and target selectors from
    // EntityMob/EntityDeviantMob. Those parent tasks are not repeated in every
    // concrete class, so recover a conservative melee/player-target fallback.
    let hostile_melee_fallback = hostile_mob && entity.attack_damage > 0.0
        && !has_melee && !has_ranged && ranged_delay.is_none();
    let mut goals = String::new();
    if behavior.tasks.is_empty() {
        let has_target = ["nearestattackabletarget", "hurtbytarget"].iter().any(|t| ai.contains(t))
            || has_melee || has_ranged || hostile_mob;
        let g = "net.minecraft.world.entity.ai.goal";
        goals.push_str(&format!("        this.goalSelector.addGoal(0, new {g}.FloatGoal(this));\n"));
        if has_melee || hostile_melee_fallback {
            goals.push_str(&format!("        this.goalSelector.addGoal(2, new {g}.MeleeAttackGoal(this, 1.0D, true));\n"));
        }
        goals.push_str(&format!("        this.goalSelector.addGoal(5, new {g}.RandomStrollGoal(this, 1.0D));\n"));
        goals.push_str(&format!("        this.goalSelector.addGoal(6, new {g}.LookAtPlayerGoal(this, net.minecraft.world.entity.player.Player.class, 8.0F));\n"));
        goals.push_str(&format!("        this.goalSelector.addGoal(7, new {g}.RandomLookAroundGoal(this));\n"));
        if has_target {
            goals.push_str(&format!("        this.targetSelector.addGoal(1, new {g}.target.HurtByTargetGoal(this));\n"));
            goals.push_str(&format!("        this.targetSelector.addGoal(2, new {g}.target.NearestAttackableTargetGoal<>(this, net.minecraft.world.entity.player.Player.class, true));\n"));
        }
    } else {
        for task in &behavior.tasks {
            let (expr, note) = map_ai_task(task);
            let selector = if task.target { "targetSelector" } else { "goalSelector" };
            let expr = expr.filter(|e| {
                (!e.contains("FollowOwnerGoal") || behavior.tameable)
                    && (!e.contains("SitWhenOrderedToGoal") || behavior.tameable)
                    && (!e.contains("OwnerHurt") || behavior.tameable)
                    && (!e.contains("BreedGoal") || behavior.breedable)
                    && (!e.contains("FollowParentGoal") || behavior.breedable)
            });
            match expr {
                Some(expr) => goals.push_str(&format!("        this.{selector}.addGoal({}, {expr});{note}\n", task.priority)),
                None => goals.push_str(&format!("        //{note} (priority {}, args {:?})\n", task.priority, task.args)),
            }
        }
        if hostile_melee_fallback {
            let g = "net.minecraft.world.entity.ai.goal";
            goals.push_str(&format!("        this.goalSelector.addGoal(2, new {g}.MeleeAttackGoal(this, 1.0D, true));\n"));
        }
        if has_melee || has_ranged || hostile_melee_fallback || ranged_delay.is_some() {
            let g = "net.minecraft.world.entity.ai.goal";
            if !has_hurt_target {
                goals.push_str(&format!("        this.targetSelector.addGoal(1, new {g}.target.HurtByTargetGoal(this));\n"));
            }
            if !behavior.tameable && !has_nearest_target && !has_player_target {
                goals.push_str(&format!("        this.targetSelector.addGoal(2, new {g}.target.NearestAttackableTargetGoal<>(this, net.minecraft.world.entity.player.Player.class, true));\n"));
            }
        }
    }
    if let Some((base, per_mutation, default_delay)) = ranged_delay {
        let before_callback = if supermutation_ai
            .and_then(|behavior| behavior.ranged_before_shoot_sound.as_deref())
            .and_then(|sound| legacy_sound_event_expression(package, sound))
            .is_some() {
                "this::playLegacyRangedBeforeShootSound"
            } else {
                "() -> {}"
            };
        goals.push_str(&format!(
            "        this.goalSelector.addGoal(7, new LegacyMutableRangedAttackGoal(this, () -> {{ int mutation = Math.max(0, this.getLegacyMutation()); return mutation == 0 ? {default_delay} : Math.max(1, (int)Math.round({base}D + {per_mutation}D * mutation)); }}, 64.0D, this::fireLegacyRangedProjectile, {before_callback}));\n",
        ));
    }
    let mut sounds = String::new();
    let sound_method = |value: &Option<String>, signature: &str| -> String {
        if let Some(constant) = value.as_deref().and_then(crate::source::forge::v1_12_2::audio::sound_events::vanilla_sound_constant) {
            return format!(
                "\n    @Override\n    {signature} {{\n        return {package}.registry.LegacySounds.vanilla(\"{constant}\");\n    }}\n"
            );
        }
        match value.as_deref().and_then(entity_sound_id) {
            Some(id) => format!(
                "\n    @Override\n    {signature} {{\n        return {package}.registry.ModEntities.{}.get();\n    }}\n",
                entity_sound_field(&id)
            ),
            None => String::new(),
        }
    };
    sounds.push_str(&sound_method(&behavior.living_sound, "protected net.minecraft.sounds.SoundEvent getAmbientSound()"));
    sounds.push_str(&sound_method(&behavior.hurt_sound, "protected net.minecraft.sounds.SoundEvent getHurtSound(net.minecraft.world.damagesource.DamageSource source)"));
    sounds.push_str(&sound_method(&behavior.death_sound, "protected net.minecraft.sounds.SoundEvent getDeathSound()"));
    let (movement_members, movement_ctor) = if entity.flying_mob {
        goals = goals.replace(
            "new net.minecraft.world.entity.ai.goal.RandomStrollGoal(this, 1.0D)",
            "new net.minecraft.world.entity.ai.goal.WaterAvoidingRandomFlyingGoal(this, 1.0D)",
        );
        if !goals.contains("WaterAvoidingRandomFlyingGoal") {
            goals.push_str("        this.goalSelector.addGoal(5, new net.minecraft.world.entity.ai.goal.WaterAvoidingRandomFlyingGoal(this, 1.0D));\n");
        }
        ("
    @Override
    protected net.minecraft.world.entity.ai.navigation.PathNavigation createNavigation(Level level) {
        net.minecraft.world.entity.ai.navigation.FlyingPathNavigation navigation =
            new net.minecraft.world.entity.ai.navigation.FlyingPathNavigation(this, level);
        navigation.setCanOpenDoors(false);
        navigation.setCanFloat(true);
        navigation.setCanPassDoors(true);
        return navigation;
    }

    @Override
    public boolean isNoGravity() {
        return true;
    }

    @Override
    public boolean causeFallDamage(float distance, float multiplier, net.minecraft.world.damagesource.DamageSource source) {
        return false;
    }

    @Override
    protected void checkFallDamage(double y, boolean onGround, net.minecraft.world.level.block.state.BlockState state, net.minecraft.core.BlockPos pos) {
    }
".to_owned(), "        this.moveControl = new net.minecraft.world.entity.ai.control.FlyingMoveControl(this, 20, true);\n".to_owned())
    } else if entity.water_mob {
        goals = goals.replace(
            "new net.minecraft.world.entity.ai.goal.RandomStrollGoal(this, 1.0D)",
            "new net.minecraft.world.entity.ai.goal.RandomSwimmingGoal(this, 1.0D, 40)",
        );
        if !goals.contains("RandomSwimmingGoal") {
            goals.push_str("        this.goalSelector.addGoal(5, new net.minecraft.world.entity.ai.goal.RandomSwimmingGoal(this, 1.0D, 40));\n");
        }
        ("
    @Override
    protected net.minecraft.world.entity.ai.navigation.PathNavigation createNavigation(Level level) {
        net.minecraft.world.entity.ai.navigation.WaterBoundPathNavigation navigation =
            new net.minecraft.world.entity.ai.navigation.WaterBoundPathNavigation(this, level);
        navigation.setCanFloat(true);
        return navigation;
    }
".to_owned(),
"        this.moveControl = new net.minecraft.world.entity.ai.control.SmoothSwimmingMoveControl(this, 85, 10, 1.0F, 1.0F, false);\n".to_owned())
    } else { (String::new(), String::new()) };

    let supported_path_types = [
        "BLOCKED", "OPEN", "WALKABLE", "WATER", "LAVA", "DANGER_FIRE", "DAMAGE_FIRE",
        "DANGER_OTHER", "DAMAGE_OTHER", "DOOR_WOOD_CLOSED", "DOOR_IRON_CLOSED",
        "FENCE", "RAIL", "UNPASSABLE_RAIL", "POWDER_SNOW"
    ];
    let pathfinding_malus = behavior.pathfinding_malus.iter()
        .filter(|(kind, value)| supported_path_types.contains(&kind.as_str()) && value.is_finite())
        .map(|(kind, value)| format!(
            "        this.setPathfindingMalus(net.minecraft.world.level.pathfinder.PathType.{kind}, {value}F);\n"
        )).collect::<String>();

    let deviant_interaction = if let Some(trade) = deviant_input {
        let input_field = java_field_name(&trade.input_item, "ITEM");
        let output_field = java_field_name(&trade.output_item, "ITEM");
        let source = r#"
    @Override
    public net.minecraft.world.InteractionResult mobInteract(
        net.minecraft.world.entity.player.Player player,
        net.minecraft.world.InteractionHand hand
    ) {
        net.minecraft.world.item.ItemStack input = player.getItemInHand(hand);
        if (this.getPersistentData().getInt("modport_legacy_mutation") >= 3
                && input.is(__INPUT_ITEM__)) {
            if (!this.level().isClientSide()) {
                this.spawnAtLocation(new net.minecraft.world.item.ItemStack(__OUTPUT_ITEM__));
                this.setLegacyMutation(1);
            }
            input.shrink(1);
            return net.minecraft.world.InteractionResult.sidedSuccess(this.level().isClientSide());
        }
        return super.mobInteract(player, hand);
    }
"#;
        source
            .replace("__INPUT_ITEM__", &format!("{package}.registry.ModItems.{input_field}.get()"))
            .replace("__OUTPUT_ITEM__", &format!("{package}.registry.ModItems.{output_field}.get()"))
    } else {
        String::new()
    };
    let (base_import, base_class, base_members) = if behavior.tameable {
        ("net.minecraft.world.entity.TamableAnimal", "TamableAnimal", "")
    } else if behavior.breedable {
        ("net.minecraft.world.entity.animal.Animal", "Animal", "")
    } else {
        ("net.minecraft.world.entity.PathfinderMob", "PathfinderMob", "")
    };
    let _ = base_members;
    let breed_offspring = if behavior.tameable || behavior.breedable {
        let breeding_food = if behavior.breeding_items.is_empty() {
            "false".to_owned()
        } else {
            behavior.breeding_items.iter().map(|item| format!(
                "stack.is(net.minecraft.core.registries.BuiltInRegistries.ITEM.get(net.minecraft.resources.ResourceLocation.parse({item:?})))"
            )).collect::<Vec<_>>().join(" || ")
        };
        format!(r#"
    @Override
    public boolean isFood(net.minecraft.world.item.ItemStack stack) {{
        return {breeding_food};
    }}

    @Override
    public net.minecraft.world.entity.AgeableMob getBreedOffspring(net.minecraft.server.level.ServerLevel level, net.minecraft.world.entity.AgeableMob partner) {{
        net.minecraft.world.entity.Entity child = this.getType().create(level);
        return child instanceof net.minecraft.world.entity.AgeableMob ageable ? ageable : null;
    }}
"#)
    } else { String::new() };
    let sound_cue_code = {
        let mut attack = String::new();
        let mut ambient = String::new();
        for cue in &behavior.sound_cues {
            let event = if let Some(constant) = crate::source::forge::v1_12_2::audio::sound_events::vanilla_sound_constant(&cue.sound) {
                format!("{package}.registry.LegacySounds.vanilla(\"{constant}\")")
            } else if let Some(id) = entity_sound_id(&cue.sound) {
                format!("{package}.registry.ModEntities.{}.get()", entity_sound_field(&id))
            } else { continue };
            let play = |at: &str| format!(
                "this.level().playSound(null, {at}, {event}, net.minecraft.sounds.SoundSource.NEUTRAL, {:?}F, {:?}F)",
                cue.volume, cue.pitch
            );
            if cue.on_attack {
                attack.push_str(&format!(
                    "            if (this.random.nextFloat() < {:?}F) {play};\n", cue.chance, play = play("target.blockPosition()")
                ));
            } else {
                let guard = if cue.requires_passenger { "this.isVehicle() && " } else { "" };
                ambient.push_str(&format!(
                    "        if ({guard}this.random.nextFloat() < {:?}F) {play};\n", cue.chance, play = play("this.blockPosition()")
                ));
            }
        }
        let mut code = String::new();
        if !attack.is_empty() || !mutation_attack_code.is_empty() {
            code.push_str(&format!(r#"
    @Override
    public boolean doHurtTarget(net.minecraft.world.entity.Entity target) {{
        boolean hit = super.doHurtTarget(target);
        if (!this.level().isClientSide()) {{
{mutation_attack_code}        }}
        if (hit && !this.level().isClientSide()) {{
{attack}        }}
        return hit;
    }}
"#));
        }
        if !ambient.is_empty() {
            code.push_str(&format!(r#"
    @Override
    public void customServerAiStep() {{
        super.customServerAiStep();
{ambient}    }}
"#));
        }
        code
    };
    let taming_interaction = if behavior.tameable && !behavior.taming.is_empty() && deviant_interaction.is_empty() {
        let mut checks = String::new();
        for (token, chance) in &behavior.taming {
            if let Some(id) = crate::source::forge::v1_7_10::mappings::vanilla_item_for_field(token) {
                checks.push_str(&format!(
                    "        if (!this.isTame() && stack.is(net.minecraft.core.registries.BuiltInRegistries.ITEM.get(net.minecraft.resources.ResourceLocation.parse(\"{id}\")))) {{\n            return this.legacyTameAttempt(player, stack, {chance});\n        }}\n"
                ));
            }
        }
        if checks.is_empty() { String::new() } else {
            format!(r#"
    @Override
    public net.minecraft.world.InteractionResult mobInteract(net.minecraft.world.entity.player.Player player, net.minecraft.world.InteractionHand hand) {{
        net.minecraft.world.item.ItemStack stack = player.getItemInHand(hand);
{checks}        return super.mobInteract(player, hand);
    }}

    private net.minecraft.world.InteractionResult legacyTameAttempt(net.minecraft.world.entity.player.Player player, net.minecraft.world.item.ItemStack stack, int oneIn) {{
        if (!this.level().isClientSide()) {{
            if (this.random.nextInt(oneIn) == 0) {{
                this.tame(player);
                this.heal(this.getMaxHealth());
                this.level().broadcastEntityEvent(this, (byte) 7);
            }} else {{
                this.level().broadcastEntityEvent(this, (byte) 6);
            }}
        }}
        if (!player.getAbilities().instabuild) stack.shrink(1);
        return net.minecraft.world.InteractionResult.sidedSuccess(this.level().isClientSide());
    }}
"#)
        }
    } else { String::new() };
    format!(r#"package {package}.entity;

import net.minecraft.world.entity.EntityType;
import {base_import};
import net.minecraft.world.level.Level;

public final class {class_name} extends {base_class}{ghost_interface} {{
{mutation_state}{multiversal_ghost_members}{ranged_attack_goal_members}
    public {class_name}(EntityType<? extends {base_class}> entityType, Level level) {{
        super(entityType, level);
{movement_ctor}{ghost_constructor}{imax_attack_immune_constructor}{conditional_damage_immune_constructor}{max_attack_entity_hooks_constructor}{pathfinding_malus}    }}
{movement_members}{breed_offspring}{taming_interaction}{sound_cue_code}
{deviant_interaction}{ranged_attack_projectile_method}{ranged_before_shoot_method}
    @Override
    protected void registerGoals() {{
        super.registerGoals();
{goals}    }}
{sounds}}}
"#,
        ranged_attack_goal_members = ranged_attack_goal_members,
        ghost_interface = ghost_interface,
        ranged_before_shoot_method = ranged_before_shoot_method,
        max_attack_entity_hooks_constructor = max_attack_entity_hooks_constructor,
        conditional_damage_immune_constructor = conditional_damage_immune_constructor,
    )
}

pub(super) fn generate_entity_spawn_placements_java(package: &str, entities: &[EntityMetadata]) -> String {
    let mut body = format!(r#"package {package}.entity;

import {package}.NeoForgeMod;
import {package}.registry.ModEntities;
import net.minecraft.core.BlockPos;
import net.minecraft.util.RandomSource;
import net.minecraft.world.Difficulty;
import net.minecraft.world.entity.Mob;
import net.minecraft.world.entity.SpawnPlacementTypes;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.levelgen.Heightmap;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.entity.RegisterSpawnPlacementsEvent;

@EventBusSubscriber(modid = NeoForgeMod.MOD_ID, bus = EventBusSubscriber.Bus.MOD)
public final class ModEntitySpawnPlacements {{
    private ModEntitySpawnPlacements() {{}}

    @SubscribeEvent
    public static void register(RegisterSpawnPlacementsEvent event) {{
"#);
    for entity in entities {
        let field = java_field_name(&entity.registry_name, "ENTITY");
        let (placement, heightmap) = if entity.flying_mob {
            ("NO_RESTRICTIONS", "WORLD_SURFACE")
        } else if entity.water_mob {
            ("IN_WATER", "OCEAN_FLOOR")
        } else {
            ("ON_GROUND", "MOTION_BLOCKING_NO_LEAVES")
        };
        let mut conditions = vec![
            "Mob.checkMobSpawnRules(type, level, reason, pos, random)".to_owned()
        ];
        let spawn = &entity.behavior.spawn_rules;
        if spawn.reject_peaceful {
            conditions.push("level.getDifficulty() != Difficulty.PEACEFUL".to_owned());
        }
        if spawn.dimension_id == Some(0) {
            conditions.push("level.getLevel().dimension() == Level.OVERWORLD".to_owned());
        }
        if let Some(chance) = spawn.random_chance_one_in.filter(|value| *value > 0) {
            conditions.push(format!("random.nextInt({chance}) == 0"));
        }
        let predicate = conditions.join(" &&\n                ");
        body.push_str(&format!(
            "        event.register(ModEntities.{field}.get(), SpawnPlacementTypes.{placement}, Heightmap.Types.{heightmap},\n            (type, level, reason, pos, random) -> {predicate},\n            RegisterSpawnPlacementsEvent.Operation.REPLACE);\n"
        ));
    }
    body.push_str("    }\n}\n");
    body
}

pub(super) fn generate_entity_attributes_java(package: &str, entities: &[EntityMetadata]) -> String {
    let mut body = format!(r#"package {package}.entity;

import {package}.registry.ModEntities;
import net.minecraft.world.entity.Mob;
import net.minecraft.world.entity.ai.attributes.Attributes;
import net.neoforged.neoforge.event.entity.EntityAttributeCreationEvent;

public final class ModEntityAttributes {{
    private ModEntityAttributes() {{}}

    public static void createAttributes(EntityAttributeCreationEvent event) {{
"#);
    for entity in entities {
        let field = java_field_name(&entity.registry_name, "ENTITY");
        let health = entity.health.clamp(1.0, 2048.0);
        let speed = entity.movement_speed.clamp(0.0, 10.0);
        let attack = entity.attack_damage.clamp(0.0, 2048.0);
        let follow = entity.follow_range.clamp(0.0, 2048.0);
        let armor = entity.armor.clamp(0.0, 2048.0);
        body.push_str(&format!(
            r#"        event.put(ModEntities.{field}.get(), Mob.createMobAttributes()
                .add(Attributes.MAX_HEALTH, {health}D)
                .add(Attributes.MOVEMENT_SPEED, {speed}D)
                .add(Attributes.ATTACK_DAMAGE, {attack}D)
                .add(Attributes.FOLLOW_RANGE, {follow}D)
                .add(Attributes.ARMOR, {armor}D)
{flying}                .build());
"#, flying = if entity.flying_mob { format!("                .add(Attributes.FLYING_SPEED, {}D)\n", speed.max(0.4)) } else { String::new() }));
    }
    body.push_str("    }\n}\n");
    body
}

pub(super) fn generate_entity_renderers_java(
    package: &str,
    mod_id: &str,
    resources_root: &Path,
    entities: &[EntityMetadata],
    projectiles: &[ProjectileRecord],
    models: &[NativeEntityModelSource],
    projectile_models: &[NativeProjectileModelSource],
    raw_cube_pickups: &[NativeRawCubePickupPlan],
    renderer_registrations: &[crate::discovery::mod_graph::RendererRegistration],
) -> String {
    let mut body = format!(r#"package {package}.client;

import {package}.NeoForgeMod;
import {package}.entity.*;
import {package}.registry.ModEntities;
"#);
    if !models.is_empty() || !projectile_models.is_empty() {
        body.push_str(&format!("import {package}.client.model.*;\n"));
    }
    body.push_str(r#"import com.mojang.blaze3d.vertex.PoseStack;
import net.minecraft.client.model.HumanoidModel;
import net.minecraft.client.model.geom.ModelLayerLocation;
import net.minecraft.client.model.geom.builders.CubeDeformation;
import net.minecraft.client.model.geom.builders.LayerDefinition;
import net.minecraft.client.renderer.entity.MobRenderer;
import net.minecraft.client.renderer.entity.ThrownItemRenderer;
import net.minecraft.client.renderer.entity.ArrowRenderer;
import net.minecraft.resources.ResourceLocation;
import net.neoforged.api.distmarker.Dist;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.client.event.EntityRenderersEvent;

@EventBusSubscriber(modid = NeoForgeMod.MOD_ID, bus = EventBusSubscriber.Bus.MOD, value = Dist.CLIENT)
public final class ModEntityRenderers {
    private ModEntityRenderers() {}

    // Legacy ModelBiped textures are 64x32; the vanilla player layer expects a 64x64 skin
    // and would sample empty space for the left limbs. Fallback humanoids bake one
    // of these layers, picked from the texture's real height.
    public static final ModelLayerLocation LEGACY_BIPED_64X32 = new ModelLayerLocation(ResourceLocation.fromNamespaceAndPath(NeoForgeMod.MOD_ID, "legacy_biped_64x32"), "main");
    public static final ModelLayerLocation LEGACY_BIPED_64X64 = new ModelLayerLocation(ResourceLocation.fromNamespaceAndPath(NeoForgeMod.MOD_ID, "legacy_biped_64x64"), "main");

    @SubscribeEvent
    public static void registerLayerDefinitions(EntityRenderersEvent.RegisterLayerDefinitions event) {
        event.registerLayerDefinition(LEGACY_BIPED_64X32, () -> LayerDefinition.create(HumanoidModel.createMesh(CubeDeformation.NONE, 0.0F), 64, 32));
        event.registerLayerDefinition(LEGACY_BIPED_64X64, () -> LayerDefinition.create(HumanoidModel.createMesh(CubeDeformation.NONE, 0.0F), 64, 64));
"#);
    for model in models {
        body.push_str(&format!(
            "        event.registerLayerDefinition({class_name}.LAYER_LOCATION, {class_name}::createBodyLayer);\n",
            class_name = model.plan.generated_class
        ));
    }
    for model in projectile_models {
        body.push_str(&format!(
            "        event.registerLayerDefinition({class_name}.LAYER_LOCATION, {class_name}::createBodyLayer);\n",
            class_name = model.generated_class
        ));
    }
    body.push_str("    }\n\n    @SubscribeEvent\n    public static void register(EntityRenderersEvent.RegisterRenderers event) {\n");
    for entity in entities {
        let field = java_field_name(&entity.registry_name, "ENTITY");
        let class_name = generated_entity_class(entity);
        let raw_pickup = raw_cube_pickups.iter()
            .find(|pickup| pickup.entity_registry_name == normalized_id(&entity.registry_name));
        let texture_path = entity_texture_from_hint(resources_root, mod_id, entity)
            .or_else(|| find_entity_texture(resources_root, mod_id, entity));
        // Never borrow the zombie/player skin for an unrelated custom entity.
        // A dedicated checker texture makes missing source skins obvious.
        let texture = texture_path.as_ref()
            .map(|path| format!("ResourceLocation.fromNamespaceAndPath(\"{mod_id}\", \"{path}\")"))
            .unwrap_or_else(|| format!("ResourceLocation.fromNamespaceAndPath(\"{mod_id}\", \"textures/entity/missing.png\")"));
        // `getTexture()` skins: resolve every candidate and pick one per entity (stable by UUID).
        let variant_paths: Vec<String> = if texture_path.is_none() {
            let root = resources_root.join("assets").join(mod_id);
            entity.behavior.texture_variants.iter().filter_map(|raw| {
                let raw = raw.replace('\\', "/");
                let name = raw.rsplit('/').next().unwrap_or(&raw).to_owned();
                let source = find_case_insensitive_file(&root, &name)
                    .or_else(|| find_case_insensitive_file(&root.join("textures/entity"), &name))?;
                stage_loose_entity_texture(&root, &source)
            }).collect::<BTreeSet<_>>().into_iter().collect()
        } else { Vec::new() };
        let texture = if let (None, Some(first)) = (texture_path.as_ref(), variant_paths.first()) {
            format!("ResourceLocation.fromNamespaceAndPath(\"{mod_id}\", \"{first}\")")
        } else { texture };
        let texture_return = if raw_pickup.is_none() && variant_paths.len() > 1 {
            let list = variant_paths.iter().map(|p| format!("\"{p}\"")).collect::<Vec<_>>().join(", ");
            format!("ResourceLocation.fromNamespaceAndPath(\"{mod_id}\", new String[]{{{list}}}[Math.floorMod(entity.getUUID().hashCode(), {})])", variant_paths.len())
        } else if let Some(pickup) = raw_pickup {
            let default_path = pickup.texture_paths.values().next()
                .cloned().unwrap_or_else(|| "textures/stone/cube_duality.png".to_owned());
            let mut arms = String::new();
            for item_id in &pickup.item_ids {
                let path = pickup.texture_paths.get(item_id).unwrap_or(&default_path);
                arms.push_str(&format!(
                    "                    case \"{item_id}\" -> ResourceLocation.fromNamespaceAndPath(\"{mod_id}\", \"{path}\");\n"
                ));
            }
            format!(
                "switch (entity.getRawCubeItemId()) {{\n{arms}                    default -> ResourceLocation.fromNamespaceAndPath(\"{mod_id}\", \"{default_path}\");\n                }}"
            )
        } else {
            texture.clone()
        };
        let render_scale = raw_pickup.map(|pickup| pickup.visual_scale)
            .or(entity.behavior.render_scale)
            .filter(|scale| scale.is_finite() && *scale > 0.0)
            .unwrap_or(1.0)
            .clamp(0.01, 8.0);
        let scale_override = if (render_scale - 1.0).abs() > 1e-6 {
            format!(
                r#"
            @Override
            protected void scale({class_name} entity, PoseStack poseStack, float partialTickTime) {{
                poseStack.scale({render_scale}F, {render_scale}F, {render_scale}F);
            }}
"#)
        } else {
            String::new()
        };
        let biped_layer = match texture_path.as_ref() {
            None => "LEGACY_BIPED_64X64",
            Some(path) => match png_dimensions(&resources_root.join("assets").join(mod_id).join(path)) {
                Some((width, height)) if height >= width => "LEGACY_BIPED_64X64",
                _ => "LEGACY_BIPED_64X32",
            },
        };
        let mutation_texture_refs = models.iter()
            .find(|model| model.plan.entity_registry_name == normalized_id(&entity.registry_name))
            .map(|model| &model.mutation_texture_refs)
            .filter(|references| !references.is_empty())
            .or_else(|| renderer_registrations.iter()
                .find(|registration| {
                    compact(&registration.entity_class) == compact(&entity.class_name)
                        && !registration.mutation_texture_refs.is_empty()
                })
                .map(|registration| &registration.mutation_texture_refs));
        let texture_return = if let Some(references) = mutation_texture_refs {
            let mut cases = String::new();
            for (stage, raw_path) in references {
                let raw_path = raw_path.split_once(':').map(|(_, path)| path).unwrap_or(raw_path);
                let raw_path = raw_path.trim_start_matches('/');
                let path = if raw_path.starts_with("textures/") {
                    raw_path.to_owned()
                } else {
                    format!("textures/entity/{raw_path}")
                };
                cases.push_str(&format!(
                    "                    case {stage} -> ResourceLocation.fromNamespaceAndPath(\"{mod_id}\", \"{path}\");\n"
                ));
            }
            format!("switch (entity.getLegacyMutation()) {{\n{cases}                    default -> {texture_return};\n                }}")
        } else {
            texture_return
        };
        if compact(&entity.class_name).contains("multiverseghost") {
            body.push_str(&format!(r#"        event.registerEntityRenderer(ModEntities.{field}.get(), context -> {{
            net.minecraft.client.model.PlayerModel<{class_name}> ghostModel =
                new net.minecraft.client.model.PlayerModel<>(context.bakeLayer(net.minecraft.client.model.geom.ModelLayers.PLAYER), false) {{
                    @Override
                    public void renderToBuffer(com.mojang.blaze3d.vertex.PoseStack poseStack,
                            com.mojang.blaze3d.vertex.VertexConsumer buffer, int packedLight,
                            int packedOverlay, int color) {{
                        super.renderToBuffer(poseStack, buffer, packedLight, packedOverlay, 0x80FFFFFF);
                    }}
                    @Override
                    public void setupAnim({class_name} entity, float limbSwing, float limbSwingAmount,
                            float ageInTicks, float netHeadYaw, float headPitch) {{
                        super.setupAnim(entity, limbSwing, 0.0F, ageInTicks, netHeadYaw, headPitch);
                        switch (entity.getMultiversalPose()) {{
                            case 0 -> {{ this.rightArm.xRot = -1.1F; this.leftArm.xRot = -1.1F; }}
                            case 1 -> {{ this.rightArm.xRot = -2.3F; this.leftArm.xRot = -2.3F; }}
                            default -> {{ this.rightArm.xRot = -1.8F; this.leftArm.xRot = 0.35F; this.body.xRot = 0.12F; }}
                        }}
                    }}
                }};
            return new net.minecraft.client.renderer.entity.MobRenderer<{class_name}, net.minecraft.client.model.PlayerModel<{class_name}>>(context, ghostModel, 0.5F) {{
                {{
                    this.addLayer(new net.minecraft.client.renderer.entity.layers.ItemInHandLayer<>(
                        this, context.getItemInHandRenderer()
                    ));
                }}
                @Override
                public ResourceLocation getTextureLocation({class_name} entity) {{
                    try {{
                        java.util.UUID ownerId = java.util.UUID.fromString(entity.getMultiversalOwner());
                        var connection = net.minecraft.client.Minecraft.getInstance().getConnection();
                        var playerInfo = connection == null ? null : connection.getPlayerInfo(ownerId);
                        if (playerInfo != null) return playerInfo.getSkin().texture();
                        return net.minecraft.client.resources.DefaultPlayerSkin.get(ownerId).texture();
                    }} catch (IllegalArgumentException ignored) {{
                        return net.minecraft.client.resources.DefaultPlayerSkin.get(entity.getUUID()).texture();
                    }}
                }}
                @Override
                protected net.minecraft.client.renderer.RenderType getRenderType({class_name} entity,
                        boolean bodyVisible, boolean translucent, boolean glowing) {{
                    return net.minecraft.client.renderer.RenderType.entityTranslucent(this.getTextureLocation(entity));
                }}
            }};
        }});
"#, field = field, class_name = class_name));
            continue;
        }
        if let Some(model) = models.iter().find(|model| model.plan.entity_registry_name == normalized_id(&entity.registry_name)) {
            body.push_str(&format!(
                r#"        event.registerEntityRenderer(ModEntities.{field}.get(), context -> new MobRenderer<{class_name}, {model_class}<{class_name}>>(context, new {model_class}<>(context.bakeLayer({model_class}.LAYER_LOCATION)), {shadow}F) {{
            @Override
            public ResourceLocation getTextureLocation({class_name} entity) {{
                return {texture_return};
            }}
{scale_override}        }});
"#,
                model_class = model.plan.generated_class,
                shadow = model.shadow_size.clamp(0.0, 8.0),
                texture_return = texture_return,
            ));
        } else if let Some((vanilla_class, layer)) = match entity.behavior.vanilla_model.as_deref() {
            Some("ModelCow") => Some(("CowModel", "ModelLayers.COW")),
            Some("ModelPig") => Some(("PigModel", "ModelLayers.PIG")),
            Some("ModelChicken") => Some(("ChickenModel", "ModelLayers.CHICKEN")),
            Some("ModelCreeper") => Some(("CreeperModel", "ModelLayers.CREEPER")),
            Some("ModelSpider") => Some(("SpiderModel", "ModelLayers.SPIDER")),
            Some("ModelSlime") => Some(("SlimeModel", "ModelLayers.SLIME")),
            Some("ModelWitch") => Some(("WitchModel", "ModelLayers.WITCH")),
            Some("ModelBlaze") => Some(("BlazeModel", "ModelLayers.BLAZE")),
            Some("ModelGhast") => Some(("GhastModel", "ModelLayers.GHAST")),
            _ => None,
        } {
            body.push_str(&format!(
                r#"        event.registerEntityRenderer(ModEntities.{field}.get(), context -> new MobRenderer<{class_name}, net.minecraft.client.model.{vanilla_class}<{class_name}>>(context, new net.minecraft.client.model.{vanilla_class}<>(context.bakeLayer(net.minecraft.client.model.geom.{layer})), 0.5F) {{
            @Override
            public ResourceLocation getTextureLocation({class_name} entity) {{
                return {texture_return};
            }}
{scale_override}        }});
"#
            ));
        } else {
            body.push_str(&format!(
                r#"        event.registerEntityRenderer(ModEntities.{field}.get(), context -> new MobRenderer<{class_name}, HumanoidModel<{class_name}>>(context, new HumanoidModel<>(context.bakeLayer({biped_layer})), 0.5F) {{
            @Override
            public ResourceLocation getTextureLocation({class_name} entity) {{
                return {texture_return};
            }}
{scale_override}        }});
"#
            ));
        }
    }
    for projectile in projectiles {
        let field = projectile_entity_field(projectile);
        let class_name = generated_projectile_class(projectile);
        if let Some(model) = projectile_models.iter()
            .find(|model| model.registry_name == projectile.id) {
            let energy_burst_axis_fix = if compact(&projectile.class_name).contains("energyburst") {
                "                poseStack.mulPose(com.mojang.math.Axis.XP.rotationDegrees(90.0F));\n"
            } else {
                ""
            };
            body.push_str(&format!(
                r#"        event.registerEntityRenderer(ModEntities.{field}.get(), context -> new net.minecraft.client.renderer.entity.EntityRenderer<{class_name}>(context) {{
            private final {model_class}<{class_name}> model = new {model_class}<>(context.bakeLayer({model_class}.LAYER_LOCATION));
            private final ResourceLocation texture = ResourceLocation.fromNamespaceAndPath("{mod_id}", "{texture_path}");

            @Override
            public void render({class_name} entity, float entityYaw, float partialTicks, PoseStack poseStack, net.minecraft.client.renderer.MultiBufferSource bufferSource, int packedLight) {{
                poseStack.pushPose();
                poseStack.mulPose(com.mojang.math.Axis.YP.rotationDegrees(net.minecraft.util.Mth.rotLerp(partialTicks, entity.yRotO, entity.getYRot()) - 90.0F));
                poseStack.mulPose(com.mojang.math.Axis.ZP.rotationDegrees(net.minecraft.util.Mth.lerp(partialTicks, entity.xRotO, entity.getXRot())));
{energy_burst_axis_fix}                this.model.setupAnim(entity, 0.0F, 0.0F, entity.tickCount + partialTicks, 0.0F, 0.0F);
                this.model.renderToBuffer(poseStack, bufferSource.getBuffer(this.model.renderType(this.texture)), packedLight, net.minecraft.client.renderer.texture.OverlayTexture.NO_OVERLAY, -1);
                poseStack.popPose();
                super.render(entity, entityYaw, partialTicks, poseStack, bufferSource, packedLight);
            }}

            @Override
            public ResourceLocation getTextureLocation({class_name} entity) {{
                return this.texture;
            }}
        }});
"#,
                model_class = model.generated_class,
                texture_path = model.texture_path,
                energy_burst_axis_fix = energy_burst_axis_fix,
            ));
        } else if projectile.is_arrow {
            body.push_str(&format!(
                r#"        event.registerEntityRenderer(ModEntities.{field}.get(), context -> new ArrowRenderer<{class_name}>(context) {{
            @Override
            public ResourceLocation getTextureLocation({class_name} entity) {{
                return ResourceLocation.withDefaultNamespace("textures/entity/projectiles/arrow.png");
            }}
        }});
"#
            ));
        } else {
            body.push_str(&format!(
                "        event.registerEntityRenderer(ModEntities.{field}.get(), ThrownItemRenderer<{class_name}>::new);\n"
            ));
        }
    }
    body.push_str("    }\n}\n");
    body
}
]).next().unwrap_or(&entity.class_name) == simple)
        .map(|entity| format!("{}.class", generated_entity_class(entity)))
        .unwrap_or_else(|| vanilla.to_owned())
}

/// <summary> 
/// Map recovered legacy Forge or Mojmap goal registrations to NeoForge 1.21.1.
/// Returns (Java expression, note); unsupported tasks remain visible as TODO comments and in analysis.
pub(super) fn map_ai_task(task: &AiTask) -> (Option<String>, String) {
    let numbers: Vec<f64> = task.args.iter().filter_map(|arg| arg.parse::<f64>().ok()).collect();
    let class_arg = task.args.iter().find(|arg| {
        arg.starts_with("Entity")
            || arg.ends_with("Player")
            || arg.ends_with("Villager")
            || legacy_target_entity_class(arg) != "net.minecraft.world.entity.LivingEntity.class"
    });
    let target_class = match class_arg {
        Some(value) => legacy_target_entity_class(value),
        None => "net.minecraft.world.entity.LivingEntity.class",
    };
    let g = "net.minecraft.world.entity.ai.goal";
    let name = task.class_name.as_str();
    let lower = name.to_ascii_lowercase();
    let speed = |index: usize, default: f64| numbers.get(index).copied().unwrap_or(default);

    let check_no_action_time = task.args.iter()
        .find(|arg| arg.as_str() == "true" || arg.as_str() == "false")
        .is_some_and(|arg| arg == "true");
    let expression = if task.target {
        match name {
            "EntityAIHurtByTarget" | "HurtByTargetGoal" =>
                Some(format!("new {g}.target.HurtByTargetGoal(this)")),
            "EntityAIOwnerHurtByTarget" | "OwnerHurtByTargetGoal" =>
                Some(format!("new {g}.target.OwnerHurtByTargetGoal(this)")),
            "EntityAIOwnerHurtTarget" | "OwnerHurtTargetGoal" =>
                Some(format!("new {g}.target.OwnerHurtTargetGoal(this)")),
            // Tamed companions go after rival (untamed) members of their own kind within range.
            "MyEntityAIJealousy" if numbers.len() >= 2 =>
                Some(format!(
                    "new {g}.target.NearestAttackableTargetGoal<net.minecraft.world.entity.LivingEntity>(this, net.minecraft.world.entity.LivingEntity.class, {}, true, false, rival -> ((net.minecraft.world.entity.Entity) this) instanceof net.minecraft.world.entity.TamableAnimal self && self.isTame() && !self.isOrderedToSit() && self.getOwner() != null && rival.getClass() == this.getClass() && rival instanceof net.minecraft.world.entity.TamableAnimal other && !other.isTame() && this.distanceToSqr(rival) < {:?}D)",
                    numbers[1] as i32, numbers[0] * numbers[0])),
            // Girlfriend turns on players/Boyfriends on Valentine's Day (Feb 14) unless she has "feelingBetter".
            "MyValentineTarget" => {
                let want_player = task.args.iter().any(|arg| arg.contains("EntityPlayer") || arg.contains("Player"));
                let range = numbers.first().copied().unwrap_or(16.0);
                let check = if want_player { "t instanceof net.minecraft.world.entity.player.Player".to_owned() }
                    else { "net.minecraft.core.registries.BuiltInRegistries.ENTITY_TYPE.getKey(t.getType()).getPath().equals(\"boyfriend\")".to_owned() };
                Some(format!(
                    "new {g}.target.NearestAttackableTargetGoal<net.minecraft.world.entity.LivingEntity>(this, net.minecraft.world.entity.LivingEntity.class, 0, true, true, t -> java.time.LocalDate.now().getMonthValue() == 2 && java.time.LocalDate.now().getDayOfMonth() == 14 && {check} && this.distanceToSqr(t) < {:?}D)",
                    range * range))
            }
            "EntityAINearestAttackableTarget" | "EntityAINearestAttackableTargetOld" |
            "NearestAttackableTargetGoal" =>
                Some(format!("new {g}.target.NearestAttackableTargetGoal<>(this, {target_class}, true)")),
            _ if lower.contains("hurtby") =>
                Some(format!("new {g}.target.HurtByTargetGoal(this)")),
            _ if lower.contains("nearestattackabletarget") || lower.contains("targetgoal") =>
                Some(format!("new {g}.target.NearestAttackableTargetGoal<>(this, {target_class}, true)")),
            _ => None,
        }
    } else {
        match name {
            "EntityAISwimming" | "FloatGoal" =>
                Some(format!("new {g}.FloatGoal(this)")),
            "EntityAIWander" | "RandomStrollGoal" =>
                Some(format!("new {g}.RandomStrollGoal(this, {:?}D)", speed(0, 1.0))),
            "EntityAIWanderAvoidWater" | "WaterAvoidingRandomStrollGoal" =>
                Some(format!("new {g}.WaterAvoidingRandomStrollGoal(this, {:?}D)", speed(0, 1.0))),
            "WaterAvoidingRandomFlyingGoal" =>
                Some(format!("new {g}.WaterAvoidingRandomFlyingGoal(this, {:?}D)", speed(0, 1.0))),
            "EntityAIRandomFly" | "RandomFlyingGoal" =>
                Some(format!("new {g}.WaterAvoidingRandomFlyingGoal(this, {:?}D)", speed(0, 1.0))),
            "EntityAIWatchClosest" | "EntityAIWatchClosest2" | "LookAtPlayerGoal" =>
                Some(format!("new {g}.LookAtPlayerGoal(this, {target_class}, {:?}F)", speed(0, 8.0))),
            "EntityAILookAround" | "EntityAILookIdle" | "RandomLookAroundGoal" =>
                Some(format!("new {g}.RandomLookAroundGoal(this)")),
            "EntityAIPanic" | "PanicGoal" =>
                Some(format!("new {g}.PanicGoal(this, {:?}D)", speed(0, 1.25))),
            "EntityAIAttackOnCollide" | "EntityAIAttackMelee" | "MeleeAttackGoal" =>
                Some(format!("new {g}.MeleeAttackGoal(this, {:?}D, true)", speed(0, 1.0))),
            "MyEntityAIFollowOwner" | "EntityAIFollowOwner" | "FollowOwnerGoal" =>
                Some(format!("new {g}.FollowOwnerGoal(this, {:?}D, {:?}F, {:?}F)", speed(0, 1.0), speed(1, 10.0), speed(2, 2.0))),
            "EntityAIMate" | "BreedGoal" =>
                Some(format!("new {g}.BreedGoal(this, {:?}D)", speed(0, 1.0))),
            "EntityAIMoveThroughVillage" | "MoveThroughVillageGoal" =>
                Some(format!(
                    "net.minecraft.world.entity.ai.util.GoalUtils.hasGroundPathNavigation(this) ? new {g}.MoveThroughVillageGoal(this, {:?}D, {}, 4, () -> false) : new {g}.RandomLookAroundGoal(this)",
                    speed(0, 1.0), numbers.get(1).copied().unwrap_or(0.0) != 0.0)),
            "EntityAIMoveIndoors" | "MoveIndoorsGoal" =>
                Some(format!(
                    "net.minecraft.world.entity.ai.util.GoalUtils.hasGroundPathNavigation(this) ? new {g}.MoveTowardsRestrictionGoal(this, 1.0D) : new {g}.RandomLookAroundGoal(this)")),
            "EntityAITempt" | "TemptGoal" => {
                // Keep the real Items/Blocks field from source or bytecode. An unresolved
                // item is not silently replaced with an unrelated vanilla food.
                let item = task.args.iter().find_map(|arg| {
                    if arg == "Blocks.field_150328_O" || arg == "field_150328_O" {
                        return Some("minecraft:poppy".to_owned());
                    }
                    if arg.starts_with("Items.") || arg.starts_with("Blocks.") {
                        return crate::source::forge::v1_7_10::mappings::vanilla_item_for_field(arg);
                    }
                    let start = arg.find("field_")?;
                    let field: String = arg[start..].chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
                    if field == "field_150328_O" { return Some("minecraft:poppy".to_owned()); }
                    crate::source::forge::v1_7_10::mappings::vanilla_item_for_field(&field)
                });
                item.map(|item| format!(
                    "new {g}.TemptGoal(this, {:?}D, net.minecraft.world.item.crafting.Ingredient.of(net.minecraft.core.registries.BuiltInRegistries.ITEM.get(net.minecraft.resources.ResourceLocation.parse({item:?}))), {})",
                    speed(0, 1.0), numbers.get(1).copied().unwrap_or(0.0) != 0.0))
            }
            "EntityAIOpenDoor" | "OpenDoorGoal" =>
                Some(format!("new {g}.OpenDoorGoal(this, true)")),
            "EntityAIMoveTowardsRestriction" | "MoveTowardsRestrictionGoal" =>
                Some(format!("new {g}.MoveTowardsRestrictionGoal(this, {:?}D)", speed(0, 1.0))),
            "EntityAIMoveTowardsTarget" | "MoveTowardsTargetGoal" =>
                Some(format!("new {g}.MoveTowardsTargetGoal(this, {:?}D, {})",
                    speed(0, 1.0), numbers.get(1).copied().unwrap_or(8.0) as i32)),
            "EntityAIFollowParent" | "FollowParentGoal" =>
                Some(format!("new {g}.FollowParentGoal(this, {:?}D)", speed(0, 1.0))),
            "EntityAISit" | "SitWhenOrderedToGoal" =>
                Some(format!("new {g}.SitWhenOrderedToGoal(this)")),
            "EntityAIFleeSun" | "FleeSunGoal" =>
                Some(format!("new {g}.FleeSunGoal(this, {:?}D)", speed(0, 1.0))),
            "EntityAILeapAtTarget" | "LeapAtTargetGoal" =>
                Some(format!("new {g}.LeapAtTargetGoal(this, {:?}F)", speed(0, 0.4))),
            "EntityAIAvoidEntity" | "MyEntityAIAvoidEntity" | "AvoidEntityGoal" if numbers.len() >= 3 =>
                Some(format!("new {g}.AvoidEntityGoal<>(this, {target_class}, {:?}F, {:?}D, {:?}D)",
                    numbers[0], numbers[1], numbers[2])),
            "EntityAIRandomSwimming" | "RandomSwimmingGoal" =>
                Some(format!("new {g}.RandomSwimmingGoal(this, {:?}D, {})",
                    speed(0, 1.0), numbers.get(1).copied().unwrap_or(40.0) as i32)),
            // The following goals accept the generated Mob/PathfinderMob base classes,
            // so they can be used without pretending a custom LIS mob is a vanilla
            // Creeper, Wolf, Horse, Dolphin, or other specialized entity subtype.
            "EntityAIBreakDoor" | "BreakDoorGoal" => {
                let difficulty = "difficulty -> difficulty == net.minecraft.world.Difficulty.HARD";
                if let Some(time) = numbers.first() {
                    Some(format!("new {g}.BreakDoorGoal(this, {}, {difficulty})", time.round() as i32))
                } else {
                    Some(format!("new {g}.BreakDoorGoal(this, {difficulty})"))
                }
            }
            "EntityAIFollowMob" | "FollowMobGoal" => Some(format!(
                "new {g}.FollowMobGoal(this, {:?}D, {:?}F, {:?}F)",
                speed(0, 1.0), speed(1, 2.0), speed(2, 10.0)
            )),
            "EntityAIFollowBoat" | "FollowBoatGoal" =>
                Some(format!("new {g}.FollowBoatGoal(this)")),
            "EntityAIRestrictSun" | "RestrictSunGoal" =>
                Some(format!("new {g}.RestrictSunGoal(this)")),
            "EntityAITryFindWater" | "EntityAIFindWater" | "TryFindWaterGoal" =>
                Some(format!("new {g}.TryFindWaterGoal(this)")),
            "EntityAIBreathAir" | "BreathAirGoal" =>
                Some(format!("new {g}.BreathAirGoal(this)")),
            "EntityAIStrollThroughVillage" | "StrollThroughVillageGoal" => {
                let interval = numbers.first().copied().unwrap_or(10.0).round().clamp(1.0, 1200.0) as i32;
                Some(format!("new {g}.StrollThroughVillageGoal(this, {interval})"))
            }
            "EntityAIMoveBackToVillage" | "MoveBackToVillageGoal" => Some(format!(
                "new {g}.MoveBackToVillageGoal(this, {:?}D, {check_no_action_time})",
                speed(0, 1.0)
            )),
            "EntityAIOcelotAttack" | "OcelotAttackGoal" =>
                Some(format!("new {g}.OcelotAttackGoal(this)")),
            "EntityAIClimbOnTopOfPowderSnow" | "ClimbOnTopOfPowderSnowGoal" =>
                Some(format!("new {g}.ClimbOnTopOfPowderSnowGoal(this, this.level())")),
            "EatBlockGoal" =>
                Some(format!("new {g}.EatBlockGoal(this)")),
            _ if lower.contains("wander") || lower.contains("stroll") =>
                Some(format!("new {g}.RandomStrollGoal(this, 1.0D)")),
            _ if lower.contains("attack") || lower.contains("melee") =>
                Some(format!("new {g}.MeleeAttackGoal(this, 1.0D, true)")),
            _ if lower.contains("swim") =>
                Some(format!("new {g}.FloatGoal(this)")),
            _ => None,
        }
    };

    let note = match &expression {
        Some(_) if name.starts_with("EntityAI") || name.ends_with("Goal") => String::new(),
        Some(_) => format!(" // approximates custom AI {name}"),
        None => format!(" // TODO: no 1.21 equivalent mapped for {name}"),
    };
    (expression, note)
}



pub(super) fn generate_raw_cube_entity_java(
    package: &str,
    entity: &EntityMetadata,
    pickup: &NativeRawCubePickupPlan,
) -> String {
    let class_name = generated_entity_class(entity);
    let default_item = pickup.item_ids.first().cloned().unwrap_or_default();
    let mut item_cases = String::new();
    for item_id in &pickup.item_ids {
        let field = java_field_name(item_id, "ITEM");
        item_cases.push_str(&format!(
            "            case \"{item_id}\" -> new ItemStack(ModItems.{field}.get(), this.getRawCubeCount());\n"
        ));
    }
    format!(r#"package {package}.entity;

import {package}.registry.ModItems;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.network.syncher.EntityDataAccessor;
import net.minecraft.network.syncher.EntityDataSerializers;
import net.minecraft.network.syncher.SynchedEntityData;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.InteractionResult;
import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.PathfinderMob;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.level.Level;

public final class {class_name} extends PathfinderMob {{
    private static final EntityDataAccessor<String> RAW_CUBE_ITEM =
        SynchedEntityData.defineId({class_name}.class, EntityDataSerializers.STRING);
    private static final EntityDataAccessor<Integer> RAW_CUBE_COUNT =
        SynchedEntityData.defineId({class_name}.class, EntityDataSerializers.INT);

    public {class_name}(EntityType<? extends PathfinderMob> entityType, Level level) {{
        super(entityType, level);
        this.setNoAi(true);
        // Keep vanilla gravity so dropped raw cubes fall and settle naturally.
        this.setInvulnerable(true);
    }}

    @Override
    protected void defineSynchedData(SynchedEntityData.Builder builder) {{
        super.defineSynchedData(builder);
        builder.define(RAW_CUBE_ITEM, "{default_item}");
        builder.define(RAW_CUBE_COUNT, 1);
    }}

    public void setRawCubeItemId(String itemId) {{
        this.entityData.set(RAW_CUBE_ITEM, itemId == null ? "{default_item}" : itemId);
    }}

    public String getRawCubeItemId() {{
        return this.entityData.get(RAW_CUBE_ITEM);
    }}

    public void setRawCubeCount(int count) {{
        this.entityData.set(RAW_CUBE_COUNT, Math.max(1, Math.min(64, count)));
    }}

    public int getRawCubeCount() {{
        return this.entityData.get(RAW_CUBE_COUNT);
    }}

    private ItemStack createRawCubeStack() {{
        return switch (this.getRawCubeItemId()) {{
{item_cases}            default -> ItemStack.EMPTY;
        }};
    }}

    @Override
    public void addAdditionalSaveData(CompoundTag tag) {{
        super.addAdditionalSaveData(tag);
        tag.putString("RawCubeItem", this.getRawCubeItemId());
        tag.putInt("RawCubeCount", this.getRawCubeCount());
    }}

    @Override
    public void readAdditionalSaveData(CompoundTag tag) {{
        super.readAdditionalSaveData(tag);
        if (tag.contains("RawCubeItem")) this.setRawCubeItemId(tag.getString("RawCubeItem"));
        if (tag.contains("RawCubeCount")) this.setRawCubeCount(tag.getInt("RawCubeCount"));
    }}

    @Override
    public InteractionResult mobInteract(Player player, InteractionHand hand) {{
        if (this.level().isClientSide) return InteractionResult.SUCCESS;
        ItemStack stack = this.createRawCubeStack();
        if (stack.isEmpty()) {{
            this.discard();
            return InteractionResult.CONSUME;
        }}
        boolean inserted = player.getInventory().add(stack);
        if (inserted || stack.isEmpty()) {{
            this.discard();
        }} else {{
            this.setRawCubeCount(stack.getCount());
        }}
        return InteractionResult.CONSUME;
    }}

    @Override
    public boolean isPickable() {{
        return !this.isRemoved();
    }}

    @Override
    protected void registerGoals() {{
        // The original pickup cube is stationary and has no AI goals.
    }}
}}
"#)
}

pub(super) fn generate_raw_cube_item_java(
    package: &str,
    entity: &EntityMetadata,
    _pickup: &NativeRawCubePickupPlan,
) -> String {
    let class_name = generated_entity_class(entity);
    let entity_field = java_field_name(&entity.registry_name, "ENTITY");
    format!(r#"package {package}.item;

import {package}.entity.{class_name};
import {package}.registry.ModEntities;
import java.util.List;
import net.minecraft.network.chat.Component;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.level.Level;

public final class RawCubeItem extends Item {{
    private final String rawCubeId;
    private final List<Component> legacyLore;

    public RawCubeItem(Item.Properties properties, String rawCubeId, List<Component> legacyLore) {{
        super(properties);
        this.rawCubeId = rawCubeId;
        this.legacyLore = List.copyOf(legacyLore);
    }}

    @Override
    public boolean hasCustomEntity(ItemStack stack) {{
        return true;
    }}

    @Override
    public Entity createEntity(Level level, Entity location, ItemStack stack) {{
        {class_name} cube = new {class_name}(ModEntities.{entity_field}.get(), level);
        cube.setRawCubeItemId(this.rawCubeId);
        cube.setRawCubeCount(stack.getCount());
        cube.moveTo(location.getX(), location.getY(), location.getZ(), location.getYRot(), 0.0F);
        cube.setDeltaMovement(location.getDeltaMovement());
        cube.hasImpulse = true;
        return cube;
    }}

    @Override
    public void appendHoverText(
        ItemStack stack,
        Item.TooltipContext context,
        List<Component> tooltipComponents,
        TooltipFlag tooltipFlag
    ) {{
        super.appendHoverText(stack, context, tooltipComponents, tooltipFlag);
        tooltipComponents.addAll(this.legacyLore);
    }}
}}
"#)
}

pub(super) fn generate_entity_java(
    package: &str,
    entity: &EntityMetadata,
    raw_cube_pickup: Option<&NativeRawCubePickupPlan>,
    deviant_input: Option<&LegacyDeviantEntityInput>,
) -> String {
    generate_entity_java_with_mutation(package, entity, raw_cube_pickup, deviant_input, false, false, false, None, None, None, None)
}

pub(super) fn generate_entity_java_with_mutation(
    package: &str,
    entity: &EntityMetadata,
    raw_cube_pickup: Option<&NativeRawCubePickupPlan>,
    deviant_input: Option<&LegacyDeviantEntityInput>,
    has_mutation_state: bool,
    is_imax_attack_immune: bool,
    is_conditional_damage_immune: bool,
    max_attack_entity_hooks: Option<&crate::conversion::entities::legacy_interactions::LegacyMaxAttackEntityHooks>,
    mutation_attack: Option<&LegacyMutationAttackBehavior>,
    supermutation_ai: Option<&crate::conversion::entities::legacy_interactions::LegacySupermutationAiBehavior>,
    ranged_projectile: Option<&ProjectileRecord>,
) -> String {
    if let Some(pickup) = raw_cube_pickup {
        return generate_raw_cube_entity_java(package, entity, pickup);
    }
    let class_name = generated_entity_class(entity);
    let multiversal_ghost = compact(&entity.class_name).contains("multiverseghost");
    let multiversal_ghost_members = if multiversal_ghost {
        r#"
    private static final net.minecraft.network.syncher.EntityDataAccessor<String> MODPORT_GHOST_OWNER =
        net.minecraft.network.syncher.SynchedEntityData.defineId(CLASS_NAME.class, net.minecraft.network.syncher.EntityDataSerializers.STRING);
    private static final net.minecraft.network.syncher.EntityDataAccessor<Integer> MODPORT_GHOST_POSE =
        net.minecraft.network.syncher.SynchedEntityData.defineId(CLASS_NAME.class, net.minecraft.network.syncher.EntityDataSerializers.INT);
    private final java.util.Set<java.util.UUID> modportGhostHits = new java.util.HashSet<>();

    @Override
    protected void defineSynchedData(net.minecraft.network.syncher.SynchedEntityData.Builder builder) {
        super.defineSynchedData(builder);
        builder.define(MODPORT_GHOST_OWNER, "");
        builder.define(MODPORT_GHOST_POSE, 0);
    }

    public int getMultiversalPose() {
        return this.entityData.get(MODPORT_GHOST_POSE);
    }

    public String getMultiversalOwner() {
        return this.entityData.get(MODPORT_GHOST_OWNER);
    }

    @Override
    public void initializeMultiversalOwner(String ownerId, int pose) {
        this.entityData.set(MODPORT_GHOST_OWNER, ownerId);
        this.entityData.set(MODPORT_GHOST_POSE, net.minecraft.util.Mth.clamp(pose, 0, 2));
        if (!this.level().isClientSide()) {
            this.getPersistentData().putString("modport_multiversal_owner", ownerId);
        }
    }

    @Override
    public void tick() {
        super.tick();
        if (this.level().isClientSide()) return;
        net.minecraft.nbt.CompoundTag data = this.getPersistentData();
        if (this.tickCount >= 30) {
            this.discard();
            return;
        }
        String ownerId = data.getString("modport_multiversal_owner");
        if (!ownerId.isEmpty() && this.entityData.get(MODPORT_GHOST_OWNER).isEmpty()) {
            this.entityData.set(MODPORT_GHOST_OWNER, ownerId);
            this.entityData.set(MODPORT_GHOST_POSE, this.getRandom().nextInt(3));
        }
        net.minecraft.world.phys.Vec3 motion = new net.minecraft.world.phys.Vec3(
            data.getDouble("modport_multiversal_motion_x"),
            data.getDouble("modport_multiversal_motion_y"),
            data.getDouble("modport_multiversal_motion_z")
        );
        this.setDeltaMovement(motion);
        this.hasImpulse = true;
        data.putDouble("modport_multiversal_motion_x", motion.x * 1.15D);
        data.putDouble("modport_multiversal_motion_y", motion.y * 1.15D);
        data.putDouble("modport_multiversal_motion_z", motion.z * 1.15D);
        net.minecraft.world.phys.AABB sweptBounds = this.getBoundingBox().expandTowards(motion).inflate(0.8D);
        if (ownerId.isEmpty()) return;
        java.util.UUID ownerUuid;
        try {
            ownerUuid = java.util.UUID.fromString(ownerId);
        } catch (IllegalArgumentException ignored) {
            return;
        }
        net.minecraft.world.entity.player.Player owner = this.level().getPlayerByUUID(ownerUuid);
        if (owner == null) return;
        net.minecraft.world.phys.Vec3 sweepStart = this.position().add(0.0D, this.getBbHeight() * 0.5D, 0.0D);
        net.minecraft.world.phys.Vec3 sweepEnd = sweepStart.add(motion);
        for (net.minecraft.world.entity.LivingEntity target : this.level().getEntitiesOfClass(
            net.minecraft.world.entity.LivingEntity.class, sweptBounds,
            candidate -> candidate != owner && candidate != this
        )) {
            boolean crossed = target.getBoundingBox().inflate(0.45D).clip(sweepStart, sweepEnd).isPresent();
            if (!crossed || !this.modportGhostHits.add(target.getUUID())) continue;
            PACKAGE_NAME.combat.CombatDamage.dealTrueDamage(
                owner, target, (float)(target.getMaxHealth() * 0.7D)
            );
        }
    }
"#.replace("CLASS_NAME", &class_name).replace("PACKAGE_NAME", package)
    } else {
        String::new()
    };
    let imax_attack_immune_constructor = if is_imax_attack_immune {
        "        this.getPersistentData().putBoolean(\"modport_legacy_imax_attack_immune\", true);\n"
    } else {
        ""
    };
    let conditional_damage_immune_constructor = if is_conditional_damage_immune {
        "        this.getPersistentData().putBoolean(\"modport_legacy_conditional_damage_immune\", true);\n"
    } else { "" };
    let max_attack_entity_hooks_constructor = max_attack_entity_hooks.map(|hooks| {
        let mut code = String::new();
        if let Some(multiplier) = hooks.hit_effect_multiplier {
            code.push_str(&format!(
                "        this.getPersistentData().putFloat(\"modport_legacy_hit_effect_multiplier\", {:.6}F);\n",
                multiplier
            ));
        }
        if let Some(additive) = hooks.hit_effect_additive {
            code.push_str(&format!(
                "        this.getPersistentData().putFloat(\"modport_legacy_hit_effect_additive\", {:.6}F);\n",
                additive
            ));
        }
        if let Some(resistance) = hooks.knockback_resistance {
            code.push_str(&format!(
                "        this.getPersistentData().putFloat(\"modport_legacy_knockback_resistance\", {:.6}F);\n",
                resistance
            ));
        }
        if let Some(owner_only) = hooks.conditional_damage_owner_only {
            code.push_str(&format!(
                "        this.getPersistentData().putBoolean(\"modport_legacy_conditional_damage_owner_only\", {});\n",
                owner_only
            ));
        }
        code
    }).unwrap_or_default();
    let ghost_interface = if multiversal_ghost {
        format!(" implements {package}.combat.RightClickTrueDamage.MultiversalGhostOwner")
    } else {
        String::new()
    };
    let ghost_constructor = if multiversal_ghost {
        "        this.setNoAi(true);\n        this.setNoGravity(true);\n        this.setInvulnerable(true);\n        this.noPhysics = true;\n".to_owned()
    } else {
        String::new()
    };
    let mutation_state = if has_mutation_state {
        r#"
    private static final net.minecraft.network.syncher.EntityDataAccessor<Integer> LEGACY_MUTATION =
        net.minecraft.network.syncher.SynchedEntityData.defineId(CLASS_NAME.class, net.minecraft.network.syncher.EntityDataSerializers.INT);

    @Override
    protected void defineSynchedData(net.minecraft.network.syncher.SynchedEntityData.Builder builder) {
        super.defineSynchedData(builder);
        builder.define(LEGACY_MUTATION, 0);
    }

    public int getLegacyMutation() {
        return this.entityData.get(LEGACY_MUTATION);
    }

    public void setLegacyMutation(int mutation) {
        int value = net.minecraft.util.Mth.clamp(mutation, 0, 3);
        this.entityData.set(LEGACY_MUTATION, value);
        if (!this.level().isClientSide()) {
            this.getPersistentData().putInt("modport_legacy_mutation", value);
        }
    }

    @Override
    public void tick() {
        super.tick();
        if (this.level().isClientSide() || this.getLegacyMutation() <= 0
                || this.getLegacyMutation() >= 3 || this.getMaxHealth() <= 0.0F) return;
        double healthRatio = this.getHealth() / this.getMaxHealth();
        int nextStage = healthRatio <= 0.33D ? 3 : healthRatio <= 0.66D ? 2 : 1;
        if (nextStage > this.getLegacyMutation()) this.setLegacyMutation(nextStage);
    }

    @Override
    public void addAdditionalSaveData(net.minecraft.nbt.CompoundTag tag) {
        super.addAdditionalSaveData(tag);
        tag.putInt("LegacyMutation", this.getLegacyMutation());
    }

    @Override
    public void readAdditionalSaveData(net.minecraft.nbt.CompoundTag tag) {
        super.readAdditionalSaveData(tag);
        this.setLegacyMutation(tag.contains("LegacyMutation")
            ? tag.getInt("LegacyMutation") : tag.getInt("modport_legacy_mutation"));
    }
"#.replace("CLASS_NAME", &class_name)
    } else { String::new() };
    let behavior = &entity.behavior;
    let ranged_delay = supermutation_ai.and_then(|ai| {
        Some((
            ai.ranged_attack_delay_base?,
            ai.ranged_attack_delay_per_mutation?,
            ai.ranged_attack_delay_default.unwrap_or(ai.ranged_attack_delay_base?),
        ))
    }).filter(|_| has_mutation_state);
    let ranged_attack_goal_members = if ranged_delay.is_some() {
        r#"
    private static final class LegacyMutableRangedAttackGoal extends net.minecraft.world.entity.ai.goal.Goal {
        private final net.minecraft.world.entity.Mob mob;
        private final java.util.function.IntSupplier attackDelay;
        private final java.util.function.Consumer<net.minecraft.world.entity.LivingEntity> attack;
        private final Runnable beforeShoot;
        private final double maxDistance;
        private int attackTimer;

        private LegacyMutableRangedAttackGoal(
            net.minecraft.world.entity.Mob mob,
            java.util.function.IntSupplier attackDelay,
            double maxDistance,
            java.util.function.Consumer<net.minecraft.world.entity.LivingEntity> attack,
            Runnable beforeShoot
        ) {
            this.mob = mob;
            this.attackDelay = attackDelay;
            this.maxDistance = maxDistance;
            this.attack = attack;
            this.beforeShoot = beforeShoot;
            this.setFlags(java.util.EnumSet.noneOf(net.minecraft.world.entity.ai.goal.Goal.Flag.class));
        }

        @Override
        public boolean canUse() {
            return this.mob.getTarget() != null;
        }

        @Override
        public boolean canContinueToUse() {
            return this.mob.getTarget() != null;
        }

        @Override
        public void start() {
            this.attackTimer = 0;
        }

        @Override
        public void stop() {
            this.mob.setTarget(null);
        }

        @Override
        public void tick() {
            net.minecraft.world.entity.LivingEntity target = this.mob.getTarget();
            if (target == null) return;
            int delay = Math.max(1, this.attackDelay.getAsInt());
            if (Math.sqrt(this.mob.distanceToSqr(target)) < this.maxDistance
                    && this.mob.getSensing().hasLineOfSight(target)) {
                ++this.attackTimer;
                if (this.attackTimer == delay - 10) this.beforeShoot.run();
                if (this.attackTimer == delay) {
                    this.attack.accept(target);
                    this.attackTimer = delay * -2;
                }
            } else if (this.attackTimer > 0) {
                --this.attackTimer;
            }
        }
    }

"#.to_owned()
    } else {
        String::new()
    };
    let ranged_before_shoot_method = supermutation_ai
        .and_then(|behavior| behavior.ranged_before_shoot_sound.as_deref())
        .and_then(|sound| legacy_sound_event_expression(package, sound))
        .map(|sound_expression| format!(
            "    private void playLegacyRangedBeforeShootSound() {{\n        net.minecraft.sounds.SoundEvent beforeSound = {sound_expression};\n        if (beforeSound != null) {{\n            float beforePitch = (this.getRandom().nextFloat() - this.getRandom().nextFloat()) * 0.2F + 1.0F;\n            this.level().playSound(null, this.blockPosition(), beforeSound, net.minecraft.sounds.SoundSource.HOSTILE, 10.0F, beforePitch);\n        }}\n    }}\n",
        ))
        .unwrap_or_default();
    let ranged_attack_projectile_method = if ranged_delay.is_some() {
        let shot_sound = supermutation_ai
            .and_then(|behavior| behavior.ranged_attack_sound.as_deref())
            .and_then(|sound| legacy_sound_event_expression(package, sound))
            .map(|sound_expression| format!(
                "        net.minecraft.sounds.SoundEvent shotSound = {sound_expression};\n        if (shotSound != null) {{\n            float shotPitch = (this.getRandom().nextFloat() - this.getRandom().nextFloat()) * 0.2F + 1.0F;\n            this.level().playSound(null, this.blockPosition(), shotSound, net.minecraft.sounds.SoundSource.HOSTILE, 10.0F, shotPitch);\n        }}\n",
            ))
            .unwrap_or_default();
        let factory_arguments = supermutation_ai
            .map(|behavior| behavior.ranged_projectile_factory_arguments.as_slice())
            .unwrap_or(&[]);
        let factory_prefix_supported = factory_arguments.len() >= 7
            && (factory_arguments[0].to_ascii_lowercase().contains("world")
                || factory_arguments[0].contains("field_70170_p"))
            && (factory_arguments[1].contains("parent") || factory_arguments[1].contains("owner"))
            && factory_arguments[2].trim() == "x"
            && factory_arguments[3].trim() == "y"
            && factory_arguments[4].trim() == "z";
        let factory_comment = if factory_arguments.is_empty() {
            "// Original projectile factory was unavailable (compiled-only or unsupported); using the generated fallback.\n".to_owned()
        } else {
            format!(
                "// Recovered source projectile factory arguments: {}\n",
                factory_arguments.join(", ").replace("*/", "* /").replace('\r', " ").replace('\n', " ")
            )
        };
        let spawn_expression = ranged_projectile
            .filter(|projectile| projectile.is_fireball && factory_prefix_supported)
            .map(|projectile| {
                let generated_class = generated_projectile_class(projectile);
                let field = projectile_entity_field(projectile);
                let power = supermutation_ai
                    .and_then(|behavior| behavior.ranged_projectile_explosion_power)
                    .unwrap_or(4);
                let divisor = supermutation_ai
                    .and_then(|behavior| behavior.ranged_projectile_damage_divisor)
                    .unwrap_or(0);
                format!(
                    "        {generated_class} projectile = new {generated_class}({package}.registry.ModEntities.{field}.get(), this.level(), this, direction, {power}, {divisor});\n"
                )
            })
            .unwrap_or_else(|| {
                "        net.minecraft.world.entity.projectile.LargeFireball projectile = new net.minecraft.world.entity.projectile.LargeFireball(this.level(), this, direction, 4);\n".to_owned()
            });
        format!(
            r#"
    private void fireLegacyRangedProjectile(net.minecraft.world.entity.LivingEntity target) {{
        if (this.level().isClientSide()) return;
        net.minecraft.world.phys.Vec3 look = this.getLookAngle();
        double spawnX = this.getX() + look.x * 4.0D;
        double spawnY = this.getY() + this.getBbHeight() / 2.0D + 0.5D;
        double spawnZ = this.getZ() + look.z * 4.0D;
        net.minecraft.world.phys.Vec3 direction = new net.minecraft.world.phys.Vec3(
            target.getX() - spawnX,
            target.getY() + target.getBbHeight() / 2.0D - spawnY,
            target.getZ() - spawnZ
        );
{shot_sound}{factory_comment}{spawn_expression}        projectile.setPos(spawnX, spawnY, spawnZ);
        this.level().addFreshEntity(projectile);
    }}
"#,
            spawn_expression = spawn_expression,
            shot_sound = shot_sound,
            factory_comment = factory_comment
        )
    } else {
        String::new()
    };
    let mutation_attack_code = mutation_attack.map(|attack| {
        if attack.deals_true_damage {
            format!(
                "        if (!this.level().isClientSide() && target instanceof net.minecraft.world.entity.LivingEntity livingTarget) {{\n            var damageResult = {package}.combat.CombatDamage.dealTrueDamage(this, livingTarget, (float)(livingTarget.getMaxHealth() * ({base}D + {per}D * this.getLegacyMutation())));\n            hit = damageResult.didSuccessfulHit();\n        }}\n",
                base = attack.divisor_base,
                per = attack.divisor_per_mutation,
            )
        } else {
            format!(
                "        if (!this.level().isClientSide() && target instanceof net.minecraft.world.entity.LivingEntity livingTarget) {{\n            var damageResult = {package}.combat.CombatDamage.dealMaxHealthDamage(this, livingTarget, Math.max(1, (int)Math.round({base}D + {per}D * this.getLegacyMutation())), 1.0F);\n            hit = damageResult.didSuccessfulHit();\n        }}\n",
                base = attack.divisor_base,
                per = attack.divisor_per_mutation,
            )
        }
    }).unwrap_or_default();
    let ai = entity.ai_classes.join(" ").to_ascii_lowercase();
    let has_melee = behavior.tasks.iter().any(|task| {
        let name = task.class_name.to_ascii_lowercase();
        name.contains("melee") || name.contains("attackoncollide") || name.contains("attackmelee")
    }) || ["melee", "attackoncollide", "attackmelee"].iter().any(|t| ai.contains(t));
    let has_ranged = behavior.tasks.iter().any(|task| {
        let name = task.class_name.to_ascii_lowercase();
        name.contains("ranged") || name.contains("floatattack")
            || name.contains("arrowattack") || name.contains("projectile")
    }) || ["ranged", "floatattack", "arrowattack", "projectile"].iter()
        .any(|marker| ai.contains(marker));
    let has_player_target = behavior.tasks.iter().any(|task| {
        task.target && (
            task.args.iter().any(|argument| argument == "Player" || argument == "EntityPlayer" || argument.ends_with("Player"))
            || (task.class_name.to_ascii_lowercase().contains("nearestattackabletarget")
                && !task.args.iter().any(|argument| argument.starts_with("Entity") || argument.ends_with("Player")))
        )
    });
    let has_nearest_target = behavior.tasks.iter().any(|task| {
        task.target && task.class_name.to_ascii_lowercase().contains("nearestattackabletarget")
    }) || ai.contains("nearestattackabletarget");
    let has_hurt_target = behavior.tasks.iter().any(|task| {
        task.target && task.class_name.to_ascii_lowercase().contains("hurtby")
    });
    let hostile_mob = entity_category(entity) == "MONSTER";
    // Some legacy monsters inherit their attack and target selectors from
    // EntityMob/EntityDeviantMob. Those parent tasks are not repeated in every
    // concrete class, so recover a conservative melee/player-target fallback.
    let hostile_melee_fallback = hostile_mob && entity.attack_damage > 0.0
        && !has_melee && !has_ranged && ranged_delay.is_none();
    let mut goals = String::new();
    if behavior.tasks.is_empty() {
        let has_target = ["nearestattackabletarget", "hurtbytarget"].iter().any(|t| ai.contains(t))
            || has_melee || has_ranged || hostile_mob;
        let g = "net.minecraft.world.entity.ai.goal";
        goals.push_str(&format!("        this.goalSelector.addGoal(0, new {g}.FloatGoal(this));\n"));
        if has_melee || hostile_melee_fallback {
            goals.push_str(&format!("        this.goalSelector.addGoal(2, new {g}.MeleeAttackGoal(this, 1.0D, true));\n"));
        }
        goals.push_str(&format!("        this.goalSelector.addGoal(5, new {g}.RandomStrollGoal(this, 1.0D));\n"));
        goals.push_str(&format!("        this.goalSelector.addGoal(6, new {g}.LookAtPlayerGoal(this, net.minecraft.world.entity.player.Player.class, 8.0F));\n"));
        goals.push_str(&format!("        this.goalSelector.addGoal(7, new {g}.RandomLookAroundGoal(this));\n"));
        if has_target {
            goals.push_str(&format!("        this.targetSelector.addGoal(1, new {g}.target.HurtByTargetGoal(this));\n"));
            goals.push_str(&format!("        this.targetSelector.addGoal(2, new {g}.target.NearestAttackableTargetGoal<>(this, net.minecraft.world.entity.player.Player.class, true));\n"));
        }
    } else {
        for task in &behavior.tasks {
            let (expr, note) = map_ai_task(task);
            let selector = if task.target { "targetSelector" } else { "goalSelector" };
            let expr = expr.filter(|e| {
                (!e.contains("FollowOwnerGoal") || behavior.tameable)
                    && (!e.contains("SitWhenOrderedToGoal") || behavior.tameable)
                    && (!e.contains("OwnerHurt") || behavior.tameable)
                    && (!e.contains("BreedGoal") || behavior.breedable)
                    && (!e.contains("FollowParentGoal") || behavior.breedable)
            });
            match expr {
                Some(expr) => goals.push_str(&format!("        this.{selector}.addGoal({}, {expr});{note}\n", task.priority)),
                None => goals.push_str(&format!("        //{note} (priority {}, args {:?})\n", task.priority, task.args)),
            }
        }
        if hostile_melee_fallback {
            let g = "net.minecraft.world.entity.ai.goal";
            goals.push_str(&format!("        this.goalSelector.addGoal(2, new {g}.MeleeAttackGoal(this, 1.0D, true));\n"));
        }
        if has_melee || has_ranged || hostile_melee_fallback || ranged_delay.is_some() {
            let g = "net.minecraft.world.entity.ai.goal";
            if !has_hurt_target {
                goals.push_str(&format!("        this.targetSelector.addGoal(1, new {g}.target.HurtByTargetGoal(this));\n"));
            }
            if !behavior.tameable && !has_nearest_target && !has_player_target {
                goals.push_str(&format!("        this.targetSelector.addGoal(2, new {g}.target.NearestAttackableTargetGoal<>(this, net.minecraft.world.entity.player.Player.class, true));\n"));
            }
        }
    }
    if let Some((base, per_mutation, default_delay)) = ranged_delay {
        let before_callback = if supermutation_ai
            .and_then(|behavior| behavior.ranged_before_shoot_sound.as_deref())
            .and_then(|sound| legacy_sound_event_expression(package, sound))
            .is_some() {
                "this::playLegacyRangedBeforeShootSound"
            } else {
                "() -> {}"
            };
        goals.push_str(&format!(
            "        this.goalSelector.addGoal(7, new LegacyMutableRangedAttackGoal(this, () -> {{ int mutation = Math.max(0, this.getLegacyMutation()); return mutation == 0 ? {default_delay} : Math.max(1, (int)Math.round({base}D + {per_mutation}D * mutation)); }}, 64.0D, this::fireLegacyRangedProjectile, {before_callback}));\n",
        ));
    }
    let mut sounds = String::new();
    let sound_method = |value: &Option<String>, signature: &str| -> String {
        if let Some(constant) = value.as_deref().and_then(crate::source::forge::v1_12_2::audio::sound_events::vanilla_sound_constant) {
            return format!(
                "\n    @Override\n    {signature} {{\n        return {package}.registry.LegacySounds.vanilla(\"{constant}\");\n    }}\n"
            );
        }
        match value.as_deref().and_then(entity_sound_id) {
            Some(id) => format!(
                "\n    @Override\n    {signature} {{\n        return {package}.registry.ModEntities.{}.get();\n    }}\n",
                entity_sound_field(&id)
            ),
            None => String::new(),
        }
    };
    sounds.push_str(&sound_method(&behavior.living_sound, "protected net.minecraft.sounds.SoundEvent getAmbientSound()"));
    sounds.push_str(&sound_method(&behavior.hurt_sound, "protected net.minecraft.sounds.SoundEvent getHurtSound(net.minecraft.world.damagesource.DamageSource source)"));
    sounds.push_str(&sound_method(&behavior.death_sound, "protected net.minecraft.sounds.SoundEvent getDeathSound()"));
    let (movement_members, movement_ctor) = if entity.flying_mob {
        goals = goals.replace(
            "new net.minecraft.world.entity.ai.goal.RandomStrollGoal(this, 1.0D)",
            "new net.minecraft.world.entity.ai.goal.WaterAvoidingRandomFlyingGoal(this, 1.0D)",
        );
        if !goals.contains("WaterAvoidingRandomFlyingGoal") {
            goals.push_str("        this.goalSelector.addGoal(5, new net.minecraft.world.entity.ai.goal.WaterAvoidingRandomFlyingGoal(this, 1.0D));\n");
        }
        ("
    @Override
    protected net.minecraft.world.entity.ai.navigation.PathNavigation createNavigation(Level level) {
        net.minecraft.world.entity.ai.navigation.FlyingPathNavigation navigation =
            new net.minecraft.world.entity.ai.navigation.FlyingPathNavigation(this, level);
        navigation.setCanOpenDoors(false);
        navigation.setCanFloat(true);
        navigation.setCanPassDoors(true);
        return navigation;
    }

    @Override
    public boolean isNoGravity() {
        return true;
    }

    @Override
    public boolean causeFallDamage(float distance, float multiplier, net.minecraft.world.damagesource.DamageSource source) {
        return false;
    }

    @Override
    protected void checkFallDamage(double y, boolean onGround, net.minecraft.world.level.block.state.BlockState state, net.minecraft.core.BlockPos pos) {
    }
".to_owned(), "        this.moveControl = new net.minecraft.world.entity.ai.control.FlyingMoveControl(this, 20, true);\n".to_owned())
    } else if entity.water_mob {
        goals = goals.replace(
            "new net.minecraft.world.entity.ai.goal.RandomStrollGoal(this, 1.0D)",
            "new net.minecraft.world.entity.ai.goal.RandomSwimmingGoal(this, 1.0D, 40)",
        );
        if !goals.contains("RandomSwimmingGoal") {
            goals.push_str("        this.goalSelector.addGoal(5, new net.minecraft.world.entity.ai.goal.RandomSwimmingGoal(this, 1.0D, 40));\n");
        }
        ("
    @Override
    protected net.minecraft.world.entity.ai.navigation.PathNavigation createNavigation(Level level) {
        net.minecraft.world.entity.ai.navigation.WaterBoundPathNavigation navigation =
            new net.minecraft.world.entity.ai.navigation.WaterBoundPathNavigation(this, level);
        navigation.setCanFloat(true);
        return navigation;
    }
".to_owned(),
"        this.moveControl = new net.minecraft.world.entity.ai.control.SmoothSwimmingMoveControl(this, 85, 10, 1.0F, 1.0F, false);\n".to_owned())
    } else { (String::new(), String::new()) };

    let supported_path_types = [
        "BLOCKED", "OPEN", "WALKABLE", "WATER", "LAVA", "DANGER_FIRE", "DAMAGE_FIRE",
        "DANGER_OTHER", "DAMAGE_OTHER", "DOOR_WOOD_CLOSED", "DOOR_IRON_CLOSED",
        "FENCE", "RAIL", "UNPASSABLE_RAIL", "POWDER_SNOW"
    ];
    let pathfinding_malus = behavior.pathfinding_malus.iter()
        .filter(|(kind, value)| supported_path_types.contains(&kind.as_str()) && value.is_finite())
        .map(|(kind, value)| format!(
            "        this.setPathfindingMalus(net.minecraft.world.level.pathfinder.PathType.{kind}, {value}F);\n"
        )).collect::<String>();

    let deviant_interaction = if let Some(trade) = deviant_input {
        let input_field = java_field_name(&trade.input_item, "ITEM");
        let output_field = java_field_name(&trade.output_item, "ITEM");
        let source = r#"
    @Override
    public net.minecraft.world.InteractionResult mobInteract(
        net.minecraft.world.entity.player.Player player,
        net.minecraft.world.InteractionHand hand
    ) {
        net.minecraft.world.item.ItemStack input = player.getItemInHand(hand);
        if (this.getPersistentData().getInt("modport_legacy_mutation") >= 3
                && input.is(__INPUT_ITEM__)) {
            if (!this.level().isClientSide()) {
                this.spawnAtLocation(new net.minecraft.world.item.ItemStack(__OUTPUT_ITEM__));
                this.setLegacyMutation(1);
            }
            input.shrink(1);
            return net.minecraft.world.InteractionResult.sidedSuccess(this.level().isClientSide());
        }
        return super.mobInteract(player, hand);
    }
"#;
        source
            .replace("__INPUT_ITEM__", &format!("{package}.registry.ModItems.{input_field}.get()"))
            .replace("__OUTPUT_ITEM__", &format!("{package}.registry.ModItems.{output_field}.get()"))
    } else {
        String::new()
    };
    let (base_import, base_class, base_members) = if behavior.tameable {
        ("net.minecraft.world.entity.TamableAnimal", "TamableAnimal", "")
    } else if behavior.breedable {
        ("net.minecraft.world.entity.animal.Animal", "Animal", "")
    } else {
        ("net.minecraft.world.entity.PathfinderMob", "PathfinderMob", "")
    };
    let _ = base_members;
    let breed_offspring = if behavior.tameable || behavior.breedable {
        let breeding_food = if behavior.breeding_items.is_empty() {
            "false".to_owned()
        } else {
            behavior.breeding_items.iter().map(|item| format!(
                "stack.is(net.minecraft.core.registries.BuiltInRegistries.ITEM.get(net.minecraft.resources.ResourceLocation.parse({item:?})))"
            )).collect::<Vec<_>>().join(" || ")
        };
        format!(r#"
    @Override
    public boolean isFood(net.minecraft.world.item.ItemStack stack) {{
        return {breeding_food};
    }}

    @Override
    public net.minecraft.world.entity.AgeableMob getBreedOffspring(net.minecraft.server.level.ServerLevel level, net.minecraft.world.entity.AgeableMob partner) {{
        net.minecraft.world.entity.Entity child = this.getType().create(level);
        return child instanceof net.minecraft.world.entity.AgeableMob ageable ? ageable : null;
    }}
"#)
    } else { String::new() };
    let sound_cue_code = {
        let mut attack = String::new();
        let mut ambient = String::new();
        for cue in &behavior.sound_cues {
            let event = if let Some(constant) = crate::source::forge::v1_12_2::audio::sound_events::vanilla_sound_constant(&cue.sound) {
                format!("{package}.registry.LegacySounds.vanilla(\"{constant}\")")
            } else if let Some(id) = entity_sound_id(&cue.sound) {
                format!("{package}.registry.ModEntities.{}.get()", entity_sound_field(&id))
            } else { continue };
            let play = |at: &str| format!(
                "this.level().playSound(null, {at}, {event}, net.minecraft.sounds.SoundSource.NEUTRAL, {:?}F, {:?}F)",
                cue.volume, cue.pitch
            );
            if cue.on_attack {
                attack.push_str(&format!(
                    "            if (this.random.nextFloat() < {:?}F) {play};\n", cue.chance, play = play("target.blockPosition()")
                ));
            } else {
                let guard = if cue.requires_passenger { "this.isVehicle() && " } else { "" };
                ambient.push_str(&format!(
                    "        if ({guard}this.random.nextFloat() < {:?}F) {play};\n", cue.chance, play = play("this.blockPosition()")
                ));
            }
        }
        let mut code = String::new();
        if !attack.is_empty() || !mutation_attack_code.is_empty() {
            code.push_str(&format!(r#"
    @Override
    public boolean doHurtTarget(net.minecraft.world.entity.Entity target) {{
        boolean hit = super.doHurtTarget(target);
        if (!this.level().isClientSide()) {{
{mutation_attack_code}        }}
        if (hit && !this.level().isClientSide()) {{
{attack}        }}
        return hit;
    }}
"#));
        }
        if !ambient.is_empty() {
            code.push_str(&format!(r#"
    @Override
    public void customServerAiStep() {{
        super.customServerAiStep();
{ambient}    }}
"#));
        }
        code
    };
    let taming_interaction = if behavior.tameable && !behavior.taming.is_empty() && deviant_interaction.is_empty() {
        let mut checks = String::new();
        for (token, chance) in &behavior.taming {
            if let Some(id) = crate::source::forge::v1_7_10::mappings::vanilla_item_for_field(token) {
                checks.push_str(&format!(
                    "        if (!this.isTame() && stack.is(net.minecraft.core.registries.BuiltInRegistries.ITEM.get(net.minecraft.resources.ResourceLocation.parse(\"{id}\")))) {{\n            return this.legacyTameAttempt(player, stack, {chance});\n        }}\n"
                ));
            }
        }
        if checks.is_empty() { String::new() } else {
            format!(r#"
    @Override
    public net.minecraft.world.InteractionResult mobInteract(net.minecraft.world.entity.player.Player player, net.minecraft.world.InteractionHand hand) {{
        net.minecraft.world.item.ItemStack stack = player.getItemInHand(hand);
{checks}        return super.mobInteract(player, hand);
    }}

    private net.minecraft.world.InteractionResult legacyTameAttempt(net.minecraft.world.entity.player.Player player, net.minecraft.world.item.ItemStack stack, int oneIn) {{
        if (!this.level().isClientSide()) {{
            if (this.random.nextInt(oneIn) == 0) {{
                this.tame(player);
                this.heal(this.getMaxHealth());
                this.level().broadcastEntityEvent(this, (byte) 7);
            }} else {{
                this.level().broadcastEntityEvent(this, (byte) 6);
            }}
        }}
        if (!player.getAbilities().instabuild) stack.shrink(1);
        return net.minecraft.world.InteractionResult.sidedSuccess(this.level().isClientSide());
    }}
"#)
        }
    } else { String::new() };
    format!(r#"package {package}.entity;

import net.minecraft.world.entity.EntityType;
import {base_import};
import net.minecraft.world.level.Level;

public final class {class_name} extends {base_class}{ghost_interface} {{
{mutation_state}{multiversal_ghost_members}{ranged_attack_goal_members}
    public {class_name}(EntityType<? extends {base_class}> entityType, Level level) {{
        super(entityType, level);
{movement_ctor}{ghost_constructor}{imax_attack_immune_constructor}{conditional_damage_immune_constructor}{max_attack_entity_hooks_constructor}{pathfinding_malus}    }}
{movement_members}{breed_offspring}{taming_interaction}{sound_cue_code}
{deviant_interaction}{ranged_attack_projectile_method}{ranged_before_shoot_method}
    @Override
    protected void registerGoals() {{
        super.registerGoals();
{goals}    }}
{sounds}}}
"#,
        ranged_attack_goal_members = ranged_attack_goal_members,
        ghost_interface = ghost_interface,
        ranged_before_shoot_method = ranged_before_shoot_method,
        max_attack_entity_hooks_constructor = max_attack_entity_hooks_constructor,
        conditional_damage_immune_constructor = conditional_damage_immune_constructor,
    )
}

pub(super) fn generate_entity_spawn_placements_java(package: &str, entities: &[EntityMetadata]) -> String {
    let mut body = format!(r#"package {package}.entity;

import {package}.NeoForgeMod;
import {package}.registry.ModEntities;
import net.minecraft.core.BlockPos;
import net.minecraft.util.RandomSource;
import net.minecraft.world.Difficulty;
import net.minecraft.world.entity.Mob;
import net.minecraft.world.entity.SpawnPlacementTypes;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.levelgen.Heightmap;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.entity.RegisterSpawnPlacementsEvent;

@EventBusSubscriber(modid = NeoForgeMod.MOD_ID, bus = EventBusSubscriber.Bus.MOD)
public final class ModEntitySpawnPlacements {{
    private ModEntitySpawnPlacements() {{}}

    @SubscribeEvent
    public static void register(RegisterSpawnPlacementsEvent event) {{
"#);
    for entity in entities {
        let field = java_field_name(&entity.registry_name, "ENTITY");
        let (placement, heightmap) = if entity.flying_mob {
            ("NO_RESTRICTIONS", "WORLD_SURFACE")
        } else if entity.water_mob {
            ("IN_WATER", "OCEAN_FLOOR")
        } else {
            ("ON_GROUND", "MOTION_BLOCKING_NO_LEAVES")
        };
        let mut conditions = vec![
            "Mob.checkMobSpawnRules(type, level, reason, pos, random)".to_owned()
        ];
        let spawn = &entity.behavior.spawn_rules;
        if spawn.reject_peaceful {
            conditions.push("level.getDifficulty() != Difficulty.PEACEFUL".to_owned());
        }
        if spawn.dimension_id == Some(0) {
            conditions.push("level.getLevel().dimension() == Level.OVERWORLD".to_owned());
        }
        if let Some(chance) = spawn.random_chance_one_in.filter(|value| *value > 0) {
            conditions.push(format!("random.nextInt({chance}) == 0"));
        }
        let predicate = conditions.join(" &&\n                ");
        body.push_str(&format!(
            "        event.register(ModEntities.{field}.get(), SpawnPlacementTypes.{placement}, Heightmap.Types.{heightmap},\n            (type, level, reason, pos, random) -> {predicate},\n            RegisterSpawnPlacementsEvent.Operation.REPLACE);\n"
        ));
    }
    body.push_str("    }\n}\n");
    body
}

pub(super) fn generate_entity_attributes_java(package: &str, entities: &[EntityMetadata]) -> String {
    let mut body = format!(r#"package {package}.entity;

import {package}.registry.ModEntities;
import net.minecraft.world.entity.Mob;
import net.minecraft.world.entity.ai.attributes.Attributes;
import net.neoforged.neoforge.event.entity.EntityAttributeCreationEvent;

public final class ModEntityAttributes {{
    private ModEntityAttributes() {{}}

    public static void createAttributes(EntityAttributeCreationEvent event) {{
"#);
    for entity in entities {
        let field = java_field_name(&entity.registry_name, "ENTITY");
        let health = entity.health.clamp(1.0, 2048.0);
        let speed = entity.movement_speed.clamp(0.0, 10.0);
        let attack = entity.attack_damage.clamp(0.0, 2048.0);
        let follow = entity.follow_range.clamp(0.0, 2048.0);
        let armor = entity.armor.clamp(0.0, 2048.0);
        body.push_str(&format!(
            r#"        event.put(ModEntities.{field}.get(), Mob.createMobAttributes()
                .add(Attributes.MAX_HEALTH, {health}D)
                .add(Attributes.MOVEMENT_SPEED, {speed}D)
                .add(Attributes.ATTACK_DAMAGE, {attack}D)
                .add(Attributes.FOLLOW_RANGE, {follow}D)
                .add(Attributes.ARMOR, {armor}D)
{flying}                .build());
"#, flying = if entity.flying_mob { format!("                .add(Attributes.FLYING_SPEED, {}D)\n", speed.max(0.4)) } else { String::new() }));
    }
    body.push_str("    }\n}\n");
    body
}

pub(super) fn generate_entity_renderers_java(
    package: &str,
    mod_id: &str,
    resources_root: &Path,
    entities: &[EntityMetadata],
    projectiles: &[ProjectileRecord],
    models: &[NativeEntityModelSource],
    projectile_models: &[NativeProjectileModelSource],
    raw_cube_pickups: &[NativeRawCubePickupPlan],
    renderer_registrations: &[crate::discovery::mod_graph::RendererRegistration],
) -> String {
    let mut body = format!(r#"package {package}.client;

import {package}.NeoForgeMod;
import {package}.entity.*;
import {package}.registry.ModEntities;
"#);
    if !models.is_empty() || !projectile_models.is_empty() {
        body.push_str(&format!("import {package}.client.model.*;\n"));
    }
    body.push_str(r#"import com.mojang.blaze3d.vertex.PoseStack;
import net.minecraft.client.model.HumanoidModel;
import net.minecraft.client.model.geom.ModelLayerLocation;
import net.minecraft.client.model.geom.builders.CubeDeformation;
import net.minecraft.client.model.geom.builders.LayerDefinition;
import net.minecraft.client.renderer.entity.MobRenderer;
import net.minecraft.client.renderer.entity.ThrownItemRenderer;
import net.minecraft.client.renderer.entity.ArrowRenderer;
import net.minecraft.resources.ResourceLocation;
import net.neoforged.api.distmarker.Dist;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.client.event.EntityRenderersEvent;

@EventBusSubscriber(modid = NeoForgeMod.MOD_ID, bus = EventBusSubscriber.Bus.MOD, value = Dist.CLIENT)
public final class ModEntityRenderers {
    private ModEntityRenderers() {}

    // Legacy ModelBiped textures are 64x32; the vanilla player layer expects a 64x64 skin
    // and would sample empty space for the left limbs. Fallback humanoids bake one
    // of these layers, picked from the texture's real height.
    public static final ModelLayerLocation LEGACY_BIPED_64X32 = new ModelLayerLocation(ResourceLocation.fromNamespaceAndPath(NeoForgeMod.MOD_ID, "legacy_biped_64x32"), "main");
    public static final ModelLayerLocation LEGACY_BIPED_64X64 = new ModelLayerLocation(ResourceLocation.fromNamespaceAndPath(NeoForgeMod.MOD_ID, "legacy_biped_64x64"), "main");

    @SubscribeEvent
    public static void registerLayerDefinitions(EntityRenderersEvent.RegisterLayerDefinitions event) {
        event.registerLayerDefinition(LEGACY_BIPED_64X32, () -> LayerDefinition.create(HumanoidModel.createMesh(CubeDeformation.NONE, 0.0F), 64, 32));
        event.registerLayerDefinition(LEGACY_BIPED_64X64, () -> LayerDefinition.create(HumanoidModel.createMesh(CubeDeformation.NONE, 0.0F), 64, 64));
"#);
    for model in models {
        body.push_str(&format!(
            "        event.registerLayerDefinition({class_name}.LAYER_LOCATION, {class_name}::createBodyLayer);\n",
            class_name = model.plan.generated_class
        ));
    }
    for model in projectile_models {
        body.push_str(&format!(
            "        event.registerLayerDefinition({class_name}.LAYER_LOCATION, {class_name}::createBodyLayer);\n",
            class_name = model.generated_class
        ));
    }
    body.push_str("    }\n\n    @SubscribeEvent\n    public static void register(EntityRenderersEvent.RegisterRenderers event) {\n");
    for entity in entities {
        let field = java_field_name(&entity.registry_name, "ENTITY");
        let class_name = generated_entity_class(entity);
        let raw_pickup = raw_cube_pickups.iter()
            .find(|pickup| pickup.entity_registry_name == normalized_id(&entity.registry_name));
        let texture_path = entity_texture_from_hint(resources_root, mod_id, entity)
            .or_else(|| find_entity_texture(resources_root, mod_id, entity));
        // Never borrow the zombie/player skin for an unrelated custom entity.
        // A dedicated checker texture makes missing source skins obvious.
        let texture = texture_path.as_ref()
            .map(|path| format!("ResourceLocation.fromNamespaceAndPath(\"{mod_id}\", \"{path}\")"))
            .unwrap_or_else(|| format!("ResourceLocation.fromNamespaceAndPath(\"{mod_id}\", \"textures/entity/missing.png\")"));
        // `getTexture()` skins: resolve every candidate and pick one per entity (stable by UUID).
        let variant_paths: Vec<String> = if texture_path.is_none() {
            let root = resources_root.join("assets").join(mod_id);
            entity.behavior.texture_variants.iter().filter_map(|raw| {
                let raw = raw.replace('\\', "/");
                let name = raw.rsplit('/').next().unwrap_or(&raw).to_owned();
                let source = find_case_insensitive_file(&root, &name)
                    .or_else(|| find_case_insensitive_file(&root.join("textures/entity"), &name))?;
                stage_loose_entity_texture(&root, &source)
            }).collect::<BTreeSet<_>>().into_iter().collect()
        } else { Vec::new() };
        let texture = if let (None, Some(first)) = (texture_path.as_ref(), variant_paths.first()) {
            format!("ResourceLocation.fromNamespaceAndPath(\"{mod_id}\", \"{first}\")")
        } else { texture };
        let texture_return = if raw_pickup.is_none() && variant_paths.len() > 1 {
            let list = variant_paths.iter().map(|p| format!("\"{p}\"")).collect::<Vec<_>>().join(", ");
            format!("ResourceLocation.fromNamespaceAndPath(\"{mod_id}\", new String[]{{{list}}}[Math.floorMod(entity.getUUID().hashCode(), {})])", variant_paths.len())
        } else if let Some(pickup) = raw_pickup {
            let default_path = pickup.texture_paths.values().next()
                .cloned().unwrap_or_else(|| "textures/stone/cube_duality.png".to_owned());
            let mut arms = String::new();
            for item_id in &pickup.item_ids {
                let path = pickup.texture_paths.get(item_id).unwrap_or(&default_path);
                arms.push_str(&format!(
                    "                    case \"{item_id}\" -> ResourceLocation.fromNamespaceAndPath(\"{mod_id}\", \"{path}\");\n"
                ));
            }
            format!(
                "switch (entity.getRawCubeItemId()) {{\n{arms}                    default -> ResourceLocation.fromNamespaceAndPath(\"{mod_id}\", \"{default_path}\");\n                }}"
            )
        } else {
            texture.clone()
        };
        let render_scale = raw_pickup.map(|pickup| pickup.visual_scale)
            .or(entity.behavior.render_scale)
            .filter(|scale| scale.is_finite() && *scale > 0.0)
            .unwrap_or(1.0)
            .clamp(0.01, 8.0);
        let scale_override = if (render_scale - 1.0).abs() > 1e-6 {
            format!(
                r#"
            @Override
            protected void scale({class_name} entity, PoseStack poseStack, float partialTickTime) {{
                poseStack.scale({render_scale}F, {render_scale}F, {render_scale}F);
            }}
"#)
        } else {
            String::new()
        };
        let biped_layer = match texture_path.as_ref() {
            None => "LEGACY_BIPED_64X64",
            Some(path) => match png_dimensions(&resources_root.join("assets").join(mod_id).join(path)) {
                Some((width, height)) if height >= width => "LEGACY_BIPED_64X64",
                _ => "LEGACY_BIPED_64X32",
            },
        };
        let mutation_texture_refs = models.iter()
            .find(|model| model.plan.entity_registry_name == normalized_id(&entity.registry_name))
            .map(|model| &model.mutation_texture_refs)
            .filter(|references| !references.is_empty())
            .or_else(|| renderer_registrations.iter()
                .find(|registration| {
                    compact(&registration.entity_class) == compact(&entity.class_name)
                        && !registration.mutation_texture_refs.is_empty()
                })
                .map(|registration| &registration.mutation_texture_refs));
        let texture_return = if let Some(references) = mutation_texture_refs {
            let mut cases = String::new();
            for (stage, raw_path) in references {
                let raw_path = raw_path.split_once(':').map(|(_, path)| path).unwrap_or(raw_path);
                let raw_path = raw_path.trim_start_matches('/');
                let path = if raw_path.starts_with("textures/") {
                    raw_path.to_owned()
                } else {
                    format!("textures/entity/{raw_path}")
                };
                cases.push_str(&format!(
                    "                    case {stage} -> ResourceLocation.fromNamespaceAndPath(\"{mod_id}\", \"{path}\");\n"
                ));
            }
            format!("switch (entity.getLegacyMutation()) {{\n{cases}                    default -> {texture_return};\n                }}")
        } else {
            texture_return
        };
        if compact(&entity.class_name).contains("multiverseghost") {
            body.push_str(&format!(r#"        event.registerEntityRenderer(ModEntities.{field}.get(), context -> {{
            net.minecraft.client.model.PlayerModel<{class_name}> ghostModel =
                new net.minecraft.client.model.PlayerModel<>(context.bakeLayer(net.minecraft.client.model.geom.ModelLayers.PLAYER), false) {{
                    @Override
                    public void renderToBuffer(com.mojang.blaze3d.vertex.PoseStack poseStack,
                            com.mojang.blaze3d.vertex.VertexConsumer buffer, int packedLight,
                            int packedOverlay, int color) {{
                        super.renderToBuffer(poseStack, buffer, packedLight, packedOverlay, 0x80FFFFFF);
                    }}
                    @Override
                    public void setupAnim({class_name} entity, float limbSwing, float limbSwingAmount,
                            float ageInTicks, float netHeadYaw, float headPitch) {{
                        super.setupAnim(entity, limbSwing, 0.0F, ageInTicks, netHeadYaw, headPitch);
                        switch (entity.getMultiversalPose()) {{
                            case 0 -> {{ this.rightArm.xRot = -1.1F; this.leftArm.xRot = -1.1F; }}
                            case 1 -> {{ this.rightArm.xRot = -2.3F; this.leftArm.xRot = -2.3F; }}
                            default -> {{ this.rightArm.xRot = -1.8F; this.leftArm.xRot = 0.35F; this.body.xRot = 0.12F; }}
                        }}
                    }}
                }};
            return new net.minecraft.client.renderer.entity.MobRenderer<{class_name}, net.minecraft.client.model.PlayerModel<{class_name}>>(context, ghostModel, 0.5F) {{
                {{
                    this.addLayer(new net.minecraft.client.renderer.entity.layers.ItemInHandLayer<>(
                        this, context.getItemInHandRenderer()
                    ));
                }}
                @Override
                public ResourceLocation getTextureLocation({class_name} entity) {{
                    try {{
                        java.util.UUID ownerId = java.util.UUID.fromString(entity.getMultiversalOwner());
                        var connection = net.minecraft.client.Minecraft.getInstance().getConnection();
                        var playerInfo = connection == null ? null : connection.getPlayerInfo(ownerId);
                        if (playerInfo != null) return playerInfo.getSkin().texture();
                        return net.minecraft.client.resources.DefaultPlayerSkin.get(ownerId).texture();
                    }} catch (IllegalArgumentException ignored) {{
                        return net.minecraft.client.resources.DefaultPlayerSkin.get(entity.getUUID()).texture();
                    }}
                }}
                @Override
                protected net.minecraft.client.renderer.RenderType getRenderType({class_name} entity,
                        boolean bodyVisible, boolean translucent, boolean glowing) {{
                    return net.minecraft.client.renderer.RenderType.entityTranslucent(this.getTextureLocation(entity));
                }}
            }};
        }});
"#, field = field, class_name = class_name));
            continue;
        }
        if let Some(model) = models.iter().find(|model| model.plan.entity_registry_name == normalized_id(&entity.registry_name)) {
            body.push_str(&format!(
                r#"        event.registerEntityRenderer(ModEntities.{field}.get(), context -> new MobRenderer<{class_name}, {model_class}<{class_name}>>(context, new {model_class}<>(context.bakeLayer({model_class}.LAYER_LOCATION)), {shadow}F) {{
            @Override
            public ResourceLocation getTextureLocation({class_name} entity) {{
                return {texture_return};
            }}
{scale_override}        }});
"#,
                model_class = model.plan.generated_class,
                shadow = model.shadow_size.clamp(0.0, 8.0),
                texture_return = texture_return,
            ));
        } else if let Some((vanilla_class, layer)) = match entity.behavior.vanilla_model.as_deref() {
            Some("ModelCow") => Some(("CowModel", "ModelLayers.COW")),
            Some("ModelPig") => Some(("PigModel", "ModelLayers.PIG")),
            Some("ModelChicken") => Some(("ChickenModel", "ModelLayers.CHICKEN")),
            Some("ModelCreeper") => Some(("CreeperModel", "ModelLayers.CREEPER")),
            Some("ModelSpider") => Some(("SpiderModel", "ModelLayers.SPIDER")),
            Some("ModelSlime") => Some(("SlimeModel", "ModelLayers.SLIME")),
            Some("ModelWitch") => Some(("WitchModel", "ModelLayers.WITCH")),
            Some("ModelBlaze") => Some(("BlazeModel", "ModelLayers.BLAZE")),
            Some("ModelGhast") => Some(("GhastModel", "ModelLayers.GHAST")),
            _ => None,
        } {
            body.push_str(&format!(
                r#"        event.registerEntityRenderer(ModEntities.{field}.get(), context -> new MobRenderer<{class_name}, net.minecraft.client.model.{vanilla_class}<{class_name}>>(context, new net.minecraft.client.model.{vanilla_class}<>(context.bakeLayer(net.minecraft.client.model.geom.{layer})), 0.5F) {{
            @Override
            public ResourceLocation getTextureLocation({class_name} entity) {{
                return {texture_return};
            }}
{scale_override}        }});
"#
            ));
        } else {
            body.push_str(&format!(
                r#"        event.registerEntityRenderer(ModEntities.{field}.get(), context -> new MobRenderer<{class_name}, HumanoidModel<{class_name}>>(context, new HumanoidModel<>(context.bakeLayer({biped_layer})), 0.5F) {{
            @Override
            public ResourceLocation getTextureLocation({class_name} entity) {{
                return {texture_return};
            }}
{scale_override}        }});
"#
            ));
        }
    }
    for projectile in projectiles {
        let field = projectile_entity_field(projectile);
        let class_name = generated_projectile_class(projectile);
        if let Some(model) = projectile_models.iter()
            .find(|model| model.registry_name == projectile.id) {
            let energy_burst_axis_fix = if compact(&projectile.class_name).contains("energyburst") {
                "                poseStack.mulPose(com.mojang.math.Axis.XP.rotationDegrees(90.0F));\n"
            } else {
                ""
            };
            body.push_str(&format!(
                r#"        event.registerEntityRenderer(ModEntities.{field}.get(), context -> new net.minecraft.client.renderer.entity.EntityRenderer<{class_name}>(context) {{
            private final {model_class}<{class_name}> model = new {model_class}<>(context.bakeLayer({model_class}.LAYER_LOCATION));
            private final ResourceLocation texture = ResourceLocation.fromNamespaceAndPath("{mod_id}", "{texture_path}");

            @Override
            public void render({class_name} entity, float entityYaw, float partialTicks, PoseStack poseStack, net.minecraft.client.renderer.MultiBufferSource bufferSource, int packedLight) {{
                poseStack.pushPose();
                poseStack.mulPose(com.mojang.math.Axis.YP.rotationDegrees(net.minecraft.util.Mth.rotLerp(partialTicks, entity.yRotO, entity.getYRot()) - 90.0F));
                poseStack.mulPose(com.mojang.math.Axis.ZP.rotationDegrees(net.minecraft.util.Mth.lerp(partialTicks, entity.xRotO, entity.getXRot())));
{energy_burst_axis_fix}                this.model.setupAnim(entity, 0.0F, 0.0F, entity.tickCount + partialTicks, 0.0F, 0.0F);
                this.model.renderToBuffer(poseStack, bufferSource.getBuffer(this.model.renderType(this.texture)), packedLight, net.minecraft.client.renderer.texture.OverlayTexture.NO_OVERLAY, -1);
                poseStack.popPose();
                super.render(entity, entityYaw, partialTicks, poseStack, bufferSource, packedLight);
            }}

            @Override
            public ResourceLocation getTextureLocation({class_name} entity) {{
                return this.texture;
            }}
        }});
"#,
                model_class = model.generated_class,
                texture_path = model.texture_path,
                energy_burst_axis_fix = energy_burst_axis_fix,
            ));
        } else if projectile.is_arrow {
            body.push_str(&format!(
                r#"        event.registerEntityRenderer(ModEntities.{field}.get(), context -> new ArrowRenderer<{class_name}>(context) {{
            @Override
            public ResourceLocation getTextureLocation({class_name} entity) {{
                return ResourceLocation.withDefaultNamespace("textures/entity/projectiles/arrow.png");
            }}
        }});
"#
            ));
        } else {
            body.push_str(&format!(
                "        event.registerEntityRenderer(ModEntities.{field}.get(), ThrownItemRenderer<{class_name}>::new);\n"
            ));
        }
    }
    body.push_str("    }\n}\n");
    body
}
