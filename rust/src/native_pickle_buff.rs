//! Source-driven recovery for legacy entities that gain per-stack combat buffs.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::bytecode::{decode_instructions, ClassFile, ConstantValue};
use crate::native_combat::NativeHeldItemReductionInput;

#[derive(Debug, Clone, serde::Serialize, PartialEq)]
pub struct NativePickleManBuffRule {
    pub registry_name: String,
    pub target_entity_registry_name: String,
    pub target_class_name: String,
    pub range: f32,
    pub cooldown_ticks: u32,
    pub stacks_tag: String,
    pub true_damage_per_stack: f32,
    pub scale_per_stack: f32,
    pub lives_per_stack: u32,
    pub sound_registry_name: Option<String>,
    pub sound_category: String,
    pub sound_volume: f32,
    pub sound_pitch_base: f32,
    pub sound_pitch_random_range: f32,
    pub attack_max_health_divisor: u32,
    pub attack_sound_registry_name: Option<String>,
    pub attack_sound_category: String,
    pub attack_sound_volume: f32,
    pub attack_sound_pitch_base: f32,
    pub attack_sound_pitch_random_range: f32,
    pub attack_particle_registry_name: Option<String>,
}

fn member_reference(
    class: &ClassFile,
    instruction: &crate::bytecode::Instruction,
) -> Option<(String, String, String)> {
    if !matches!(instruction.opcode, 0xb2 | 0xb3 | 0xb6 | 0xb7 | 0xb8 | 0xb9)
        || instruction.operands.len() < 2
    {
        return None;
    }
    let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
    class.member_reference(index)
}

fn integer_constant(class: &ClassFile, instruction: &crate::bytecode::Instruction) -> Option<i32> {
    match instruction.opcode {
        0x02 => Some(-1),
        0x03..=0x08 => Some((instruction.opcode - 0x03) as i32),
        0x10 => instruction.operands.first().map(|value| *value as i8 as i32),
        0x11 if instruction.operands.len() >= 2 =>
            Some(i16::from_be_bytes([instruction.operands[0], instruction.operands[1]]) as i32),
        0x12 => match class.constant(*instruction.operands.first()? as u16)? {
            ConstantValue::Integer(value) => Some(value),
            _ => None,
        },
        0x13 if instruction.operands.len() >= 2 => {
            let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            match class.constant(index)? {
                ConstantValue::Integer(value) => Some(value),
                _ => None,
            }
        }
        _ => None,
    }
}

fn float_constant(class: &ClassFile, instruction: &crate::bytecode::Instruction) -> Option<f32> {
    match instruction.opcode {
        0x0b => Some(0.0),
        0x0c => Some(1.0),
        0x0d => Some(2.0),
        0x12 => match class.constant(*instruction.operands.first()? as u16)? {
            ConstantValue::Float(value) => Some(value),
            _ => None,
        },
        0x13 if instruction.operands.len() >= 2 => {
            let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
            match class.constant(index)? {
                ConstantValue::Float(value) => Some(value),
                _ => None,
            }
        }
        _ => None,
    }
}
fn float_argument_constant(
    class: &ClassFile,
    instructions: &[crate::bytecode::Instruction],
    index: usize,
) -> Option<f32> {
    let instruction = instructions.get(index)?;
    if let Some(value) = float_constant(class, instruction) { return Some(value); }
    // javac may widen an integer literal for a float parameter using iconst + i2f.
    if instruction.opcode == 0x86 {
        return index.checked_sub(1)
            .and_then(|previous| instructions.get(previous))
            .and_then(|previous| integer_constant(class, previous))
            .map(|value| value as f32);
    }
    None
}


fn loaded_class_name(class: &ClassFile, instructions: &[crate::bytecode::Instruction]) -> Option<String> {
    instructions.iter().rev().take(8).find_map(|instruction| {
        let index = match instruction.opcode {
            0x12 => *instruction.operands.first()? as u16,
            0x13 if instruction.operands.len() >= 2 =>
                u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]),
            _ => return None,
        };
        class.class_name(index).map(str::to_owned)
    })
}

fn loaded_string(class: &ClassFile, instruction: &crate::bytecode::Instruction) -> Option<String> {
    let index = match instruction.opcode {
        0x12 => *instruction.operands.first()? as u16,
        0x13 if instruction.operands.len() >= 2 =>
            u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]),
        _ => return None,
    };
    class.string_constant(index).map(str::to_owned)
}

