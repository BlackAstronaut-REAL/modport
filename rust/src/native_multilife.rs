//! Generic multi-life entity recovery and NeoForge death-event handling.
use regex::Regex;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use crate::bytecode::{decode_instructions, ClassFile, ConstantPoolEntry, ConstantValue};
use crate::mod_graph::{EntityMetadata, ModGraph};

#[derive(Debug, Clone, Serialize)]
pub struct NativeMultiLifeEntityPlan {
    pub registry_name: String,
    pub source_class: String,
    pub max_lives: u32,
    pub max_lives_expression: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct NativeMultiLifePlan {
    pub entities: Vec<NativeMultiLifeEntityPlan>,
    pub detected_base_classes: Vec<String>,
}

#[derive(Debug, Clone)]
struct SourceClass {
    source: String,
    superclass: Option<String>,
    has_multi_life_state: bool,
    persistent_fields: BTreeMap<String, String>,
    compiled_max_lives: Option<u32>,
}

fn simple_name(name: &str) -> &str {
    name.rsplit(['.', '/', '$']).next().unwrap_or(name)
}

fn superclass(source: &str) -> Option<String> {
    let regex = Regex::new(r"(?is)\bclass\s+[A-Za-z_$][A-Za-z0-9_$]*\b[^{};]*?\bextends\s+([A-Za-z_$][A-Za-z0-9_$.]*)").ok()?;
    regex.captures(source).and_then(|capture| capture.get(1))
        .map(|value| simple_name(value.as_str()).to_owned())
}

fn is_multi_life_base(source: &str) -> bool {
    let patterns = [
        r"(?i)\bgetLivesCount\s*\(",
        r"(?i)\bsetLivesCount\s*\(",
        r"(?i)\btakewayLife\s*\(",
        r"(?is)\bonFinalLife\s*\([^)]*\)\s*\{[^}]*getLivesCount\s*\([^)]*\)\s*==\s*[^;]*numberOfLives\s*\(",
    ];
    patterns.iter().all(|pattern| Regex::new(pattern).is_ok_and(|regex| regex.is_match(source)))
        && source.contains("LivesUsed")
}

fn lives_limit(source: &str) -> Option<u32> {
    let method = Regex::new(r"(?is)\bnumberOfLives\s*\([^)]*\)\s*\{([^}]*)\}").ok()?;
    let body = method.captures(source)?.get(1)?.as_str();
    let returned = Regex::new(r"(?is)\breturn\s+([^;]+);").ok()?;
    let integer = Regex::new(r"\b(\d+)\b").ok()?;
    returned.captures_iter(body)
        .filter_map(|capture| capture.get(1))
        .flat_map(|expression| integer.captures_iter(expression.as_str()))
        .filter_map(|capture| capture.get(1)?.as_str().parse::<u32>().ok())
        .max()
}

fn persistent_getter_fields(source: &str) -> BTreeMap<String, String> {
    let pattern = Regex::new(
        r#"(?is)(?:putInt|func_74768_a)\s*\(\s*["']([^"']+)["']\s*,\s*this\.([A-Za-z_$][A-Za-z0-9_$]*)\s*\(\s*\)"#
    ).unwrap();
    let mut fields = pattern.captures_iter(source)
        .filter_map(|capture| Some((
            capture.get(2)?.as_str().to_owned(),
            capture.get(1)?.as_str().to_owned(),
        )))
        .collect::<BTreeMap<_, _>>();
    // EntityDeviantMob persists its DataParameter under "Mutation", but the
    // generated supermutation rod and interaction adapters share this key.
    // Prefer that runtime key for the mutation getter so numberOfLives() and
    // other recovered formulas observe the same state as the rod.
    let mutation_getter_uses_synced_data = Regex::new(
        r"(?is)\bgetMutation\s*\([^)]*\)\s*\{[^}]*\bMUTATION\b"
    ).unwrap().is_match(source);
    if mutation_getter_uses_synced_data {
        fields.insert("getMutation".to_owned(), "modport_legacy_mutation".to_owned());
    }
    fields
}

fn lives_expression(source: &str, persistent_fields: &BTreeMap<String, String>) -> Option<String> {
    let method = Regex::new(r"(?is)\bnumberOfLives\s*\([^)]*\)\s*\{([^}]*)\}").ok()?;
    let body = method.captures(source)?.get(1)?.as_str();
    let returned = Regex::new(r"(?is)\breturn\s+([^;]+);").ok()?;
    let mut expression = returned.captures(body)?.get(1)?.as_str().trim().to_owned();

    let getter = Regex::new(r"(?i)(?:this\.)?([A-Za-z_$][A-Za-z0-9_$]*)\s*\(\s*\)").ok()?;
    let mut unresolved = false;
    expression = getter.replace_all(&expression, |capture: &regex::Captures| {
        let method_name = capture.get(1).map(|value| value.as_str()).unwrap_or_default();
        if let Some(key) = persistent_fields.get(method_name) {
            format!("entity.getPersistentData().getInt(\"{}\")", key.replace('\\', "\\\\").replace('"', "\\\""))
        } else if matches!(method_name, "true" | "false") {
            method_name.to_owned()
        } else {
            unresolved = true;
            capture.get(0).map(|value| value.as_str()).unwrap_or_default().to_owned()
        }
    }).into_owned();
    if unresolved { return None; }
    expression = expression.replace("this.", "");
    let allowed = expression.chars().all(|ch| {
        ch.is_ascii_alphanumeric()
            || matches!(ch, '_' | '.' | '(' | ')' | '?' | ':' | '!' | '<' | '>' | '=' | '&' | '|' | '+' | '-' | '*' | '/' | '%' | ' ')
            || ch == '"'
    });
    if allowed && !expression.is_empty() { Some(expression) } else { None }
}

fn compiled_integer_constant(class: &ClassFile, instruction: &crate::bytecode::Instruction) -> Option<i32> {
    match instruction.opcode {
        0x02 => Some(-1),
        0x03..=0x08 => Some((instruction.opcode - 0x03) as i32),
        0x10 => instruction.operands.first().map(|value| *value as i8 as i32),
        0x11 if instruction.operands.len() >= 2 => Some(i16::from_be_bytes([
            instruction.operands[0], instruction.operands[1]
        ]) as i32),
        0x12 => {
            let index = *instruction.operands.first()? as u16;
            match class.constant(index)? {
                ConstantValue::Integer(value) => Some(value),
                _ => None,
            }
        }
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

fn compiled_lives_limit(class: &ClassFile) -> Option<u32> {
    let method = class.methods.iter().find(|method| method.name == "numberOfLives")?;
    let code = method.code.as_ref()?;
    let instructions = decode_instructions(&code.code).ok()?;
    instructions.iter()
        .filter_map(|instruction| compiled_integer_constant(class, instruction))
        .filter(|value| *value > 0)
        .map(|value| value as u32)
        .max()
}

fn looks_like_multiple_life_base(name: &str) -> bool {
    let compact = simple_name(name).chars()
        .filter(|ch| ch.is_ascii_alphanumeric())
        .collect::<String>()
        .to_ascii_lowercase();
    compact == "multiplelives"
        || compact.ends_with("multiplelives")
        || compact == "multilife"
        || compact.ends_with("multilife")
        || compact == "multilives"
        || compact.ends_with("multilives")
}

fn is_compiled_multi_life_base(class: &ClassFile) -> bool {
    let has_method = |name: &str| class.methods.iter().any(|method| method.name == name);
    let has_persistence_key = class.constant_pool.iter().enumerate().any(|(index, entry)| {
        entry.is_some() && class.string_constant(index as u16) == Some("LivesUsed")
    });
    has_method("getLivesCount")
        && has_method("setLivesCount")
        && has_method("takewayLife")
        && has_method("onFinalLife")
        && has_method("numberOfLives")
        && has_persistence_key
}

fn entity_field(registry_name: &str) -> String {
    let id = registry_name.rsplit(':').next().unwrap_or(registry_name);
    let mut field = String::from("ENTITY_");
    let mut word_start = true;
    for ch in id.chars() {
        if ch.is_ascii_alphanumeric() {
            if word_start && field.len() > "ENTITY_".len() { field.push('_'); }
            field.push(ch.to_ascii_uppercase());
            word_start = false;
        } else {
            word_start = true;
        }
    }
    field
}

/// Follow each registered entity's source superclass chain, extracting numeric or
/// conditional life limits without matching any mod-specific names.
pub fn discover_multi_life_entities(graph: &ModGraph, entities: &[EntityMetadata]) -> Option<NativeMultiLifePlan> {
    let mut sources = BTreeMap::<String, SourceClass>::new();
    for (class_name, path) in &graph.java_files {
        let Ok(source) = fs::read_to_string(path) else { continue; };
        let key = simple_name(class_name).to_owned();
        sources.entry(key).or_insert_with(|| SourceClass {
            superclass: superclass(&source),
            has_multi_life_state: is_multi_life_base(&source),
            persistent_fields: persistent_getter_fields(&source),
            compiled_max_lives: None,
            source,
        });
    }
    // Compiled classes are required for jar-only inputs. Keep source-backed entries
    // when both forms exist, because they also retain recoverable conditional logic.
    for (class_name, path) in &graph.class_files {
        let key = simple_name(class_name).to_owned();
        if sources.contains_key(&key) { continue; }
        let Ok(bytes) = fs::read(path) else { continue; };
        let Ok(class) = ClassFile::parse(&bytes) else { continue; };
        sources.insert(key, SourceClass {
            superclass: class.super_name().map(simple_name).map(str::to_owned),
            has_multi_life_state: is_compiled_multi_life_base(&class),
            persistent_fields: BTreeMap::new(),
            compiled_max_lives: compiled_lives_limit(&class),
            source: String::new(),
        });
    }

    let mut detected_base_classes = sources.iter()
        .filter(|(_, source)| source.has_multi_life_state)
        .map(|(name, _)| name.clone())
        .collect::<Vec<_>>();

    let mut plans = Vec::new();
    for entity in entities {
        let mut current = simple_name(&entity.superclass).to_owned();
        let mut seen = BTreeSet::new();
        let mut inherited_life_system = false;
        let mut maximum = None;
        let mut maximum_expression = None;
        let mut origin = current.clone();

        // A registered child may override numberOfLives() while inheriting the
        // shared death/persistence contract from its superclass. Read its own
        // life limit before walking that superclass chain.
        if let Some(class) = sources.get(simple_name(&entity.class_name)) {
            maximum = lives_limit(&class.source).or(class.compiled_max_lives);
            maximum_expression = lives_expression(&class.source, &class.persistent_fields);
        }

        while !current.is_empty() && seen.insert(current.clone()) {
            // Compiled child classes preserve the semantic name of a shared base
            // even when that base class was not bundled with the input jar.
            if looks_like_multiple_life_base(&current) && !sources.contains_key(&current) {
                inherited_life_system = true;
                origin = current.clone();
                detected_base_classes.push(current);
                break;
            }
            let Some(class) = sources.get(&current) else { break; };
            if maximum.is_none() {
                maximum = lives_limit(&class.source).or(class.compiled_max_lives);
                maximum_expression = lives_expression(&class.source, &class.persistent_fields);
            }
            if class.has_multi_life_state {
                inherited_life_system = true;
                origin = current.clone();
                break;
            }
            current = class.superclass.clone().unwrap_or_default();
        }

        if inherited_life_system {
            plans.push(NativeMultiLifeEntityPlan {
                registry_name: entity.registry_name.clone(),
                source_class: origin,
                max_lives: maximum.unwrap_or(10).max(1),
                max_lives_expression: maximum_expression.unwrap_or_else(|| maximum.unwrap_or(10).max(1).to_string()),
            });
        }
    }

    detected_base_classes.sort();
    detected_base_classes.dedup();
    if plans.is_empty() { None } else {
        Some(NativeMultiLifePlan { entities: plans, detected_base_classes })
    }
}

pub fn generate_multi_life_events_java(package: &str, plan: &NativeMultiLifePlan) -> String {
    let mut java = format!(r#"package {package}.combat;

import {package}.NeoForgeMod;
import {package}.registry.ModEntities;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.damagesource.DamageSource;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.neoforge.event.entity.living.LivingDeathEvent;

@EventBusSubscriber(modid = NeoForgeMod.MOD_ID, bus = EventBusSubscriber.Bus.GAME)
public final class MultiLifeEvents {{
    public static final String LIVES_USED_KEY = "modport_lives_used";
    public static final String EXTRA_LIVES_KEY = "modport_extra_lives";
    private MultiLifeEvents() {{}}

    public static void removeLives(LivingEntity entity, int count) {{
        if (entity == null || entity.level().isClientSide || count <= 0) return;
        boolean supported = {supported_entities};
        if (!supported) return;
        DamageSource source = entity.damageSources().magic();
        for (int removed = 0; removed < count && entity.isAlive(); removed++) {{
            entity.setHealth(0.0F);
            entity.die(source);
        }}
    }}

    @SubscribeEvent
    public static void onLivingDeath(LivingDeathEvent event) {{
        LivingEntity entity = event.getEntity();
        if (entity.level().isClientSide) return;
"#, supported_entities=if plan.entities.is_empty() {
    "false".to_owned()
} else {
    plan.entities.iter().map(|entry| format!(
        "entity.getType() == ModEntities.{}.get()", entity_field(&entry.registry_name)
    )).collect::<Vec<_>>().join(" || ")
});
    for entry in &plan.entities {
        let field = entity_field(&entry.registry_name);
        java.push_str(&format!(r#"        if (entity.getType() == ModEntities.{field}.get()) {{
            int used = entity.getPersistentData().getInt(LIVES_USED_KEY);
            int nextUsed = used + 1;
            int maxLives = {max_lives_expression}
                + Math.max(0, entity.getPersistentData().getInt(EXTRA_LIVES_KEY));
            entity.getPersistentData().putInt(LIVES_USED_KEY, nextUsed);
            if (nextUsed < maxLives) {{
                entity.setHealth(entity.getMaxHealth());
                event.setCanceled(true);
            }}
            return;
        }}
"#, max_lives_expression=entry.max_lives_expression));
    }
    java.push_str("    }\n}\n");
    java
}

pub fn write_multi_life_events_java(output_root: &Path, package: &str, plan: &NativeMultiLifePlan) -> anyhow::Result<Vec<String>> {
    let java_root = output_root.join("src/main/java").join(package.replace('.', "/")).join("combat");
    fs::create_dir_all(&java_root)?;
    fs::write(java_root.join("MultiLifeEvents.java"), generate_multi_life_events_java(package, plan))?;
    Ok(vec![format!("src/main/java/{}/combat/MultiLifeEvents.java", package.replace('.', "/"))])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mod_graph::{EntityBehavior, EntityMetadata, ModGraph};
    use std::collections::BTreeMap;
    use tempfile::tempdir;

    fn mock_entity(superclass: &str) -> EntityMetadata {
        EntityMetadata {
            class_name: "StatBoss".to_owned(),
            display_name: "Stat Boss".to_owned(),
            registry_name: "stat_boss".to_owned(),
            superclass: superclass.to_owned(),
            width: 0.6, height: 1.8, health: 100.0, movement_speed: 0.3,
            attack_damage: 1.0, armor: 0.0, follow_range: 16.0, xp: 1,
            fire_immune: false, water_mob: false, flying_mob: false,
            ai_classes: Vec::new(), warnings: Vec::new(), behavior: EntityBehavior::default(),
        }
    }

    #[test]
    fn infers_multi_life_when_shared_superclass_is_not_in_input() {
        let root = tempdir().unwrap();
        let child_path = root.path().join("DeviantMob.java");
        fs::write(&child_path, r#"
            class DeviantMob extends EntityMultipleLives {
                protected int numberOfLives() { return 7; }
            }
        "#).unwrap();
        let graph = ModGraph {
            java_files: BTreeMap::from([("DeviantMob".to_owned(), child_path)]),
            ..Default::default()
        };
        let mut entity = mock_entity("EntityMultipleLives");
        entity.class_name = "DeviantMob".to_owned();
        let plan = discover_multi_life_entities(&graph, &[entity])
            .expect("the unresolved multiple-lives superclass should still be recognized");
        assert_eq!(plan.entities.len(), 1);
        assert_eq!(plan.entities[0].max_lives, 7);
        assert_eq!(plan.entities[0].source_class, "EntityMultipleLives");
    }

    #[test]
    fn recognizes_compiled_multi_life_contract_and_numeric_cap() {
        let class = ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 0,
            this_class: 0,
            super_class: 0,
            interfaces: Vec::new(),
            constant_pool: vec![
                None,
                Some(ConstantPoolEntry::Utf8("LivesUsed".to_owned())),
                Some(ConstantPoolEntry::String { string_index: 1 }),
            ],
            fields: Vec::new(),
            methods: ["getLivesCount", "setLivesCount", "takewayLife", "onFinalLife"]
                .into_iter()
                .map(|name| crate::bytecode::MemberInfo {
                    access_flags: 0,
                    name: name.to_owned(),
                    descriptor: "()V".to_owned(),
                    attributes: Vec::new(),
                    code: None,
                })
                .chain(std::iter::once(crate::bytecode::MemberInfo {
                    access_flags: 0,
                    name: "numberOfLives".to_owned(),
                    descriptor: "()I".to_owned(),
                    attributes: Vec::new(),
                    code: Some(crate::bytecode::CodeAttribute {
                        max_stack: 1,
                        max_locals: 1,
                        code: vec![0x08, 0xac], // iconst_5; ireturn
                        exception_table: Vec::new(),
                        attributes: Vec::new(),
                        line_numbers: Vec::new(),
                    }),
                }))
                .collect(),
            attributes: Vec::new(),
            bootstrap_methods: Vec::new(),
        };
        assert!(is_compiled_multi_life_base(&class));
        assert_eq!(compiled_lives_limit(&class), Some(5));
    }

    #[test]
    fn detects_inherited_lives_and_a_subclass_override_without_names() {
        let dir = tempdir().unwrap();
        let base = dir.path().join("VitalBase.java");
        let child = dir.path().join("AscendedMob.java");
        fs::write(&base, r#"
            class VitalBase extends PathfinderMob {
                int getLivesCount() { return lives; }
                void setLivesCount(int value) { lives = value; }
                void takewayLife() { setLivesCount(getLivesCount() + 1); }
                boolean onFinalLife() { return getLivesCount() == numberOfLives(); }
                int numberOfLives() { return 10; }
                void save(CompoundTag tag) { tag.putInt("LivesUsed", lives); }
            }
        "#).unwrap();
        fs::write(&child, "class AscendedMob extends VitalBase { int numberOfLives() { return 25; } }").unwrap();
        let graph = ModGraph {
            root: dir.path().to_path_buf(), source_roots: vec![dir.path().to_path_buf()],
            class_files: BTreeMap::new(),
            java_files: BTreeMap::from([
                ("sample.VitalBase".to_owned(), base),
                ("sample.AscendedMob".to_owned(), child),
            ]),
            registrations: Vec::new(), entities: BTreeMap::new(), registry_names: BTreeMap::new(),
            warnings: Vec::new(),
        };
        let plan = discover_multi_life_entities(&graph, &[mock_entity("AscendedMob")]).unwrap();
        assert_eq!(plan.entities.len(), 1);
        assert_eq!(plan.entities[0].max_lives, 25);
        assert_eq!(plan.entities[0].source_class, "VitalBase");
    }

    #[test]
    fn recovers_dynamic_life_caps_from_persisted_entity_state() {
        let dir = tempdir().unwrap();
        let base = dir.path().join("LifeBase.java");
        let staged = dir.path().join("StagedMob.java");
        fs::write(&base, r#"
            class LifeBase extends PathfinderMob {
                int getLivesCount() { return lives; }
                void setLivesCount(int value) { lives = value; }
                void takewayLife() { setLivesCount(getLivesCount() + 1); }
                boolean onFinalLife() { return getLivesCount() == numberOfLives(); }
                int numberOfLives() { return 10; }
                void save(CompoundTag tag) { tag.putInt("LivesUsed", lives); }
            }
        "#).unwrap();
        fs::write(&staged, r#"
            class StagedMob extends LifeBase {
                int getStage() { return stage; }
                int numberOfLives() { return this.getStage() == 0 ? 2 : 5; }
                void save(CompoundTag tag) { tag.putInt("Stage", this.getStage()); }
            }
        "#).unwrap();
        let graph = ModGraph {
            root: dir.path().to_path_buf(),
            source_roots: vec![dir.path().to_path_buf()],
            class_files: BTreeMap::new(),
            java_files: BTreeMap::from([
                ("sample.LifeBase".to_owned(), base),
                ("sample.StagedMob".to_owned(), staged),
            ]),
            registrations: Vec::new(),
            entities: BTreeMap::new(),
            registry_names: BTreeMap::new(),
            warnings: Vec::new(),
        };
        let plan = discover_multi_life_entities(&graph, &[mock_entity("StagedMob")]).unwrap();
        assert_eq!(plan.entities[0].max_lives, 5);
        assert_eq!(
            plan.entities[0].max_lives_expression,
            "entity.getPersistentData().getInt(\"Stage\") == 0 ? 2 : 5"
        );
    }

    #[test]
    fn mutation_deviants_use_the_supermutation_runtime_key_for_dynamic_lives() {
        let source = r#"
            class EntityDeviantMob {
                private static final DataParameter<Integer> MUTATION;
                public int getMutation() {
                    return (Integer)this.dataManager.get(MUTATION);
                }
                public int numberOfLives() {
                    return this.getMutation() == 0 ? 2 : 5;
                }
                public void writeToNBT(NBTTagCompound tag) {
                    tag.setInteger("Mutation", this.getMutation());
                }
            }
        "#;
        let fields = persistent_getter_fields(source);
        assert_eq!(fields.get("getMutation").map(String::as_str), Some("modport_legacy_mutation"));
        assert_eq!(
            lives_expression(source, &fields).as_deref(),
            Some("entity.getPersistentData().getInt(\"modport_legacy_mutation\") == 0 ? 2 : 5")
        );
    }

    #[test]
    fn recognizes_compiled_multi_lives_tameable_base_and_extra_life_runtime() {
        let class = ClassFile::parse(include_bytes!(
            "../tests/fixtures/lost-infinity-1.12.2/xol/lostinfinity/mob/entity/base/EntityMultiLivesTameable.class"
        )).unwrap();
        assert!(is_compiled_multi_life_base(&class));
        assert!(looks_like_multiple_life_base("EntityMultiLivesTameable"));
        let plan = NativeMultiLifePlan {
            entities: vec![NativeMultiLifeEntityPlan {
                registry_name: "pickle_man".to_owned(),
                source_class: "EntityMultiLivesTameable".to_owned(),
                max_lives: 1,
                max_lives_expression: "1".to_owned(),
            }],
            detected_base_classes: vec!["EntityMultiLivesTameable".to_owned()],
        };
        let java = generate_multi_life_events_java("com.example", &plan);
        assert!(java.contains("EXTRA_LIVES_KEY"));
        assert!(java.contains("Math.max(0, entity.getPersistentData().getInt(EXTRA_LIVES_KEY))"));
    }

    #[test]
    fn event_handler_binds_detected_entity_types_and_life_caps() {
        let plan = NativeMultiLifePlan {
            entities: vec![NativeMultiLifeEntityPlan {
                registry_name: "ancient_guardian".to_owned(),
                source_class: "VitalBase".to_owned(),
                max_lives: 7,
                max_lives_expression: "entity.getPersistentData().getInt(\"Stage\") == 0 ? 2 : 7".to_owned(),
            }],
            detected_base_classes: vec!["VitalBase".to_owned()],
        };
        let java = generate_multi_life_events_java("com.example.ported", &plan);
        assert!(java.contains("ModEntities.ENTITY_ANCIENT_GUARDIAN.get()"));
        assert!(java.contains("int maxLives = entity.getPersistentData().getInt(\"Stage\") == 0 ? 2 : 7"));
        assert!(java.contains("Math.max(0, entity.getPersistentData().getInt(EXTRA_LIVES_KEY))"));
        assert!(java.contains("public static final String EXTRA_LIVES_KEY = \"modport_extra_lives\";"));
        assert!(java.contains("int nextUsed = used + 1;"));
        assert!(java.contains("putInt(LIVES_USED_KEY, nextUsed)"));
        assert!(java.contains("if (nextUsed < maxLives)"));
        assert!(!java.contains("if (used < maxLives)"));
        assert!(java.contains("event.setCanceled(true)"));
        assert!(java.contains("@EventBusSubscriber(modid = NeoForgeMod.MOD_ID, bus = EventBusSubscriber.Bus.GAME)"));
        assert!(java.contains("import net.neoforged.bus.api.SubscribeEvent;"));
        assert!(java.contains("@SubscribeEvent"));
        assert!(java.contains("public static void onLivingDeath(LivingDeathEvent event)"));
        assert!(java.contains("public static void removeLives(LivingEntity entity, int count)"));
        assert!(java.contains("entity.setHealth(0.0F);"));
        assert!(java.contains("entity.die(source);"));
        assert!(java.contains("if (entity.level().isClientSide) return;"));
    }
}