fn simple_class_name(value: &str) -> &str {
    value.rsplit(|ch| ch == '/' || ch == '.').next().unwrap_or(value)
}

fn sound_registry_name(
    class_files: &BTreeMap<String, PathBuf>,
    owner: &str,
    field: &str,
) -> Option<String> {
    let path = class_files.get(simple_class_name(owner))?;
    let bytes = fs::read(path).ok()?;
    let class = ClassFile::parse(&bytes).ok()?;
    let method = class.methods.iter().find(|method| method.name == "<clinit>")?;
    let code = method.code.as_ref()?;
    let instructions = decode_instructions(&code.code).ok()?;
    let mut last_string = None;
    for instruction in &instructions {
        let value = match instruction.opcode {
            0x12 => instruction.operands.first()
                .and_then(|index| class.string_constant(*index as u16))
                .map(str::to_owned),
            0x13 if instruction.operands.len() >= 2 => {
                let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                class.string_constant(index).map(str::to_owned)
            }
            _ => None,
        };
        if let Some(value) = value {
            last_string = Some(value);
        } else if instruction.opcode == 0xb3 {
            let Some((field_owner, field_name, descriptor)) = member_reference(&class, instruction) else {
                continue;
            };
            if simple_class_name(&field_owner) == simple_class_name(owner)
                && field_name == field
                && descriptor.contains("SoundEvent")
            {
                if let Some(value) = last_string.take() {
                    let value = value.trim().trim_matches('/').to_owned();
                    if !value.is_empty() { return Some(value); }
                }
            }
        }
    }
    None
}

/// Recover the immediate sound played by an item-use hook. This is independent of
/// any effect or damage rule and follows the static SoundEvent and SoundCategory
/// references in the compiled method.
fn sound_profile(
    class: &ClassFile,
    method_name: &str,
    class_files: &BTreeMap<String, PathBuf>,
) -> (Option<String>, String, f32, f32, f32) {
    let Some(method) = class.methods.iter().find(|method| method.name == method_name) else {
        return (None, "PLAYERS".to_owned(), 1.0, 1.0, 0.0);
    };
    let Some(code) = method.code.as_ref() else {
        return (None, "PLAYERS".to_owned(), 1.0, 1.0, 0.0);
    };
    let Ok(instructions) = decode_instructions(&code.code) else {
        return (None, "PLAYERS".to_owned(), 1.0, 1.0, 0.0);
    };
    let Some(call_index) = instructions.iter().position(|instruction| {
        member_reference(class, instruction).is_some_and(|(_, name, descriptor)| {
            matches!(name.as_str(), "func_184133_a" | "playSound")
                && descriptor.contains("SoundEvent")
        })
    }) else {
        return (None, "PLAYERS".to_owned(), 1.0, 1.0, 0.0);
    };
    let sound_field = instructions[..call_index].iter().rev().find_map(|instruction| {
        if instruction.opcode != 0xb2 { return None; }
        let (owner, field, descriptor) = member_reference(class, instruction)?;
        descriptor.contains("SoundEvent").then_some((owner, field))
    });
    let Some((owner, field)) = sound_field else {
        return (None, "PLAYERS".to_owned(), 1.0, 1.0, 0.0);
    };
    let sound = sound_registry_name(class_files, &owner, &field)
        .unwrap_or_else(|| field.to_ascii_lowercase());
    let category = instructions[..call_index].iter().rev().find_map(|instruction| {
        if instruction.opcode != 0xb2 { return None; }
        let (owner, field, descriptor) = member_reference(class, instruction)?;
        (descriptor.contains("SoundCategory") && simple_class_name(&owner) == "SoundCategory")
            .then_some(field)
    }).unwrap_or_else(|| "PLAYERS".to_owned());

    let random_index = instructions[..call_index].iter().rposition(|instruction| {
        member_reference(class, instruction).is_some_and(|(_, name, _)| name == "nextFloat")
    });
    let constants = instructions[..call_index].iter().enumerate().filter_map(|(index, _)| {
        float_argument_constant(class, &instructions, index).map(|value| (index, value))
    }).collect::<Vec<_>>();
    let (volume, pitch, pitch_range) = if let Some(random_index) = random_index {
        let random_tail = &instructions[random_index + 1..call_index];
        let tail_multiplier = random_tail.iter()
            .position(|instruction| instruction.opcode == 0x6a);
        let constants_before_random = constants.iter()
            .filter(|(index, _)| *index < random_index)
            .map(|(_, value)| *value)
            .collect::<Vec<_>>();
        // Legacy callers compile randomized pitch in two forms:
        //   random.nextFloat() * range + pitch
        //   range * random.nextFloat() + pitch
        // Only the first form loads its multiplier after nextFloat().
        let tail_multiplier_value = tail_multiplier.and_then(|multiply_index| {
            random_tail[..multiply_index].iter().rev()
                .find_map(|instruction| float_constant(class, instruction))
        });
        let range_before_random = tail_multiplier_value.is_none()
            && random_tail.iter().any(|instruction| instruction.opcode == 0x62)
            && constants_before_random.len() >= 3;
        let count = constants_before_random.len();
        let (volume, pitch) = if range_before_random {
            (constants_before_random[count - 3], constants_before_random[count - 2])
        } else {
            (
                count.checked_sub(2).map(|index| constants_before_random[index]).unwrap_or(1.0),
                count.checked_sub(1).map(|index| constants_before_random[index]).unwrap_or(1.0),
            )
        };
        let pitch_range = if let Some(value) = tail_multiplier_value {
            value
        } else if range_before_random {
            *constants_before_random.last().unwrap_or(&1.0)
        } else if random_tail.iter().any(|instruction| instruction.opcode == 0x62) {
            1.0
        } else {
            0.0
        };
        (volume, pitch, pitch_range)
    } else {
        (
            constants.get(constants.len().saturating_sub(2)).map(|(_, value)| *value).unwrap_or(1.0),
            constants.last().map(|(_, value)| *value).unwrap_or(1.0),
            0.0,
        )
    };
    (Some(sound), category, volume, pitch, pitch_range)
}

/// Recover a compiled item-to-entity buff from its typed ray trace and target mutators.
pub fn discover_compiled_pickle_man_buffs(
    items: &[NativeHeldItemReductionInput],
    class_files: &BTreeMap<String, PathBuf>,
    entity_registry_names: &BTreeMap<String, String>,
) -> Vec<NativePickleManBuffRule> {
    let mut recovered = Vec::new();
    for item in items {
        let item_class = simple_class_name(&item.class_name);
        let Some(item_path) = class_files.get(item_class) else { continue; };
        let Ok(item_bytes) = fs::read(item_path) else { continue; };
        let Ok(item_class_file) = ClassFile::parse(&item_bytes) else { continue; };
        let Some(use_method) = item_class_file.methods.iter()
            .find(|method| matches!(method.name.as_str(), "func_77659_a" | "use"))
        else { continue; };
        let Some(code) = use_method.code.as_ref() else { continue; };
        let Ok(instructions) = decode_instructions(&code.code) else { continue; };

        let trace_index = instructions.iter().position(|instruction| {
            member_reference(&item_class_file, instruction).is_some_and(|(_, name, descriptor)| {
                name == "entityTrace" && descriptor.contains("Ljava/lang/Class;") && descriptor.contains('I')
            })
        });
        let Some(trace_index) = trace_index else { continue; };
        let Some(target_class) = loaded_class_name(&item_class_file, &instructions[..trace_index]) else {
            continue;
        };
        let target_simple = simple_class_name(&target_class);
        let Some(target_registry_name) = entity_registry_names.get(target_simple) else { continue; };
        let Some(target_path) = class_files.get(target_simple) else { continue; };
        let Ok(target_bytes) = fs::read(target_path) else { continue; };
        let Ok(target_class_file) = ClassFile::parse(&target_bytes) else { continue; };

        let target_has_mutators = [
            ("addTrueDamageToAttacks", "(F)V"),
            ("setMyScale", "(F)V"),
            ("addExtraLives", "(I)V"),
        ].iter().all(|(name, descriptor)| target_class_file.methods.iter()
            .any(|method| method.name == *name && method.descriptor == *descriptor));
        if !target_has_mutators { continue; }

        let calls = instructions.iter().enumerate().filter_map(|(index, instruction)| {
            member_reference(&item_class_file, instruction).map(|(_, name, descriptor)| (index, name, descriptor))
        }).collect::<Vec<_>>();

        let stacks_tag = calls.iter().find_map(|(index, name, descriptor)| {
            if name.as_str() != "func_74762_e" && name.as_str() != "getInt" { return None; }
            if !descriptor.contains("Ljava/lang/String;") { return None; }
            index.checked_sub(1)
                .and_then(|previous| instructions.get(previous))
                .and_then(|instruction| loaded_string(&item_class_file, instruction))
        });
        let Some(stacks_tag) = stacks_tag else { continue; };

        let range = instructions[..trace_index].iter().rev().take(8)
            .find_map(|instruction| integer_constant(&item_class_file, instruction))
            .filter(|value| (1..=200).contains(value));
        let Some(range) = range else { continue; };

        let call_float = |method_name: &str| -> Option<f32> {
            let index = calls.iter().find(|(_, name, _)| name.as_str() == method_name)?.0;
            instructions[..index].iter().rev().take(10)
                .find_map(|instruction| float_constant(&item_class_file, instruction))
                .filter(|value| value.is_finite() && *value > 0.0 && *value <= 1.0)
        };
        let Some(true_damage_per_stack) = call_float("addTrueDamageToAttacks") else { continue; };
        let Some(scale_per_stack) = call_float("setMyScale") else { continue; };
        if !calls.iter().any(|(_, name, descriptor)| name.as_str() == "addExtraLives" && descriptor.as_str() == "(I)V") {
            continue;
        }

        let cooldown_millis = item_class_file.methods.iter()
            .find(|method| method.name == "getCooldown" && method.descriptor == "()I")
            .and_then(|method| method.code.as_ref())
            .and_then(|code| decode_instructions(&code.code).ok())
            .and_then(|instructions| instructions.iter().rev()
                .find_map(|instruction| integer_constant(&item_class_file, instruction)))
            .filter(|value| (50..=3_600_000).contains(value));
        let Some(cooldown_millis) = cooldown_millis else { continue; };

        let (sound_registry_name, sound_category, sound_volume, sound_pitch_base, sound_pitch_random_range) =
            sound_profile(&item_class_file, &use_method.name, class_files);

        let attack_method = target_class_file.methods.iter().find(|method| {
            matches!(method.name.as_str(), "func_70652_k" | "doHurtTarget")
        });
        let mut attack_max_health_divisor = 0;
        let mut attack_sound_registry_name = None;
        let mut attack_sound_category = "HOSTILE".to_owned();
        let mut attack_sound_volume = 1.0;
        let mut attack_sound_pitch_base = 1.0;
        let mut attack_sound_pitch_random_range = 0.0;
        let mut attack_particle_registry_name = None;
        if let Some(method) = attack_method {
            if let Some(code) = method.code.as_ref() {
                if let Ok(attack_instructions) = decode_instructions(&code.code) {
                    for (index, instruction) in attack_instructions.iter().enumerate() {
                        if member_reference(&target_class_file, instruction)
                            .is_some_and(|(_, name, descriptor)| {
                                name == "dealMaxHealth" && descriptor.contains("I")
                            })
                        {
                            attack_max_health_divisor = attack_instructions[..index].iter().rev()
                                .take(8).find_map(|candidate| integer_constant(&target_class_file, candidate))
                                .and_then(|value| u32::try_from(value).ok())
                                .filter(|value| *value > 0 && *value <= 100)
                                .unwrap_or(0);
                            break;
                        }
                    }
                    let has_world_particle_call = attack_instructions.iter().any(|instruction| {
                        member_reference(&target_class_file, instruction)
                            .is_some_and(|(_, name, _)| name == "func_175739_a" || name == "sendParticles")
                    });
                    if has_world_particle_call {
                        attack_particle_registry_name = attack_instructions.iter().find_map(|instruction| {
                            if instruction.opcode != 0xb2 { return None; }
                            let (owner, field, descriptor) = member_reference(&target_class_file, instruction)?;
                            (descriptor.contains("EnumParticleTypes") || descriptor.contains("ParticleType"))
                                .then_some(field.to_ascii_lowercase())
                        }).filter(|field| field == "sweep_attack");
                    }
                }
            }
            let profile = sound_profile(&target_class_file, &method.name, class_files);
            attack_sound_registry_name = profile.0;
            attack_sound_category = profile.1;
            attack_sound_volume = profile.2;
            attack_sound_pitch_base = profile.3;
            attack_sound_pitch_random_range = profile.4;
        }
        if attack_max_health_divisor == 0 { continue; }

        recovered.push(NativePickleManBuffRule {
            registry_name: item.registry_name.rsplit(':').next().unwrap_or(&item.registry_name).to_owned(),
            target_entity_registry_name: target_registry_name.rsplit(':').next()
                .unwrap_or(target_registry_name).to_owned(),
            target_class_name: target_simple.to_owned(),
            range: range as f32,
            cooldown_ticks: ((cooldown_millis + 49) / 50) as u32,
            stacks_tag,
            true_damage_per_stack,
            scale_per_stack,
            lives_per_stack: 1,
            sound_registry_name,
            sound_category,
            sound_volume,
            sound_pitch_base,
            sound_pitch_random_range,
            attack_max_health_divisor,
            attack_sound_registry_name,
            attack_sound_category,
            attack_sound_volume,
            attack_sound_pitch_base,
            attack_sound_pitch_random_range,
            attack_particle_registry_name,
        });
    }
    recovered.sort_by(|left, right| left.registry_name.cmp(&right.registry_name));
    recovered.dedup_by(|left, right| left.registry_name == right.registry_name);
    recovered
}

fn java_string_literal(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\"")
        .replace('\n', "\\n").replace('\r', "\\r"))
}

fn java_float_literal(value: f32) -> String {
    let mut rendered = format!("{value:.6}");
    while rendered.contains('.') && rendered.ends_with('0') { rendered.pop(); }
    if rendered.ends_with('.') { rendered.push('0'); }
    format!("{rendered}F")
}

pub fn generate_pickle_man_buff_java(
    package: &str, mod_id: &str, rules: &[NativePickleManBuffRule]
) -> String {
    let entries = rules.iter().map(|rule| {
        let sound = rule.sound_registry_name.as_deref().map(|value| {
            let (namespace, path) = value.split_once(':')
                .unwrap_or((mod_id, value));
            format!("ResourceLocation.fromNamespaceAndPath({}, {})",
                java_string_literal(namespace), java_string_literal(path))
        }).unwrap_or_else(|| "null".to_owned());
        let attack_sound = rule.attack_sound_registry_name.as_deref().map(|value| {
            let (namespace, path) = value.split_once(':')
                .unwrap_or((mod_id, value));
            format!("ResourceLocation.fromNamespaceAndPath({}, {})",
                java_string_literal(namespace), java_string_literal(path))
        }).unwrap_or_else(|| "null".to_owned());
        let sweep_particles = rule.attack_particle_registry_name.as_deref()
            .is_some_and(|name| name.eq_ignore_ascii_case("sweep_attack"));
        format!(
            "        new Rule(ResourceLocation.fromNamespaceAndPath({}, {}), ResourceLocation.fromNamespaceAndPath({}, {}), {}D, {}, {}, {}, {}, {}, {}, SoundSource.{}, {}, {}, {}, {}, {}, SoundSource.{}, {}, {}, {}, {})",
            java_string_literal(mod_id), java_string_literal(&rule.registry_name),
            java_string_literal(mod_id), java_string_literal(&rule.target_entity_registry_name),
            rule.range, rule.cooldown_ticks, java_string_literal(&rule.stacks_tag),
            java_float_literal(rule.true_damage_per_stack), java_float_literal(rule.scale_per_stack),
            rule.lives_per_stack, sound, rule.sound_category, java_float_literal(rule.sound_volume),
            java_float_literal(rule.sound_pitch_base), java_float_literal(rule.sound_pitch_random_range),
            rule.attack_max_health_divisor, attack_sound, rule.attack_sound_category,
            java_float_literal(rule.attack_sound_volume),
            java_float_literal(rule.attack_sound_pitch_base),
            java_float_literal(rule.attack_sound_pitch_random_range),
            sweep_particles
        )
    }).collect::<Vec<_>>().join(",\n");

    format!(r#"package {package}.combat;

import java.util.List;
import java.util.Optional;
import net.minecraft.core.component.DataComponents;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.core.particles.ParticleTypes;
import net.minecraft.sounds.SoundSource;
import net.minecraft.world.InteractionResult;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.ai.attributes.AttributeInstance;
import net.minecraft.world.entity.ai.attributes.Attributes;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.component.CustomData;
import net.minecraft.world.level.ClipContext;
import net.minecraft.world.phys.AABB;
import net.minecraft.world.phys.BlockHitResult;
import net.minecraft.world.phys.HitResult;
import net.minecraft.world.phys.Vec3;
import {package}.NeoForgeMod;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.event.entity.living.LivingDamageEvent;
import net.neoforged.neoforge.event.entity.player.PlayerInteractEvent;

/** Recreates a compiled item-use buff for a traced living entity. */
@EventBusSubscriber(modid = NeoForgeMod.MOD_ID, bus = EventBusSubscriber.Bus.GAME)
public final class PickleManBuffAbility {{
    private static final List<Rule> RULES = List.of(
{entries}
    );
    private record Rule(ResourceLocation item, ResourceLocation target, double range,
        int cooldownTicks, String stacksTag, float trueDamagePerStack,
        float scalePerStack, int livesPerStack, ResourceLocation sound,
        SoundSource soundCategory, float soundVolume, float soundPitchBase,
        float soundPitchRandomRange, int attackMaxHealthDivisor,
        ResourceLocation attackSound, SoundSource attackSoundCategory,
        float attackSoundVolume, float attackSoundPitchBase,
        float attackSoundPitchRandomRange, boolean sweepAttackParticles) {{}}

    private PickleManBuffAbility() {{}}

    @SubscribeEvent
    public static void onEntityInteractSpecific(PlayerInteractEvent.EntityInteractSpecific event) {{
        if (handle(event.getEntity(), event.getItemStack(), event.getTarget())) {{
            event.setCancellationResult(InteractionResult.SUCCESS);
            event.setCanceled(true);
        }}
    }}

    @SubscribeEvent
    public static void onEntityInteract(PlayerInteractEvent.EntityInteract event) {{
        if (handle(event.getEntity(), event.getItemStack(), event.getTarget())) {{
            event.setCancellationResult(InteractionResult.SUCCESS);
            event.setCanceled(true);
        }}
    }}

    @SubscribeEvent
    public static void onRightClickItem(PlayerInteractEvent.RightClickItem event) {{
        if (handle(event.getEntity(), event.getItemStack(), null)) {{
            event.setCancellationResult(InteractionResult.SUCCESS);
            event.setCanceled(true);
        }}
    }}

    private static Rule matchingRule(ItemStack stack) {{
        if (stack.isEmpty()) return null;
        ResourceLocation id = BuiltInRegistries.ITEM.getKey(stack.getItem());
        for (Rule rule : RULES) if (rule.item().equals(id)) return rule;
        return null;
    }}

    private static boolean isTarget(Entity entity, Rule rule) {{
        return rule.target().equals(BuiltInRegistries.ENTITY_TYPE.getKey(entity.getType()));
    }}

    private static LivingEntity traceTarget(Player player, Rule rule) {{
        Vec3 start = player.getEyePosition();
        Vec3 look = player.getLookAngle();
        Vec3 end = start.add(look.scale(rule.range()));
        AABB search = player.getBoundingBox().expandTowards(look.scale(rule.range())).inflate(1.0D);
        BlockHitResult obstruction = player.level().clip(new ClipContext(
            start, end, ClipContext.Block.COLLIDER, ClipContext.Fluid.NONE, player
        ));
        double nearestDistance = obstruction.getType() == HitResult.Type.MISS
            ? rule.range() * rule.range() : start.distanceToSqr(obstruction.getLocation());
        LivingEntity nearest = null;
        for (LivingEntity candidate : player.level().getEntitiesOfClass(
            LivingEntity.class, search, entity -> !entity.isRemoved() && isTarget(entity, rule)
        )) {{
            Optional<Vec3> intersection = candidate.getBoundingBox().inflate(0.25D).clip(start, end);
            if (intersection.isEmpty()) continue;
            double distance = start.distanceToSqr(intersection.get());
            if (distance < nearestDistance) {{
                nearestDistance = distance;
                nearest = candidate;
            }}
        }}
        return nearest;
    }}

    private static boolean handle(Player player, ItemStack stack, Entity clicked) {{
        Rule rule = matchingRule(stack);
        if (rule == null) return false;
        if (player.level().isClientSide) return true;
        if (player.getCooldowns().isOnCooldown(stack.getItem())) return true;
        player.getCooldowns().addCooldown(stack.getItem(), rule.cooldownTicks());

        CompoundTag stackData = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
        int stacks = Math.max(0, stackData.getInt(rule.stacksTag()));
        if (stacks <= 0) return true;

        LivingEntity target = clicked instanceof LivingEntity living && isTarget(living, rule)
            ? living : traceTarget(player, rule);
        if (target == null) return true;

        CompoundTag targetData = target.getPersistentData();
        targetData.putFloat("modport_pickle_true_damage_bonus",
            targetData.getFloat("modport_pickle_true_damage_bonus")
                + rule.trueDamagePerStack() * stacks);
        targetData.putInt("modport_extra_lives",
            targetData.getInt("modport_extra_lives") + rule.livesPerStack() * stacks);
        AttributeInstance scale = target.getAttribute(Attributes.SCALE);
        if (scale != null) scale.setBaseValue(Math.max(
            scale.getBaseValue(), 1.0D + rule.scalePerStack() * stacks
        ));
        if (rule.sound() != null) {{
            BuiltInRegistries.SOUND_EVENT.getOptional(rule.sound()).ifPresent(sound ->
                player.level().playSound(null, player.blockPosition(), sound, rule.soundCategory(),
                    rule.soundVolume(), rule.soundPitchBase()
                        + player.getRandom().nextFloat() * rule.soundPitchRandomRange())
            );
        }}
        return true;
    }}

    @SubscribeEvent
    public static void onDirectAttack(LivingDamageEvent.Post event) {{
        if (event.getEntity().level().isClientSide) return;
        Entity source = event.getSource().getEntity();
        if (!(source instanceof LivingEntity attacker) || event.getSource().getDirectEntity() != attacker) return;
        ResourceLocation attackerType = BuiltInRegistries.ENTITY_TYPE.getKey(attacker.getType());
        for (Rule rule : RULES) {{
            if (!rule.target().equals(attackerType)) continue;
            LivingEntity target = event.getEntity();
            if (target == attacker || target.getMaxHealth() <= 0.0F) return;

            float bonus = attacker.getPersistentData().getFloat("modport_pickle_true_damage_bonus");
            if (bonus > 0.0F) {{
                CombatDamage.dealTrueDamage(null, target, target.getMaxHealth() * bonus);
            }}
            if (target.getHealth() > 0.0F) {{
                CombatDamage.dealMaxHealthDamage(null, target, rule.attackMaxHealthDivisor());
            }}

            if (rule.attackSound() != null) {{
                BuiltInRegistries.SOUND_EVENT.getOptional(rule.attackSound()).ifPresent(sound ->
                    attacker.level().playSound(null, attacker.blockPosition(), sound,
                        rule.attackSoundCategory(), rule.attackSoundVolume(),
                        rule.attackSoundPitchBase()
                            + attacker.getRandom().nextFloat() * rule.attackSoundPitchRandomRange())
                );
            }}
            if (rule.sweepAttackParticles() && attacker.level() instanceof ServerLevel level) {{
                level.sendParticles(ParticleTypes.SWEEP_ATTACK,
                    attacker.getX(), attacker.getY() + 1.5D, attacker.getZ(),
                    2, 0.5D, 0.15D, 0.5D, 0.15D);
            }}
            return;
        }}
    }}
}}
"#)
}

pub fn write_pickle_man_buff_java(
    output_root: &Path, package: &str, mod_id: &str, rules: &[NativePickleManBuffRule]
) -> anyhow::Result<Vec<String>> {
    if rules.is_empty() { return Ok(Vec::new()); }
    let relative = format!("src/main/java/{}/combat/PickleManBuffAbility.java", package.replace('.', "/"));
    let path = output_root.join(&relative);
    if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
    fs::write(path, generate_pickle_man_buff_java(package, mod_id, rules))?;
    Ok(vec![relative])
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn recovers_compiled_pickle_sabre_entity_buff_and_emits_runtime() {
        let directory = tempdir().unwrap();
        let item_path = directory.path().join("ItemPickleSabre.class");
        let target_path = directory.path().join("EntityPickleMan.class");
        fs::write(&item_path, include_bytes!("../tests/fixtures/lost-infinity-1.12.2/xol/lostinfinity/item/weapon/ItemPickleSabre.class")).unwrap();
        fs::write(&target_path, include_bytes!("../tests/fixtures/lost-infinity-1.12.2/xol/lostinfinity/mob/entity/misc/EntityPickleMan.class")).unwrap();
        let class_files = BTreeMap::from([
            ("ItemPickleSabre".to_owned(), item_path),
            ("EntityPickleMan".to_owned(), target_path),
        ]);
        let items = vec![NativeHeldItemReductionInput {
            registry_name: "lostinfinity:sabre_of_the_pickle_lord".to_owned(),
            class_name: "ItemPickleSabre".to_owned(),
            source_text: String::new(),
        }];
        let entities = BTreeMap::from([
            ("EntityPickleMan".to_owned(), "lostinfinity:pickle_man".to_owned())
        ]);
        let rules = discover_compiled_pickle_man_buffs(&items, &class_files, &entities);
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].registry_name, "sabre_of_the_pickle_lord");
        assert_eq!(rules[0].target_entity_registry_name, "pickle_man");
        assert_eq!(rules[0].range, 45.0);
        assert_eq!(rules[0].cooldown_ticks, 400);
        assert_eq!(rules[0].stacks_tag, "PickleStacks");
        assert!((rules[0].true_damage_per_stack - 0.025).abs() < 0.00001);
        assert!((rules[0].scale_per_stack - 0.2).abs() < 0.00001);
        assert_eq!(rules[0].lives_per_stack, 1);
        assert_eq!(rules[0].sound_registry_name.as_deref(), Some("generic_weapon_1"));
        assert_eq!(rules[0].sound_category, "PLAYERS");
        assert!((rules[0].sound_volume - 0.7).abs() < 0.0001);
        assert!((rules[0].sound_pitch_base - 0.7).abs() < 0.0001);
        assert!((rules[0].sound_pitch_random_range - 0.6).abs() < 0.0001);
        assert_eq!(rules[0].attack_max_health_divisor, 2);
        assert_eq!(rules[0].attack_sound_registry_name.as_deref(), Some("generic_whack"));
        assert_eq!(rules[0].attack_sound_category, "HOSTILE");
        assert!((rules[0].attack_sound_volume - 1.0).abs() < 0.0001);
        assert!((rules[0].attack_sound_pitch_base - 0.7).abs() < 0.0001);
        assert!((rules[0].attack_sound_pitch_random_range - 0.6).abs() < 0.0001);
        assert_eq!(rules[0].attack_particle_registry_name.as_deref(), Some("sweep_attack"));
        let java = generate_pickle_man_buff_java("com.example", "lostinfinity", &rules);
        assert!(java.contains("PlayerInteractEvent.EntityInteractSpecific"));
        assert!(java.contains("rule.trueDamagePerStack() * stacks"));
        assert!(java.contains("Math.max(\n            scale.getBaseValue(), 1.0D + rule.scalePerStack() * stacks"));
        assert!(java.contains("modport_extra_lives"));
        assert!(java.contains("CombatDamage.dealTrueDamage(null"));
        assert!(java.contains("ResourceLocation.fromNamespaceAndPath(\"lostinfinity\", \"generic_weapon_1\")"));
        assert!(java.contains("SoundSource.PLAYERS"));
        assert!(java.contains("rule.soundVolume()"));
        assert!(java.contains("player.getRandom().nextFloat() * rule.soundPitchRandomRange()"));
        assert!(java.contains("CombatDamage.dealMaxHealthDamage(null, target, rule.attackMaxHealthDivisor())"));
        assert!(java.contains("LivingDamageEvent.Post event"));
        assert!(java.contains("rule.attackSoundPitchBase()"));
        assert!(java.contains("ParticleTypes.SWEEP_ATTACK"));
        assert!(java.contains("attacker.getY() + 1.5D"));
        assert!(java.contains("SoundSource.PLAYERS, 0.7F, 0.7F, 0.6F"));
        assert!(java.contains("SoundSource.HOSTILE, 1.0F, 0.7F, 0.6F, true"));
        assert!(!java.contains("1.0FF"));
        assert!(!java.contains("0.7FF"));
        assert!(!java.contains("0.6FF"));

        let mut multiple_rules = rules.clone();
        let mut second_rule = rules[0].clone();
        second_rule.registry_name = "sabre_of_the_pickle_lord_variant".to_owned();
        multiple_rules.push(second_rule);
        let multiple_java = generate_pickle_man_buff_java(
            "com.example", "lostinfinity", &multiple_rules
        );
        assert!(multiple_java.contains("),\n        new Rule("));
        assert!(!multiple_java.contains("),\\n        new Rule("));
    }
}
