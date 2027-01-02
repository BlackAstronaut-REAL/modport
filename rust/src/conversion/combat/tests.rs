//! Combat conversion and runtime generator tests (formerly hosted in the root `native_combat` facade).
#![allow(unused_imports)]

use crate::conversion::combat::recovery::*;
use crate::conversion::combat::recovery::{
    discover_successful_hit_effects, is_damage_identifier_candidate,
    normalize_compiled_damage_identifier, source_max_health_attack_uses_target_effect_count,
    source_right_click_max_health_rule, source_tooltip_max_health_attack_profile,
};
use crate::conversion::combat::plan::*;
use crate::conversion::combat::hotbar_charge::discover_hotbar_damage_charge_items;
use crate::conversion::combat::hotbar_death_save::discover_hotbar_death_save_items;
use crate::conversion::combat::potion_damage::discover_potion_damage_rules;
use crate::conversion::combat::biome_damage::{
    discover_biome_damage_classes, discover_compiled_biome_damage_classes,
};
use crate::conversion::combat::potion_effects::{
    discover_legacy_potion_effects, discover_potion_field_registry_names,
};
use crate::targets::neoforge::v1_21_1::runtime::hotbar_charge::generate_hotbar_damage_charge_java;
use crate::targets::neoforge::v1_21_1::runtime::hotbar_death_save::generate_hotbar_death_save_java;
use crate::targets::neoforge::v1_21_1::runtime::combat_damage::{
    generate_combat_damage_java, generate_damage_result_java,
};
use crate::targets::neoforge::v1_21_1::runtime::equipment_reduction::generate_equipment_damage_reduction_java;
use crate::targets::neoforge::v1_21_1::runtime::name_selection::generate_name_selection_ability_java;
use crate::targets::neoforge::v1_21_1::runtime::forbidden_blade::generate_forbidden_blade_area_java;
use crate::targets::neoforge::v1_21_1::runtime::mode_switch_melee::generate_mode_switch_melee_java;
use crate::targets::neoforge::v1_21_1::runtime::item_mode_toggle::generate_item_mode_toggle_java;
use crate::targets::neoforge::v1_21_1::runtime::max_health_melee::generate_melee_max_health_ability_java;
use crate::targets::neoforge::v1_21_1::runtime::phantom_blade::generate_phantom_blade_ability_java;
use crate::targets::neoforge::v1_21_1::runtime::right_click_true_damage::generate_right_click_true_damage_java;
use crate::targets::neoforge::v1_21_1::runtime::hyper_knuckle_execute::generate_hyper_knuckle_execute_java;
use crate::targets::neoforge::v1_21_1::runtime::melee_true_damage::generate_melee_true_damage_ability_java;
use crate::targets::neoforge::v1_21_1::runtime::right_click_max_health::generate_right_click_max_health_java;
use crate::targets::neoforge::v1_21_1::runtime::headhunter_tracker::{
    generate_headhunter_tracker_client_java, generate_headhunter_tracker_java,
};
use crate::targets::neoforge::v1_21_1::runtime::hit_reactions::generate_max_attack_item_hit_reactions_java;
use crate::targets::neoforge::v1_21_1::runtime::damage_routing::generate_legacy_damage_routing_java;
use crate::targets::neoforge::v1_21_1::runtime::owner_reactive_minions::generate_owner_reactive_minion_hooks_java;
use crate::targets::neoforge::v1_21_1::runtime::melee_potion_effects::generate_melee_potion_effects_java;
use crate::targets::neoforge::v1_21_1::runtime::mining_bonus_drops::generate_mining_bonus_drop_events_java;
use crate::targets::neoforge::v1_21_1::runtime::damage_policy::{
    generate_damage_policy_bootstrap_java, generate_damage_policy_registry_java,
};
use crate::targets::neoforge::v1_21_1::runtime::combat::{
    write_native_combat, write_native_combat_with_player_life,
};
use crate::targets::neoforge::v1_21_1::runtime::particles::{
    generate_legacy_claw_marks_particle_java, generate_legacy_blood_drop_particle_java,
    generate_legacy_laser_fizzle_particle_java, generate_legacy_particle_registry_java,
    generate_legacy_particle_registry_java_with_laser_fizzle,
    generate_legacy_projectile_trails_java, generate_legacy_quantum_mark_particle_java,
};
use crate::targets::neoforge::v1_21_1::runtime::potion_effects::{
    generate_legacy_mob_effect_java, generate_legacy_potion_effect_registry_java,
    legacy_effect_java_field_name, write_legacy_potion_effect_icons, write_legacy_potion_effects,
};

#[cfg(test)]
use anyhow::Result;
#[cfg(test)]
use regex::Regex;
#[cfg(test)]
use serde_json::{json, Map, Value};
#[cfg(test)]
use std::collections::{BTreeMap, BTreeSet};
#[cfg(test)]
use std::fs;
#[cfg(test)]
use std::path::{Path, PathBuf};
#[cfg(test)]
use crate::bytecode::{decode_instructions, ClassFile, ConstantValue};
#[cfg(test)]
use crate::conversion::combat::java_source::source_method_bodies;
#[cfg(test)]
use crate::conversion::combat::legacy_patterns::source_max_health_attack_parameters;
#[cfg(test)]
use crate::conversion::combat::biome_damage::{collect_custom_damage_types, snake_case_damage_identifier};
#[cfg(test)]
use crate::conversion::combat::bytecode::compiled_method_strings;


#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    fn write_test_icon_atlas(path: &Path, blue: u8) {
        if let Some(parent) = path.parent() { fs::create_dir_all(parent).unwrap(); }
        let mut pixels = Vec::with_capacity(256 * 256 * 4);
        for y in 0..256u32 {
            for x in 0..256u32 {
                pixels.extend_from_slice(&[x as u8, y as u8, blue, 255]);
            }
        }
        let file = fs::File::create(path).unwrap();
        let mut encoder = png::Encoder::new(file, 256, 256);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().unwrap();
        writer.write_image_data(&pixels).unwrap();
    }

    fn class_u1(out: &mut Vec<u8>, value: u8) { out.push(value); }
    fn class_u2(out: &mut Vec<u8>, value: u16) { out.extend(value.to_be_bytes()); }
    fn class_u4(out: &mut Vec<u8>, value: u32) { out.extend(value.to_be_bytes()); }
    fn class_utf8(out: &mut Vec<u8>, value: &str) {
        class_u1(out, 1);
        class_u2(out, value.len() as u16);
        out.extend(value.as_bytes());
    }

    fn compiled_potion_initializer_fixture() -> Vec<u8> {
        let mut out = Vec::new();
        class_u4(&mut out, 0xcafebabe);
        class_u2(&mut out, 0);
        class_u2(&mut out, 52);
        class_u2(&mut out, 21);
        class_utf8(&mut out, "PotionInit");                 // 1
        class_u1(&mut out, 7); class_u2(&mut out, 1);       // 2 Class
        class_utf8(&mut out, "java/lang/Object");           // 3
        class_u1(&mut out, 7); class_u2(&mut out, 3);       // 4 Class
        class_utf8(&mut out, "<clinit>");                   // 5
        class_utf8(&mut out, "()V");                        // 6
        class_utf8(&mut out, "Code");                       // 7
        class_utf8(&mut out, "example/StatusDefinition"); // 8
        class_u1(&mut out, 7); class_u2(&mut out, 8);       // 9 Class
        class_utf8(&mut out, "blood_toxin");                // 10
        class_u1(&mut out, 8); class_u2(&mut out, 10);      // 11 String
        class_utf8(&mut out, "<init>");                     // 12
        class_utf8(&mut out, "(Ljava/lang/String;ZIII)V");  // 13
        class_u1(&mut out, 12); class_u2(&mut out, 12); class_u2(&mut out, 13); // 14 NameAndType
        class_u1(&mut out, 10); class_u2(&mut out, 9); class_u2(&mut out, 14); // 15 Methodref
        class_utf8(&mut out, "BLOOD_TOXIN");                // 16
        class_utf8(&mut out, "Lnet/minecraft/world/effect/MobEffect;"); // 17
        class_u1(&mut out, 12); class_u2(&mut out, 16); class_u2(&mut out, 17); // 18 NameAndType
        class_u1(&mut out, 9); class_u2(&mut out, 2); class_u2(&mut out, 18); // 19 Fieldref
        class_u1(&mut out, 3); class_u4(&mut out, 16_711_757); // 20 Integer

        class_u2(&mut out, 0x0021); // public + super
        class_u2(&mut out, 2);
        class_u2(&mut out, 4);
        class_u2(&mut out, 0); // interfaces
        class_u2(&mut out, 0); // fields
        class_u2(&mut out, 1); // methods
        class_u2(&mut out, 0x0008); // static
        class_u2(&mut out, 5);
        class_u2(&mut out, 6);
        class_u2(&mut out, 1); // Code attribute
        class_u2(&mut out, 7);
        class_u4(&mut out, 30); // attribute length
        class_u2(&mut out, 7); // max stack
        class_u2(&mut out, 0); // max locals
        let code = [
            0xbb, 0x00, 0x09, // new PotionBasic
            0x59,             // dup
            0x12, 0x0b,       // ldc "blood_toxin"
            0x04,             // iconst_1 (negative)
            0x12, 0x14,       // ldc liquid color
            0x03, 0x03,       // iconst_0, iconst_0 (icon x/y)
            0xb7, 0x00, 0x0f, // invokespecial PotionBasic.<init>
            0xb3, 0x00, 0x13, // putstatic PotionInit.BLOOD_TOXIN
            0xb1,             // return
        ];
        class_u4(&mut out, code.len() as u32);
        out.extend(code);
        class_u2(&mut out, 0); // exception handlers
        class_u2(&mut out, 0); // nested attributes
        class_u2(&mut out, 0); // class attributes
        out
    }

    fn append_code_method(
        out: &mut Vec<u8>,
        name_index: u16,
        descriptor_index: u16,
        code_name_index: u16,
        code: &[u8],
        max_stack: u16,
        max_locals: u16,
    ) {
        class_u2(out, 0x0001);
        class_u2(out, name_index);
        class_u2(out, descriptor_index);
        class_u2(out, 1);
        class_u2(out, code_name_index);
        class_u4(out, (12 + code.len()) as u32);
        class_u2(out, max_stack);
        class_u2(out, max_locals);
        class_u4(out, code.len() as u32);
        out.extend(code);
        class_u2(out, 0);
        class_u2(out, 0);
    }

    fn compiled_owner_reactive_minion_fixture() -> Vec<u8> {
        let mut out = Vec::new();
        class_u4(&mut out, 0xcafebabe);
        class_u2(&mut out, 0);
        class_u2(&mut out, 52);
        class_u2(&mut out, 31);
        class_utf8(&mut out, "EntityGuardian");                 // 1
        class_u1(&mut out, 7); class_u2(&mut out, 1);            // 2 Class
        class_utf8(&mut out, "xol/lostinfinity/EntityMinion");   // 3
        class_u1(&mut out, 7); class_u2(&mut out, 3);            // 4 Class
        class_utf8(&mut out, "xol/lostinfinity/IOwnerReactive");// 5
        class_u1(&mut out, 7); class_u2(&mut out, 5);            // 6 Class
        class_utf8(&mut out, "trueDamageEffect");                // 7
        class_utf8(&mut out, "(Lxol/lostinfinity/CustomDamageResult;)V"); // 8
        class_utf8(&mut out, "Code");                            // 9
        class_utf8(&mut out, "setHitMissed");                    // 10
        class_utf8(&mut out, "()V");                             // 11
        class_u1(&mut out, 12); class_u2(&mut out, 10); class_u2(&mut out, 11); // 12 NT
        class_utf8(&mut out, "xol/lostinfinity/CustomDamageResult"); // 13
        class_u1(&mut out, 7); class_u2(&mut out, 13);            // 14 Class
        class_u1(&mut out, 10); class_u2(&mut out, 14); class_u2(&mut out, 12); // 15 Methodref
        class_utf8(&mut out, "removeLives");                      // 16
        class_utf8(&mut out, "(I)V");                             // 17
        class_u1(&mut out, 12); class_u2(&mut out, 16); class_u2(&mut out, 17); // 18 NT
        class_u1(&mut out, 10); class_u2(&mut out, 4); class_u2(&mut out, 18); // 19 Methodref
        class_utf8(&mut out, "getLives");                         // 20
        class_utf8(&mut out, "()I");                              // 21
        class_u1(&mut out, 12); class_u2(&mut out, 20); class_u2(&mut out, 21); // 22 NT
        class_u1(&mut out, 10); class_u2(&mut out, 4); class_u2(&mut out, 22); // 23 Methodref
        class_utf8(&mut out, "setDead");                          // 24
        class_u1(&mut out, 12); class_u2(&mut out, 24); class_u2(&mut out, 11); // 25 NT
        class_u1(&mut out, 10); class_u2(&mut out, 4); class_u2(&mut out, 25); // 26 Methodref
        class_utf8(&mut out, "MAX_LIVES");                        // 27
        class_utf8(&mut out, "I");                                // 28
        class_utf8(&mut out, "ConstantValue");                    // 29
        class_u1(&mut out, 3); class_u4(&mut out, 6);              // 30 Integer

        class_u2(&mut out, 0x0021);
        class_u2(&mut out, 2);
        class_u2(&mut out, 4);
        class_u2(&mut out, 1);
        class_u2(&mut out, 6); // IOwnerReactive
        class_u2(&mut out, 1); // fields
        class_u2(&mut out, 0x0019);
        class_u2(&mut out, 27);
        class_u2(&mut out, 28);
        class_u2(&mut out, 1);
        class_u2(&mut out, 29);
        class_u4(&mut out, 2);
        class_u2(&mut out, 30);
        class_u2(&mut out, 1); // methods
        let method = [
            0x2b,                         // aload_1
            0xb6, 0x00, 0x0f,             // setHitMissed
            0x2a, 0x04,                   // aload_0, iconst_1
            0xb6, 0x00, 0x13,             // removeLives(1)
            0x2a, 0xb6, 0x00, 0x17, 0x57, // getLives, pop
            0x2a, 0xb6, 0x00, 0x1a,       // setDead
            0xb1,                         // return
        ];
        append_code_method(&mut out, 7, 8, 9, &method, 2, 2);
        class_u2(&mut out, 0); // class attributes
        out
    }

    fn compiled_owner_reactive_summon_item_fixture() -> Vec<u8> {
        let mut out = Vec::new();
        class_u4(&mut out, 0xcafebabe);
        class_u2(&mut out, 0);
        class_u2(&mut out, 52);
        class_u2(&mut out, 35);
        class_utf8(&mut out, "ItemGuardianToken");              // 1
        class_u1(&mut out, 7); class_u2(&mut out, 1);            // 2 Class
        class_utf8(&mut out, "net/minecraft/world/item/Item");  // 3
        class_u1(&mut out, 7); class_u2(&mut out, 3);            // 4 Class
        class_utf8(&mut out, "xol/lostinfinity/ISummon");       // 5
        class_u1(&mut out, 7); class_u2(&mut out, 5);            // 6 Class
        class_utf8(&mut out, "onItemRightClick");                // 7
        class_utf8(&mut out, "()V");                             // 8
        class_utf8(&mut out, "Code");                            // 9
        class_utf8(&mut out, "EntityGuardian");                 // 10
        class_u1(&mut out, 7); class_u2(&mut out, 10);           // 11 Class
        class_utf8(&mut out, "<init>");                         // 12
        class_u1(&mut out, 12); class_u2(&mut out, 12); class_u2(&mut out, 8); // 13 NT
        class_u1(&mut out, 10); class_u2(&mut out, 11); class_u2(&mut out, 13); // 14 Methodref
        class_utf8(&mut out, "setOwner");                        // 15
        class_utf8(&mut out, "(Lxol/lostinfinity/EntityPlayer;)V"); // 16
        class_u1(&mut out, 12); class_u2(&mut out, 15); class_u2(&mut out, 16); // 17 NT
        class_utf8(&mut out, "xol/lostinfinity/Entity");         // 18
        class_u1(&mut out, 7); class_u2(&mut out, 18);           // 19 Class
        class_u1(&mut out, 10); class_u2(&mut out, 19); class_u2(&mut out, 17); // 20 Methodref
        class_utf8(&mut out, "setLives");                        // 21
        class_utf8(&mut out, "(I)V");                            // 22
        class_u1(&mut out, 12); class_u2(&mut out, 21); class_u2(&mut out, 22); // 23 NT
        class_u1(&mut out, 10); class_u2(&mut out, 11); class_u2(&mut out, 23); // 24 Methodref
        class_utf8(&mut out, "spawnEntity");                     // 25
        class_utf8(&mut out, "(Lxol/lostinfinity/Entity;)V");    // 26
        class_u1(&mut out, 12); class_u2(&mut out, 25); class_u2(&mut out, 26); // 27 NT
        class_utf8(&mut out, "xol/lostinfinity/World");          // 28
        class_u1(&mut out, 7); class_u2(&mut out, 28);           // 29 Class
        class_u1(&mut out, 10); class_u2(&mut out, 29); class_u2(&mut out, 27); // 30 Methodref
        class_utf8(&mut out, "getCooldown");                     // 31
        class_utf8(&mut out, "()I");                             // 32
        class_utf8(&mut out, "Unused");                          // 33
        class_u1(&mut out, 1); class_u2(&mut out, 1); out.extend(b" "); // 34 Utf8, unused sentinel

        class_u2(&mut out, 0x0021);
        class_u2(&mut out, 2);
        class_u2(&mut out, 4);
        class_u2(&mut out, 1);
        class_u2(&mut out, 6); // ISummon
        class_u2(&mut out, 0); // fields
        class_u2(&mut out, 2); // methods
        let use_method = [
            0xbb, 0x00, 0x0b,             // new EntityGuardian
            0x59,                         // dup
            0xb7, 0x00, 0x0e,             // invokespecial <init>
            0x4c,                         // astore_1
            0x2b, 0x2a, 0xb6, 0x00, 0x14, // setOwner
            0x2b, 0x05, 0xb6, 0x00, 0x18, // setLives(2)
            0x2a, 0x2b, 0xb6, 0x00, 0x1e, // spawnEntity
            0xb1,                         // return
        ];
        append_code_method(&mut out, 7, 8, 9, &use_method, 3, 2);
        let cooldown = [0x10, 0x28, 0xac]; // bipush 40; ireturn
        append_code_method(&mut out, 31, 32, 9, &cooldown, 1, 1);
        class_u2(&mut out, 0); // class attributes
        out
    }

    #[test]
    fn compiled_damage_source_ids_use_semantics_not_mod_specific_names() {
        assert_eq!(
            normalize_compiled_damage_identifier(Some("legacy:acidicGel"), "UnusedSource"),
            "acidic_gel"
        );
        assert_eq!(
            normalize_compiled_damage_identifier(None, "ConcentratedAcidSource"),
            "concentrated_acid"
        );
        assert!(!is_damage_identifier_candidate("%1$s was burned"));
    }

    #[test]
    fn detects_max_fraction_and_true_damage_without_legacy_names() {
        let dir = tempdir().unwrap();
        let source = r#"
            class StatDamageProcessor {
                float percent(LivingEntity target, int divisor) {
                    return target.getMaxHealth() / (float) divisor;
                }
                void rawHit(LivingEntity target, float amount) {
                    float after = target.getHealth() - amount;
                    target.setHealth(after);
                }
                void remember() { float postTargetHealth = 0; }
            }
        "#;
        fs::write(dir.path().join("StatDamageProcessor.java"), source).unwrap();
        let plan = discover_combat_system(&[dir.path().to_path_buf()]).unwrap();
        assert_eq!(plan.source_class, "StatDamageProcessor");
        assert!(plan.max_health_fraction);
        assert!(plan.fixed_true_damage);
        assert!(plan.result_tracking);
    }

    #[test]
    fn registers_true_damage_even_for_named_damage_only_ports() {
        let output = tempdir().unwrap();
        let resources = output.path().join("resources");
        let plan = NativeCombatPlan {
            source_class: "DamageSourceAdapter".to_owned(),
            source_path: "DamageSourceAdapter.java".to_owned(),
            max_health_fraction: false,
            fixed_true_damage: false,
            result_tracking: false,
            biome_damage_classes: Vec::new(),
                projectile_trails: Vec::new(),
                equipment_reduction: None,
                effect_damage_rules: Vec::new(),
                max_health_attack_items: Vec::new(),
                melee_true_damage_items: Vec::new(),
                hotbar_death_save_items: Vec::new(),
                forbidden_blade_area_items: Vec::new(),
                hotbar_damage_charge_items: Vec::new(),
                right_click_true_damage_items: Vec::new(),
                hyper_knuckle_execute_items: Vec::new(),
                right_click_max_health_items: Vec::new(),
                right_click_target_effect_items: Vec::new(),
                mode_switch_melee_items: Vec::new(),
                name_selection_items: Vec::new(),
                phantom_blade_items: Vec::new(),
                mining_bonus_drops: Vec::new(),
                melee_potion_effect_items: Vec::new(),
                projectile_ward_hit_reactions: Vec::new(),
                cooldown_acceleration_hit_reactions: Vec::new(),
            potion_add_reactions: Vec::new(),
                owner_reactive_minions: Vec::new(),
                minion_summon_rules: Vec::new(),
                hotbar_minion_target_reactions: Vec::new(),
                damage_redirect_rules: Vec::new(),
                temporal_rewind_items: Vec::new(),

            damage_types: vec![NativeDamageTypePlan {
                registry_name: "elemental_burn".to_owned(),
                source_class: "SourcedDamage".to_owned(),
                base_message: "%1$s burned".to_owned(),
                player_message: "%1$s burned by %2$s".to_owned(),
            }],
        };
        let (java, generated) = write_native_combat(
            output.path(), &resources, "com.example.ported", "ported", &plan
        ).unwrap();
        assert!(java.iter().any(|path| path.ends_with("/DamagePolicyRegistry.java")));
        assert!(java.iter().any(|path| path.ends_with("/EquipmentDamageReduction.java")));
        assert!(generated.iter().any(|path| path == "data/ported/damage_type/true_damage.json"));
        for tag in [
            "bypasses_armor", "bypasses_shield", "bypasses_cooldown",
            "bypasses_effects", "bypasses_resistance", "bypasses_enchantments", "bypasses_wolf_armor",
        ] {
            let path = format!("data/minecraft/tags/damage_type/{tag}.json");
            assert!(generated.iter().any(|generated_path| generated_path == &path));
            let tag_json: Value = serde_json::from_slice(
                &fs::read(resources.join(&path)).unwrap()
            ).unwrap();
            assert!(tag_json["values"].as_array().unwrap().contains(&json!("ported:true_damage")));
        }
        assert!(resources.join("data/ported/damage_type/true_damage.json").is_file());
        assert!(resources.join("data/ported/damage_type/elemental_burn.json").is_file());
    }

    #[test]
    fn detects_true_damage_when_health_is_read_before_the_subtraction() {
        let dir = tempdir().unwrap();
        let source = r#"
            class GenericVitalDamage {
                void apply(LivingEntity target, float reducedDamage) {
                    float oldHealth = target.getHealth();
                    float newHealth = oldHealth - reducedDamage;
                    target.setHealth(newHealth);
                }
            }
        "#;
        fs::write(dir.path().join("GenericVitalDamage.java"), source).unwrap();
        let plan = discover_combat_system(&[dir.path().to_path_buf()]).unwrap();
        assert!(plan.fixed_true_damage);
    }

    #[test]
    fn ignores_normal_health_comparisons() {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("HealthMath.java"),
            "class HealthMath { float compare(LivingEntity e) { return e.getHealth() - e.getMaxHealth(); } }").unwrap();
        assert!(discover_combat_system(&[dir.path().to_path_buf()]).is_none());
    }

    #[test]
    fn recovers_custom_damage_sources_and_death_messages() {
        let dir = tempdir().unwrap();
        let source = r#"
            class SourcedDamage extends DamageSource {
                SourcedDamage(String path) {
                    super("sample." + path);
                }
                String deathMessage() {
                    String baseMsg = "%l$s was scorched";
                    return baseMsg + ", while fleeing %2$s";
                }
            }
            class DamageCatalog {
                Object first = new SourcedDamage("acid_burn");
                Object second = new SourcedDamage("void_touch");
            }
        "#;
        fs::write(dir.path().join("DamageCatalog.java"), source).unwrap();
        let plan = discover_combat_system(&[dir.path().to_path_buf()]).unwrap();
        assert_eq!(plan.damage_types.len(), 2);
        assert_eq!(plan.damage_types[0].registry_name, "acid_burn");
        assert_eq!(plan.damage_types[0].base_message, "%1$s was scorched");
        assert_eq!(plan.damage_types[0].player_message, "%1$s was scorched, while fleeing %2$s");
        assert_eq!(plan.damage_types[1].registry_name, "void_touch");
    }

    #[test]
    fn biome_damage_policy_checks_origin_and_target_independently() {
        let registry = generate_damage_policy_registry_java("com.example.ported", "ported", &[]);
        let damage = generate_combat_damage_java("com.example.ported", "ported");
        assert!(registry.contains("isBiomeDamageAllowed(Level level, BlockPos position"));
        assert!(registry.contains("Collections.disjoint(allowed, classificationSet)"));
        assert!(registry.contains("BIOME_ALLOWLISTS.get(biomeKey)"));
        assert!(damage.contains("attacker.level(), attacker.blockPosition(), damageClasses"));
        assert!(registry.contains("target.level().getBiome(target.blockPosition())"));
        assert!(damage.contains("result.markMissed();"));
    }

    #[test]
    fn fixed_and_potion_true_damage_dispatch_player_hit_reactions_once() {
        let java = generate_combat_damage_java("com.example.ported", "ported");
        assert!(java.contains("dealTrueDamage(result, attacker, target, amount, damageClasses, true)"));
        assert!(java.contains("return dealTrueDamage(result, attacker, target, amount, damageClasses, false)"));
        assert!(java.contains("Collection<String> damageClasses, boolean hitReactionsAlreadyHandled"));
        let dispatch = java.split("if (!hitReactionsAlreadyHandled && target instanceof Player player)")
            .nth(1).unwrap()
            .split("Holder<DamageType> type").next().unwrap();
        assert!(dispatch.contains("LegacyMaxAttackCallbacks.onMaxHealthHit(player, attacker, amount)"));
        assert!(dispatch.contains("LegacyMinionHooks.onMaxHealthHit(player, attacker)"));
        assert_eq!(java.matches("LegacyMaxAttackCallbacks.onMaxHealthHit(player, attacker, amount)").count(), 2);
        assert_eq!(java.matches("LegacyMinionHooks.onMaxHealthHit(player, attacker)").count(), 2);
        assert!(java.contains("return dealTrueDamage(result, attacker, target, potionDecision.amount(), classifications)"));
        let max_health_call = java.find("dealTrueDamage(result, attacker, target, amount, damageClasses, true)").unwrap();
        let fixed_dispatch = java.find("if (!hitReactionsAlreadyHandled && target instanceof Player player)").unwrap();
        assert!(max_health_call < fixed_dispatch);

        // Max-health callbacks are dispatched only after all source-defined
        // validity/reduction gates and before charge/death-save interception.
        let max_health_validation = java.find("if (!result.wasHitValid()) return result;").unwrap();
        let max_health_effect_guard = java.find("if (!effects.allowed())").unwrap();
        let max_health_dispatch = java.find("LegacyMaxAttackCallbacks.onMaxHealthHit(player, attacker, amount)").unwrap();
        let charge_intercept = java.find("HotbarDamageCharge.apply(target, amount)").unwrap();
        let death_save = java.find("HotbarDeathSave.trySave(player, attacker, amount)").unwrap();
        assert!(max_health_validation < max_health_effect_guard);
        assert!(max_health_effect_guard < max_health_dispatch);
        assert!(max_health_dispatch < charge_intercept);
        assert!(charge_intercept < death_save);
        assert!(death_save < max_health_call);

        // A direct fixed/potion true-damage attempt is rejected before callback
        // dispatch when it is invalid, client-side, or already missed.
        let invalid_guard = java.find("if (target == null || target.isRemoved()").unwrap();
        let decision_guard = java.find("if (!decision.allowed())").unwrap();
        let missed_guard = java.find("if (result.wasHitMissed() || amount <= 0.0F)").unwrap();
        let generic_dispatch = java.find("if (!hitReactionsAlreadyHandled && target instanceof Player player)").unwrap();
        let damage_application = java.find("boolean accepted = target.hurt(source, amount)").unwrap();
        assert!(invalid_guard < decision_guard);
        assert!(decision_guard < missed_guard);
        assert!(missed_guard < generic_dispatch);
        assert!(generic_dispatch < damage_application);
    }

    #[test]
    fn melee_post_damage_adapters_are_server_guarded_and_reentry_safe() {
        let true_damage = generate_melee_true_damage_ability_java(
            "com.example.ported", "ported", &[]
        );
        let true_handler = true_damage.split("public static void onLivingDamage")
            .nth(1).unwrap()
            .split("private static void grantKillReward").next().unwrap();
        assert!(true_handler.contains("if (event.getNewDamage() <= 0.0F) return;"));
        assert!(true_handler.contains("target.level().isClientSide || target.getPersistentData().getBoolean(ACTIVE_KEY)"));
        let set_active = true_handler.find("target.getPersistentData().putBoolean(ACTIVE_KEY, true)").unwrap();
        let begin_try = true_handler.find("try {").unwrap();
        let custom_damage = true_handler.find("CombatDamage.dealTrueDamage(").unwrap();
        let cleanup = true_handler.find("finally {").unwrap();
        let clear_active = true_handler.find("target.getPersistentData().remove(ACTIVE_KEY)").unwrap();
        assert!(set_active < begin_try);
        assert!(begin_try < custom_damage);
        assert!(custom_damage < cleanup);
        assert!(cleanup < clear_active);

        let potion = generate_melee_potion_effects_java(
            "com.example.ported", "ported", &[]
        );
        let potion_handler = potion.split("public static void onLivingDamage")
            .nth(1).unwrap();
        assert!(potion_handler.contains("if (target.level().isClientSide) return;"));
        assert!(potion_handler.contains("if (!(source instanceof Player attacker) || event.getSource().getDirectEntity() != attacker) return;"));
        let active_check = potion_handler.find("if (active == null || rule.trueDamagePerEffectLevel() == null) return;").unwrap();
        let remove_effect = potion_handler.find("target.removeEffect(effect)").unwrap();
        let delegated_damage = potion_handler.find("CombatDamage.dealTrueDamage(attacker, target").unwrap();
        assert!(active_check < remove_effect);
        assert!(remove_effect < delegated_damage);
    }

    #[test]
    fn generated_combat_runtime_applies_affine_legacy_hit_effects() {
        let java = generate_combat_damage_java("com.example.ported", "ported");
        assert!(java.contains("modport_legacy_hit_effect_multiplier"));
        assert!(java.contains("modport_legacy_hit_effect_additive"));
        assert!(java.contains("float multiplier = target.getPersistentData().contains"));
        assert!(java.contains("float additive = target.getPersistentData().contains"));
        assert!(java.contains("amount = amount * multiplier + additive;"));
        assert!(java.contains("result.addReduction(beforeReaction - amount)"));
        assert!(java.contains("result.addAmplification(amount - beforeReaction)"));
    }

    #[test]
    fn minion_targets_exclude_immaterial_entities_and_same_owner_pets() {
        let java = generate_owner_reactive_minion_hooks_java(
            "com.example", "lostinfinity", &[], &[], &[]
        );
        let validator = java.split("private static boolean isValidMinionTarget")
            .nth(1).unwrap()
            .split("private static void positionAtPose").next().unwrap();
        assert!(validator.contains("modport_legacy_imax_attack_immune"));
        assert!(validator.contains("candidate instanceof OwnableEntity ownable"));
        assert!(validator.contains("owner.getUUID().equals(ownable.getOwnerUUID())"));
        assert!(validator.contains("player.isCreative() || player.isSpectator()"));
    }

    #[test]
    fn owner_tick_despawns_tracked_minions_when_their_item_is_lost() {
        let java = generate_owner_reactive_minion_hooks_java(
            "com.example", "lostinfinity", &[], &[], &[]
        );
        let owner_tick = java.split("public static void onOwnerTick").nth(1).unwrap()
            .split("private static ItemStack findTrackedStack").next().unwrap();
        assert!(owner_tick.contains("minionData.contains(TRACKED_ITEM_TAG)"));
        assert!(owner_tick.contains("findTrackedStack(player, minion).isEmpty()"));
        assert!(owner_tick.contains("minion.discard()"));
    }

    #[test]
    fn owner_reactive_damage_checks_minions_beyond_the_local_radius() {
        let java = generate_owner_reactive_minion_hooks_java(
            "com.example", "lostinfinity", &[], &[], &[]
        );
        let true_damage = java.split("public static void applyTrueDamageOwnerReactions")
            .nth(1).unwrap()
            .split("public static void applyMaxHealthOwnerReactions").next().unwrap();
        let max_health = java.split("public static void applyMaxHealthOwnerReactions")
            .nth(1).unwrap()
            .split("private static List<Entity> allOwnedMinions").next().unwrap();

        assert!(java.contains("import net.minecraft.server.level.ServerLevel;"));
        let summon = java.split("public static void onSummonItemUse").nth(1).unwrap()
            .split("public static void onOwnerTick").next().unwrap();
        assert!(summon.contains("allOwnedMinions(player)"));
        assert!(true_damage.contains("allOwnedMinions(player)"));
        assert!(max_health.contains("allOwnedMinions(player)"));
        assert!(java.contains("serverLevel.getAllEntities()"));
        // The per-tick follower path keeps its local lookup to avoid scanning
        // every loaded entity for each player tick.
        let owner_tick = java.split("public static void onOwnerTick").nth(1).unwrap()
            .split("private static ItemStack findTrackedStack").next().unwrap();
        assert!(owner_tick.contains("ownedMinions(player)"));
        assert!(!owner_tick.contains("allOwnedMinions(player)"));
    }

    #[test]
    fn discovers_generic_vampyreon_style_player_drain_aura() {
        let source = r#"
            class ItemDrainArmor {
                protected void handleSpecialArmorBonus(EntityPlayer player) {
                    World world = player.world;
                    if (!world.isClientSide && player.ticksExisted % 10 == 0) {
                        int leeched = 0;
                        for (EntityPlayer target : world.getEntitiesWithinAABB(
                            EntityPlayer.class, player.getBoundingBox().inflate(4.0D, 4.0D, 4.0D))) {
                            if (target != player) {
                                ++leeched;
                                IMaxAttack.dealMaxHealth(player, target, 20);
                            }
                        }
                        if (leeched > 0) {
                            player.heal(Math.min((float)leeched * (player.getMaxHealth() / 50.0F),
                                player.getMaxHealth() / 10.0F));
                        }
                    }
                }
            }
        "#;
        let input = NativeArmorSetAuraInput {
            registry_names: vec!["drain_helmet".into(),"drain_chest".into(),"drain_legs".into(),"drain_boots".into()],
            source_texts: vec![source.to_owned()],
        };
        let rules = discover_armor_set_auras(&[input]);
        assert_eq!(rules.len(),1);
        let rule = &rules[0];
        assert!(rule.target_players_only);
        assert_eq!(rule.interval_ticks,10);
        assert_eq!((rule.radius_x,rule.radius_y,rule.radius_z),(4.0,4.0,4.0));
        assert_eq!(rule.damage_divisor_above_threshold,20);
        assert_eq!(rule.health_threshold_fraction,None);
        assert_eq!(rule.heal_per_target_above_fraction,0.02);
        assert_eq!(rule.heal_cap_above_fraction,0.1);
    }

    #[test]
    fn discovers_prime_style_health_scaled_living_entity_drain_aura() {
        let source = r#"
            class ItemEnhancedDrainArmor {
                protected void handleSpecialArmorBonus(Player player) {
                    if (!player.level.isClientSide && player.tickCount % 10 == 0) {
                        boolean belowHalf = player.getHealth() <= player.getMaxHealth() / 2.0F;
                        int leeched = 0;
                        for (LivingEntity target : player.level.getEntitiesOfClass(
                            LivingEntity.class, player.getBoundingBox().inflate(25.0D, 15.0D, 25.0D))) {
                            if (target != player) {
                                ++leeched;
                                IMaxAttack.dealMaxHealth(player, target, belowHalf ? 4 : 8);
                            }
                        }
                        if (leeched > 0) {
                            float healing = Math.min(leeched * (player.getMaxHealth() / (float)(belowHalf ? 20 : 50)),
                                player.getMaxHealth() / (float)(belowHalf ? 2 : 4));
                            player.heal(healing);
                        }
                    }
                }
            }
        "#;
        let input = NativeArmorSetAuraInput {
            registry_names: vec!["prime_helmet".into(),"prime_chest".into(),"prime_legs".into(),"prime_boots".into()],
            source_texts: vec![source.to_owned()],
        };
        let rules = discover_armor_set_auras(&[input]);
        assert_eq!(rules.len(),1);
        let rule = &rules[0];
        assert!(!rule.target_players_only);
        assert_eq!((rule.radius_x,rule.radius_y,rule.radius_z),(25.0,15.0,25.0));
        assert_eq!(rule.damage_divisor_above_threshold,8);
        assert_eq!(rule.damage_divisor_below_threshold,Some(4));
        assert_eq!(rule.health_threshold_fraction,Some(0.5));
        assert_eq!(rule.heal_per_target_above_fraction,0.02);
        assert_eq!(rule.heal_per_target_below_fraction,Some(0.05));
        assert_eq!(rule.heal_cap_above_fraction,0.25);
        assert_eq!(rule.heal_cap_below_fraction,Some(0.5));
    }

    #[test]
    fn recovers_vampyreon_nullified_gate_from_shared_armor_base() {
        let aura_source = r#"
            class ItemVampyreonArmor {
                protected void handleSpecialArmorBonus(EntityPlayer player) {
                    World world = player.world;
                    if (!world.isRemote && player.ticksExisted % 10 == 0) {
                        int leeched = 0;
                        for (EntityPlayer target : world.getEntitiesWithinAABB(
                            EntityPlayer.class, player.getBoundingBox().inflate(4.0D, 4.0D, 4.0D))) {
                            if (target != player) {
                                ++leeched;
                                IMaxAttack.dealMaxHealth(player, target, 20);
                            }
                        }
                        if (leeched > 0) {
                            player.heal(Math.min(leeched * (player.getMaxHealth() / 50.0F),
                                player.getMaxHealth() / 10.0F));
                        }
                    }
                }
            }
        "#;
        let armor_base = r#"
            class ItemLostArmor {
                protected boolean isArmorActive(EntityPlayer player, ItemStack itemStack) {
                    if (player.isPotionActive(PotionInit.NULLIFIED)) return false;
                    if (this.hasFullArmorSet(player) && this.equals(this.getArmorSet().helmet)) {
                        NBTTagCompound tag = itemStack.getTagCompound();
                        if (!tag.hasKey("setBonus") || tag.getBoolean("setBonus")) return true;
                    }
                    return false;
                }
            }
        "#;
        let input = NativeArmorSetAuraInput {
            registry_names: vec!["vampyreon_helmet".into(),"vampyreon_chestplate".into(),
                "vampyreon_leggings".into(),"vampyreon_boots".into()],
            source_texts: vec![aura_source.into(), armor_base.into()],
        };
        let fields = BTreeMap::from([
            ("NULLIFIED".to_owned(), "lostinfinity:nullified".to_owned()),
        ]);
        let rules = discover_armor_set_auras_with_effect_fields(&[input], &fields);
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].blocked_effect_registry_names, vec!["lostinfinity:nullified"]);
        assert_eq!(rules[0].required_helmet_boolean_tag.as_deref(), Some("setBonus"));
        assert!(rules[0].excluded_entity_classes.is_empty());
        assert!(rules[0].particles.is_empty());
    }

    #[test]
    fn recovers_vampyreon_prime_immaterial_exclusion_and_blood_claw_particle_bundle() {
        let source = r#"
            class ItemVampyreonPrimeArmor {
                protected void handleSpecialArmorBonus(EntityPlayer player) {
                    World world = player.world;
                    if (!world.isRemote && player.ticksExisted % 10 == 0) {
                        boolean belowHalf = player.getHealth() <= player.getMaxHealth() / 2.0F;
                        int leeched = 0;
                        for (EntityLivingBase target : world.getEntitiesWithinAABB(
                            EntityLivingBase.class, player.getBoundingBox().inflate(25.0D, 15.0D, 25.0D))) {
                            if (target != player && !(target instanceof EntityImmaterial)) {
                                ++leeched;
                                IMaxAttack.dealMaxHealth(player, target, belowHalf ? 4 : 8);
                                if (world.rand.nextBoolean()) {
                                    CustomParticleConfig config1 = new CustomParticleConfig();
                                    config1.createInstance().setParticle(ParticleInit.CLAW_MARKS)
                                        .setSpread(2.0D, 1.0D, 2.0D).setCount(2).setIgnoreRange(true);
                                    IParticleSpawner.spawnParticle(world, config1, target.field_70165_t,
                                        target.field_70163_u + target.field_70131_O / 2.0F, target.field_70161_v);
                                    CustomParticleConfig config2 = new CustomParticleConfig();
                                    config2.createInstance().setParticle(ParticleInit.BLOOD_DROP)
                                        .setSpread(2.0D, 1.0D, 2.0D).setCount(2).setIgnoreRange(true);
                                    IParticleSpawner.spawnParticle(world, config2, target.field_70165_t,
                                        target.field_70163_u + target.field_70131_O / 2.0F, target.field_70161_v);
                                }
                            }
                        }
                        if (leeched > 0) {
                            float healing = Math.min(leeched * (player.getMaxHealth() / (float)(belowHalf ? 20 : 50)),
                                player.getMaxHealth() / (float)(belowHalf ? 2 : 4));
                            player.heal(healing);
                        }
                    }
                }
            }
        "#;
        let input = NativeArmorSetAuraInput {
            registry_names: vec!["vampyreon_prime_helmet".into(),"vampyreon_prime_chestplate".into(),
                "vampyreon_prime_leggings".into(),"vampyreon_prime_boots".into()],
            source_texts: vec![source.into()],
        };
        let rules = discover_armor_set_auras(&[input]);
        assert_eq!(rules.len(), 1);
        let rule = &rules[0];
        assert!(!rule.target_players_only);
        assert_eq!(rule.excluded_entity_classes, vec!["EntityImmaterial"]);
        assert_eq!(rule.particle_chance_denominator, 2);
        assert_eq!(rule.particles.len(), 2);
        for particle in &rule.particles {
            assert_eq!(particle.count, 2);
            assert_eq!((particle.spread_x, particle.spread_y, particle.spread_z), (2.0, 1.0, 2.0));
            assert_eq!(particle.target_height_offset_fraction, 0.5);
            assert!(particle.ignore_range);
        }
        assert_eq!(rule.particles[0].registry_name, "claw_marks");
        assert_eq!(rule.particles[1].registry_name, "blood_drop");
    }

    #[test]
    fn recovers_equipment_reduction_and_full_set_bonuses_from_generic_source() {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("VitalityResolver.java"), r#"
            abstract class LegacyArmorPiece {
                public abstract boolean isPrimeSet();
            }
            class VitalityResolver {
                float scaleIncomingStrike(Player target, float damage) {
                    float multiplier = 1.0F;
                    boolean hasPrime = false;
                    for (ItemStack stack : target.getArmorInventoryList()) {
                        if (stack.getItem() instanceof LegacyArmorPiece) {
                            multiplier -= 0.02F;
                            if (((LegacyArmorPiece) stack.getItem()).isPrimeSet()) {
                                hasPrime = true;
                            }
                        }
                    }
                    if (ArmorCatalog.hasCompleteSet(target)) {
                        if (hasPrime) multiplier -= 0.22F;
                        else multiplier -= 0.07F;
                    }
                    multiplier = Math.max(multiplier, 0.2F);
                    return damage * multiplier;
                }
            }
            class EnhancedArmorPiece extends LegacyArmorPiece {
                public boolean isPrimeSet() { return true; }
            }
            class StandardArmorPiece extends LegacyArmorPiece {
                public boolean isPrimeSet() { return false; }
            }
            class FiltrationMask extends VanillaArmor {
                public boolean isPrimeSet() { return false; }
            }
        "#).unwrap();

        let sets = vec![
            NativeArmorSetReductionInput {
                registry_names: vec![
                    "enhanced_helmet".into(), "enhanced_chestplate".into(),
                    "enhanced_leggings".into(), "enhanced_boots".into(),
                ],
                piece_classes: vec!["EnhancedArmorPiece".into(); 4],
            },
            NativeArmorSetReductionInput {
                registry_names: vec![
                    "standard_helmet".into(), "standard_chestplate".into(),
                    "standard_leggings".into(), "standard_boots".into(),
                ],
                piece_classes: vec!["StandardArmorPiece".into(); 4],
            },
            NativeArmorSetReductionInput {
                registry_names: vec!["partial_helmet".into(), "partial_boots".into()],
                piece_classes: vec!["StandardArmorPiece".into(); 2],
            },
            NativeArmorSetReductionInput {
                registry_names: vec!["filtration_mask".into()],
                piece_classes: vec!["FiltrationMask".into()],
            },
        ];
        let plan = discover_equipment_damage_reduction(&[dir.path().to_path_buf()], &BTreeMap::new(), &sets)
            .expect("source-backed armor reducer should be discovered");
        assert!((plan.per_piece_reduction - 0.02).abs() < 0.00001);
        assert!((plan.normal_set_bonus - 0.07).abs() < 0.00001);
        assert!((plan.enhanced_set_bonus - 0.22).abs() < 0.00001);
        assert!((plan.minimum_multiplier - 0.2).abs() < 0.00001);
        assert_eq!(plan.armor_piece_ids.len(), 10);
        assert!(!plan.armor_piece_ids.contains(&"filtration_mask".to_owned()));
        assert!(plan.enhanced_piece_ids.contains(&"enhanced_helmet".to_owned()));
        assert_eq!(plan.armor_sets.len(), 2);
        assert!(plan.armor_sets.iter().all(|set| set.registry_names.len() == 4));

        let java = generate_equipment_damage_reduction_java(
            "com.example.ported", "ported", Some(&plan)
        );
        assert!(java.contains("PER_PIECE = 0.02F"));
        assert!(java.contains("NORMAL_SET_BONUS = 0.07F"));
        assert!(java.contains("ENHANCED_SET_BONUS = 0.22F"));
        assert!(java.contains("MINIMUM_MULTIPLIER = 0.2F"));
        assert!(java.contains("worn.stream().anyMatch(ENHANCED_PIECES::contains)"));
        assert!(java.contains("worn.containsAll(rule.pieces())"));
    }

    #[test]
    fn discovers_lis_dusk_of_eternity_harmful_potion_cleanup_from_source() {
        let items = vec![
            NativeHeldItemReductionInput {
                registry_name: "dawn_of_eternity".into(),
                class_name: "ItemDawnOfEternity".into(),
                source_text: "class ItemDawnOfEternity extends ItemSword {}".into(),
            },
            NativeHeldItemReductionInput {
                registry_name: "dusk_of_eternity".into(),
                class_name: "ItemDuskOfEternity".into(),
                source_text: r#"
                    class ItemDuskOfEternity extends ItemSword implements IHitReactive, IPotionReactive {
                        private int getMode(ItemStack stack) {
                            if (!stack.hasTagCompound()) stack.setTagCompound(new NBTTagCompound());
                            return stack.getTagCompound().func_74762_e("mode_data");
                        }
                        private boolean isPaired(EntityLivingBase player, EnumHand other) {
                            return player.func_184586_b(other).func_77973_b() instanceof ItemDawnOfEternity;
                        }
                        private boolean isProjectile(Entity entity) {
                            return entity instanceof EntityThrowable || entity instanceof EntityArrow
                                || entity instanceof EntityFireball || entity instanceof EntityShulkerBullet;
                        }
                        public void hitReaction(EntityPlayer player, Entity attacker, float damage, ItemStack stack) {
                            if (!player.field_70170_p.field_72995_K) {
                                if (player.func_184586_b(EnumHand.OFF_HAND) == stack) {
                                    if (this.getMode(stack) == 1) {
                                        if (this.isPaired(player, EnumHand.MAIN_HAND)) {
                                            for (Entity entity : player.field_70170_p.func_72872_a(Entity.class,
                                                player.func_174813_aQ().func_72314_b((double)10.0F, (double)5.0F, (double)10.0F))) {
                                                if (this.isProjectile(entity) && entity != attacker) entity.func_70106_y();
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        private boolean isBadPotion(Potion potion) {
                            return potion.func_76398_f() || potion instanceof PotionBasic
                                && ((PotionBasic)potion).negativeLostEffect();
                        }
                        public void potionAddReaction(EntityPlayer player, ItemStack stack, EnumHand hand,
                            PotionEffect newEffect, PotionEffect prevEffect) {
                            if (hand == EnumHand.OFF_HAND) {
                                if (this.getMode(stack) == 0) {
                                    if (this.isPaired(player, EnumHand.MAIN_HAND)) {
                                        Potion newPotion = newEffect.func_188419_a();
                                        if (this.isBadPotion(newPotion)) {
                                            List<Potion> removed = new ArrayList();
                                            for(PotionEffect effect : player.func_70651_bq()) {
                                                Potion potion = effect.func_188419_a();
                                                if (this.isBadPotion(potion)) removed.add(potion);
                                            }
                                            if (!removed.isEmpty()) {
                                                player.func_184589_d((Potion)removed.get(player.field_70170_p.field_73012_v.nextInt(removed.size())));
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                "#.into(),
            },
            NativeHeldItemReductionInput {
                registry_name: "unpaired_decoy".into(),
                class_name: "UnrelatedReactiveItem".into(),
                source_text: r#"
                    class UnrelatedReactiveItem extends Item implements IPotionReactive {
                        public void potionAddReaction(Player player, ItemStack stack, EnumHand hand,
                            PotionEffect newEffect, PotionEffect prevEffect) {
                            player.removePotionEffect(newEffect.getPotion());
                        }
                    }
                "#.into(),
            },
        ];
        let (rules, warnings) = discover_potion_add_reactions(&items);
        assert_eq!(rules.len(), 1, "{rules:?}");
        assert_eq!(rules[0].registry_name, "dusk_of_eternity");
        assert_eq!(rules[0].paired_item_registry_name, "dawn_of_eternity");
        assert_eq!(rules[0].mode_tag, "mode_data");
        assert_eq!(rules[0].required_mode, 0);
        assert!(rules[0].requires_offhand);
        assert!(rules[0].incoming_effect_must_be_negative);
        assert!(rules[0].remove_random_negative_effect);
        assert_eq!(warnings.len(), 1, "{warnings:?}");

        // The same Dusk item also has a mode-1 paired-hand projectile ward.
        let (projectile_wards, cooldown_rules, hit_warnings) =
            discover_max_attack_item_hit_reactions(&items);
        assert_eq!(projectile_wards.len(), 1, "{projectile_wards:?} {hit_warnings:?}");
        assert_eq!(projectile_wards[0].registry_name, "dusk_of_eternity");
        assert_eq!(projectile_wards[0].paired_item_registry_name, "dawn_of_eternity");
        assert_eq!(projectile_wards[0].mode_tag, "mode_data");
        assert_eq!(projectile_wards[0].required_mode, 1);
        assert_eq!(projectile_wards[0].radius_x, 10.0);
        assert_eq!(projectile_wards[0].radius_y, 5.0);
        assert_eq!(projectile_wards[0].radius_z, 10.0);
        assert!(hit_warnings.iter().all(|warning| !warning.contains("ItemDuskOfEternity")));
        let hit_java = generate_max_attack_item_hit_reactions_java(
            "com.example", "ported", &projectile_wards, &cooldown_rules
        );
        assert!(hit_java.contains("new ProjectileWardRule"));
        assert!(hit_java.contains("10D, 5D, 10D"));
        assert!(hit_java.contains("projectile.discard()"));

        let java = crate::targets::neoforge::v1_21_1::runtime::potion_reactions::generate_potion_reactive_callbacks_java(
            "com.example", "ported", &rules
        );
        assert!(java.contains("MobEffectEvent.Added"));
        assert!(java.contains("event.getEffectInstance()"));
        assert!(java.contains("MobEffectCategory.HARMFUL"));
        assert!(java.contains("negativeLostEffect"));
        assert!(java.contains("player.getOffhandItem()"));
        assert!(java.contains("player.getMainHandItem()"));
        assert!(java.contains("data.getInt(rule.modeTag())"));
        assert!(java.contains("\"mode_data\""));
        assert!(java.contains("player.removeEffect(selected.getEffect())"));
    }

    #[test]
    fn discovers_health_dependent_held_item_reducers_without_item_name_rules() {
        let items = vec![
            NativeHeldItemReductionInput {
                registry_name: "quantum_shield".into(),
                class_name: "ItemQuantumShield".into(),
                source_text: r#"
                    public class ItemQuantumShield extends Item implements IMaxReducible {
                        public float reduceMaxDamage(Player player, boolean main, float damage, float reductionMultiplier, ItemStack stack) {
                            float newMulti;
                            if (player.getHealth() > player.getMaxHealth() / 2.0F) {
                                newMulti = reductionMultiplier - 0.2F;
                            } else {
                                newMulti = reductionMultiplier - 0.5F;
                            }
                            return newMulti;
                        }
                    }
                "#.into(),
            },
            NativeHeldItemReductionInput {
                registry_name: "acoustic_ward".into(),
                class_name: "ItemAcousticWard".into(),
                source_text: r#"
                    public class ItemAcousticWard extends Item implements IMaxReducible {
                        public float reduceMaxDamage(Player player, boolean main, float damage, float reductionMultiplier, ItemStack stack) {
                            float newMulti;
                            if (player.getHealth() > player.getMaxHealth() / 3.0F) {
                                newMulti = reductionMultiplier - 0.1F;
                            } else {
                                newMulti = reductionMultiplier - 0.5F;
                            }
                            return newMulti;
                        }
                        public void func_77624_a(ItemStack stack, World world, List<String> tooltip, ITooltipFlag flags) {
                            tooltip.add("Provides immunity to sonic attacks.");
                        }
                    }
                "#.into(),
            },
            NativeHeldItemReductionInput {
                registry_name: "generic_ward".into(),
                class_name: "ItemSonicShield".into(),
                source_text: r#"
                    public class ItemSonicShield extends Item implements IMaxReducible {
                        public float reduceMaxDamage(Player player, boolean main, float damage, float reductionMultiplier, ItemStack stack) {
                            return reductionMultiplier - 0.1F;
                        }
                    }
                "#.into(),
            },
            NativeHeldItemReductionInput {
                registry_name: "iron_tower".into(),
                class_name: "ItemIronTower".into(),
                source_text: r#"
                    public class ItemIronTower extends Item implements IMaxReducible {
                        public float reduceMaxDamage(Player player, boolean main, float damage, float reductionMultiplier, ItemStack stack) {
                            return reductionMultiplier - 0.3F;
                        }
                        public float trueReduceMaxDamage(Player player, boolean main, float damage, float reductionMultiplier, ItemStack stack) {
                            return reductionMultiplier - 0.15F;
                        }
                    }
                "#.into(),
            },
            NativeHeldItemReductionInput {
                registry_name: "arc_of_the_forbidden".into(),
                class_name: "ItemArcOfTheForbidden".into(),
                source_text: r#"
                    public class ItemArcOfTheForbidden extends ItemCooldown implements IMaxReducible {
                        public float reduceMaxDamage(Player player, boolean main, float damage, float reductionMultiplier, ItemStack stack) {
                            float newMulti = reductionMultiplier;
                            if (this.showDurabilityBar(stack)) newMulti = reductionMultiplier - 0.25F;
                            return newMulti;
                        }
                    }
                "#.into(),
            },
        ];
        let rules = discover_held_item_reductions(&items);
        assert_eq!(rules.len(), 5);
        let quantum = rules.iter().find(|rule| rule.registry_name == "quantum_shield").unwrap();
        assert!((quantum.health_threshold_fraction.unwrap() - 0.5).abs() < 0.00001);
        assert!((quantum.above_threshold_reduction - 0.2).abs() < 0.00001);
        assert!((quantum.at_or_below_threshold_reduction - 0.5).abs() < 0.00001);
        let sonic = rules.iter().find(|rule| rule.registry_name == "acoustic_ward").unwrap();
        assert!((sonic.health_threshold_fraction.unwrap() - (1.0 / 3.0)).abs() < 0.00001);
        assert_eq!(sonic.damage_type_immunities, vec!["minecraft:sonic_boom"]);
        let name_only = rules.iter().find(|rule| rule.registry_name == "generic_ward").unwrap();
        assert!(name_only.damage_type_immunities.is_empty());
        let tower = rules.iter().find(|rule| rule.registry_name == "iron_tower").unwrap();
        assert!(tower.health_threshold_fraction.is_none());
        assert!((tower.above_threshold_reduction - 0.3).abs() < 0.00001);
        assert!((tower.true_damage_reduction.unwrap() - 0.15).abs() < 0.00001);
        let arc = rules.iter().find(|rule| rule.registry_name == "arc_of_the_forbidden").unwrap();
        assert!(arc.health_threshold_fraction.is_none());
        assert_eq!(arc.above_threshold_reduction, 0.0);
        assert_eq!(arc.at_or_below_threshold_reduction, 0.0);
        assert!((arc.cooldown_visible_reduction.unwrap() - 0.25).abs() < 0.00001);
        let arc_plan = merge_held_item_reductions(None, vec![arc.clone()]).unwrap();
        let arc_java = generate_equipment_damage_reduction_java(
            "com.example", "lostinfinity", Some(&arc_plan)
        );
        assert!(arc_java.contains("new HeldRule"));
        assert!(arc_java.contains("0.25F"));
        assert!(arc_java.contains("held.getItem().isBarVisible(held)"));
        assert!(arc_java.contains("rule.cooldownVisibleReduction()"));
    }

    #[test]
    fn discovers_reflected_mitigation_from_nullable_item_hooks() {
        let items = vec![
            NativeHeldItemReductionInput {
                registry_name: "field_reflector".to_owned(),
                class_name: "ItemFieldReflector".to_owned(),
                source_text: r#"
                    class ItemFieldReflector extends Item implements IMaxNullable {
                        public float nullableReaction(Player player, boolean isMainHand,
                            float originalDamage, float newDamage, ItemStack stack) {
                            float mitigated_damage = originalDamage - newDamage;
                            for (LivingEntity creature : player.level().getEntitiesOfClass(
                                LivingEntity.class, player.getBoundingBox().inflate(18.0))) {
                                if (!creature.getUUID().equals(player.getUUID())) {
                                    CombatDamage.dealTrueDamage(player, creature, mitigated_damage);
                                }
                            }
                            return newDamage;
                        }
                    }
                "#.to_owned(),
            },
            NativeHeldItemReductionInput {
                registry_name: "stored_damage_guard".to_owned(),
                class_name: "ItemStoredDamageGuard".to_owned(),
                source_text: r#"
                    class ItemStoredDamageGuard extends Item implements IMaxNullable {
                        public float nullableReaction(Player player, boolean isMainHand,
                            float originalDamage, float newDamage, ItemStack stack) {
                            float stored = stack.getTag().getFloat("stored_damage");
                            return Math.max(0.0F, newDamage - stored);
                        }
                    }
                "#.to_owned(),
            },
        ];
        let rules = discover_held_item_reactions(&items);
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].registry_name, "field_reflector");
        assert!((rules[0].reflected_damage_radius - 18.0).abs() < 0.00001);
        let plan = merge_held_item_reactions(None, rules).unwrap();
        let java = generate_equipment_damage_reduction_java(
            "com.example.ported", "ported", Some(&plan)
        );
        assert!(java.contains("ReactionRule"));
        assert!(java.contains("applyHeldItemReactions(player, damage, adjusted, false)"));
        assert!(java.contains("applyHeldItemReactions(player, damage, adjusted, true)"));
        assert!(java.contains("player.getBoundingBox().inflate(radius)"));
        assert!(java.contains("CombatDamage.dealTrueDamage(player, nearby, mitigatedDamage)"));
        assert!(java.contains("public static float applyTrueDamage"));
    }

    #[test]
    fn recovers_true_nullable_reflection_as_a_separate_true_damage_callback() {
        let items = vec![NativeHeldItemReductionInput {
            registry_name: "true_reflector".to_owned(),
            class_name: "ItemTrueReflector".to_owned(),
            source_text: r#"
                class ItemTrueReflector extends Item implements IMaxNullable {
                    public float trueNullableReaction(Player player, boolean isMainHand,
                        float originalDamage, float newDamage, ItemStack stack, DamageResult result) {
                        float mitigated = originalDamage - newDamage;
                        for (LivingEntity nearby : player.level().getEntitiesOfClass(
                            LivingEntity.class, player.getBoundingBox().inflate(12.0D))) {
                            if (!nearby.getUUID().equals(player.getUUID())) {
                                CombatDamage.dealTrueDamage(player, nearby, mitigated);
                            }
                        }
                        return newDamage;
                    }
                }
            "#.to_owned(),
        }];
        let rules = discover_held_item_reactions(&items);
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].registry_name, "true_reflector");
        assert_eq!(rules[0].reflected_damage_radius, 0.0);
        assert_eq!(rules[0].true_damage_reflected_damage_radius, Some(12.0));

        let plan = merge_held_item_reactions(None, rules).unwrap();
        let java = generate_equipment_damage_reduction_java(
            "com.example.ported", "ported", Some(&plan)
        );
        assert!(java.contains("new ReactionRule(ResourceLocation.fromNamespaceAndPath(\"ported\", \"true_reflector\"), 0.0F, 12.0F)"));
        assert!(java.contains("rule.trueDamageRadius()"));
        assert!(java.contains("if (trueDamage && rule.trueDamageRadius() > 0.0F)"));
        assert!(java.contains("if (rule.radius() > 0.0F)"));
        assert!(java.contains("reflectMitigatedDamage(player, mitigatedDamage, rule.radius())"));
        assert!(java.contains("applyHeldItemReactions(player, damage, adjusted, true)"));
    }

    #[test]
    fn discovers_expiring_bound_attacker_restrictions_from_item_storage() {
        let items = vec![NativeHeldItemReductionInput {
            registry_name: "lostinfinity:bound_seal".to_owned(),
            class_name: "ItemBoundSeal".to_owned(),
            source_text: r#"
                class ItemBoundSeal extends Item {
                    void onKill(Entity killed) {
                        int killedId = killed.func_145782_y();
                    }
                    void bind(Entity entity, ItemStack stack) {
                        int id = entity.func_145782_y();
                        NBTTagCompound compound = stack.getTag();
                        compound.func_74768_a("id1", id);
                        compound.func_74772_a("time1", System.currentTimeMillis());
                        compound.func_74768_a("id2", id);
                        compound.func_74772_a("time2", System.currentTimeMillis());
                        compound.func_74768_a("id3", id);
                        compound.func_74772_a("time3", System.currentTimeMillis());
                    }
                    boolean blocks(Entity attacker, NBTTagCompound compound) {
                        int attackerId = attacker.func_145782_y();
                        return attackerId == compound.func_74762_e("id1")
                            && System.currentTimeMillis() < compound.func_74763_f("time1") + 30000L;
                    }
                }
            "#.to_owned(),
        }];
        let rules = discover_bound_target_damage_restrictions(&items);
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].registry_name, "bound_seal");
        assert_eq!(rules[0].entity_id_tags, vec!["id1", "id2", "id3"]);
        assert_eq!(rules[0].timestamp_tags, vec!["time1", "time2", "time3"]);
        assert_eq!(rules[0].expiry_millis, 30_000);

        let plan = merge_bound_target_damage_restrictions(None, rules).unwrap();
        let java = generate_equipment_damage_reduction_java(
            "com.example.ported", "ported", Some(&plan)
        );
        assert!(java.contains("BOUND_TARGET_RESTRICTIONS = List.of("));
        assert!(java.contains("attacker.getId()"));
        assert!(java.contains("now < data.getLong(rule.timestampTags().get(pair)) + rule.windowMillis()"));
        assert!(java.contains("result.markInvalid()"));
    }

    #[test]
    fn recovers_dusk_style_offhand_paired_projectile_ward_from_i_hit_reactive() {
        let items = vec![
            NativeHeldItemReductionInput {
                registry_name: "dusk_of_eternity".to_owned(),
                class_name: "ItemDuskOfEternity".to_owned(),
                source_text: r#"
                    class ItemDuskOfEternity extends Item implements IHitReactive {
                        void hitReaction(EntityPlayer player, Entity attacker, float damage, ItemStack stack) {
                            if (!player.world.isRemote) {
                                if (player.getHeldItemOffhand() == stack) {
                                    if (this.getMode(stack) == 1) {
                                        if (this.isPaired(player, EnumHand.MAIN_HAND)) {
                                            for (Entity entity : player.world.getEntities(
                                                Entity.class, player.getBoundingBox().grow(10.0D, 5.0D, 10.0D))) {
                                                if (this.isProjectile(entity) && entity != attacker) entity.func_70106_y();
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        int getMode(ItemStack stack) { return stack.getTagCompound().getInteger("mode_data"); }
                        boolean isProjectile(Entity entity) {
                            return entity instanceof EntityThrowable || entity instanceof EntityArrow
                                || entity instanceof EntityFireball || entity instanceof EntityShulkerBullet;
                        }
                        boolean isPaired(EntityLivingBase player, EnumHand other) {
                            return player.getHeldItem(other).getItem() instanceof ItemDawnOfEternity;
                        }
                    }
                "#.to_owned(),
            },
            NativeHeldItemReductionInput {
                registry_name: "dawn_of_eternity".to_owned(),
                class_name: "ItemDawnOfEternity".to_owned(),
                source_text: "class ItemDawnOfEternity extends Item {}".to_owned(),
            },
        ];
        let (projectiles, cooldowns, warnings) = discover_max_attack_item_hit_reactions(&items);
        assert_eq!(projectiles.len(), 1);
        assert_eq!(projectiles[0].registry_name, "dusk_of_eternity");
        assert_eq!(projectiles[0].paired_item_registry_name, "dawn_of_eternity");
        assert_eq!(projectiles[0].mode_tag, "mode_data");
        assert_eq!(projectiles[0].required_mode, 1);
        assert_eq!((projectiles[0].radius_x, projectiles[0].radius_y, projectiles[0].radius_z), (10.0, 5.0, 10.0));
        let java = generate_max_attack_item_hit_reactions_java("com.example", "ported", &projectiles, &cooldowns);
        assert!(java.contains("player.getOffhandItem()"));
        assert!(java.contains("player.getMainHandItem()"));
        assert!(java.contains("new ProjectileWardRule(ResourceLocation.fromNamespaceAndPath(\"ported\", \"dusk_of_eternity\"), ResourceLocation.fromNamespaceAndPath(\"ported\", \"dawn_of_eternity\"), \"mode_data\", 1, 10D, 5D, 10D)"));
        assert!(java.contains("Projectile.class, player.getBoundingBox().inflate(rule.radiusX(), rule.radiusY(), rule.radiusZ())"));
        assert!(java.contains("projectile != attacker"));
        assert!(warnings.is_empty());
    }

    #[test]
    fn recovers_iron_tower_style_hotbar_cooldown_acceleration() {
        let items = vec![
            NativeHeldItemReductionInput {
                registry_name: "iron_tower".to_owned(),
                class_name: "ItemIronTower".to_owned(),
                source_text: r#"
                    class ItemIronTower extends Item implements IHitReactive {
                        void hitReaction(EntityPlayer player, Entity attacker, float damage, ItemStack stack) {
                            if (damage > 0.0F) {
                                for (int i = 0; i <= 8; ++i) {
                                    ItemStack hotbar = player.inventory.getStackInSlot(i);
                                    if (hotbar.getItem() instanceof ICooldown) {
                                        Item item = hotbar.getItem();
                                        if (item.showDurabilityBar(hotbar)) {
                                            long storedTime = hotbar.getTagCompound().getLong("lastUse");
                                            long currentTime = System.currentTimeMillis();
                                            double barProgress = 1.0F - item.getDurabilityForDisplay(hotbar);
                                            long passedTime = currentTime - storedTime;
                                            int originalCD = (int)((double)passedTime / barProgress);
                                            int cooldownReduction = (int)((double)originalCD * 0.3);
                                            long replaceLong = storedTime - (long)cooldownReduction;
                                            hotbar.getTagCompound().putLong("lastUse", replaceLong);
                                        }
                                    }
                                }
                            }
                        }
                    }
                "#.to_owned(),
            },
            NativeHeldItemReductionInput {
                registry_name: "cool_blade".to_owned(),
                class_name: "CoolBlade".to_owned(),
                source_text: r#"
                    class CoolBlade extends ItemCooldown {
                        protected int getCooldown() { return 4000; }
                    }
                "#.to_owned(),
            },
        ];
        let (projectiles, cooldowns, warnings) = discover_max_attack_item_hit_reactions(&items);
        assert!(projectiles.is_empty());
        assert_eq!(cooldowns.len(), 1);
        assert_eq!(cooldowns[0].registry_name, "iron_tower");
        assert_eq!(cooldowns[0].acceleration_fraction, 0.3f32);
        assert_eq!(cooldowns[0].cooldown_items.len(), 1);
        assert_eq!(cooldowns[0].cooldown_items[0].registry_name, "cool_blade");
        assert_eq!(cooldowns[0].cooldown_items[0].cooldown_millis, 4000);
        let java = generate_max_attack_item_hit_reactions_java("com.example", "ported", &projectiles, &cooldowns);
        assert!(java.contains("new CooldownItemRule(ResourceLocation.fromNamespaceAndPath(\"ported\", \"cool_blade\"), 4000L, false)"));
        assert!(java.contains("Math.floor(maxDelay * (double)rule.fraction())"));
        assert!(warnings.is_empty());
    }

    #[test]
    fn recovers_owner_reactive_minions_and_summon_links_from_compiled_classes() {
        let temp = tempdir().unwrap();
        let minion_path = temp.path().join("EntityGuardian.class");
        let item_path = temp.path().join("ItemGuardianToken.class");
        fs::write(&minion_path, compiled_owner_reactive_minion_fixture()).unwrap();
        fs::write(&item_path, compiled_owner_reactive_summon_item_fixture()).unwrap();
        let class_files = BTreeMap::from([
            ("EntityGuardian".to_owned(), minion_path),
            ("ItemGuardianToken".to_owned(), item_path),
        ]);
        let entities = vec![NativeHeldItemReductionInput {
            registry_name: "entity_guardian".to_owned(),
            class_name: "EntityGuardian".to_owned(),
            source_text: String::new(),
        }];
        let items = vec![NativeHeldItemReductionInput {
            registry_name: "guardian_token".to_owned(),
            class_name: "ItemGuardianToken".to_owned(),
            source_text: String::new(),
        }];

        let (minions, summons, warnings) = discover_owner_reactive_minions_with_classes(
            &[], &entities, &items, &class_files
        );
        assert_eq!(minions.len(), 1);
        assert!(minions[0].owner_reactive);
        assert_eq!(minions[0].maximum_lives, 6);
        assert_eq!(minions[0].initial_lives, 1);
        assert_eq!(summons.len(), 1);
        assert_eq!(summons[0].item_registry_name, "guardian_token");
        assert_eq!(summons[0].entity_registry_name, "entity_guardian");
        assert_eq!(summons[0].initial_lives, 2);
        assert_eq!(summons[0].cooldown_millis, 40);
        assert!(warnings.is_empty(), "{warnings:?}");
    }

    #[test]
    fn recovers_separate_max_health_owner_reactive_life_callback() {
        let entities = vec![NativeHeldItemReductionInput {
            registry_name: "owner_guard".to_owned(),
            class_name: "EntityOwnerGuard".to_owned(),
            source_text: r#"
                class EntityOwnerGuard extends EntityMinion implements IOwnerReactive {
                    private static final int MAX_LIVES = 4;
                    public void maxHealthDamageEffect(Entity attacker, CustomDamageResult result) {
                        result.setHitMissed();
                        this.removeLives(1);
                        if (this.getLives() <= 0) this.setDead();
                    }
                }
            "#.to_owned(),
        }];
        let (minions, summons, warnings) = discover_owner_reactive_minions(&entities, &[]);
        assert_eq!(minions.len(), 1);
        assert!(!minions[0].owner_reactive);
        assert!(minions[0].max_health_reactive);
        assert_eq!(minions[0].maximum_lives, 4);
        assert!(summons.is_empty());
        assert!(warnings.is_empty());

        let java = generate_owner_reactive_minion_hooks_java(
            "com.example", "ported", &minions, &summons, &[]
        );
        assert!(java.contains("boolean maxHealthReactive"));
        assert!(java.contains("rule.maxHealthReactive()"));
        assert!(java.contains("applyMaxHealthOwnerReactions"));
        assert!(java.contains("result.markMissed()"));
    }

    #[test]
    fn owner_reactive_minion_loses_a_life_and_cancels_true_damage() {
        let entities = vec![NativeHeldItemReductionInput {
            registry_name: "aura_of_allegiance".to_owned(),
            class_name: "EntityAuraOfAllegiance".to_owned(),
            source_text: r#"
                class EntityAuraOfAllegiance extends EntityMinion implements IOwnerReactive {
                    private static final int MAX_LIVES = 6;
                    protected void livingUpdate() {
                        EntityPlayer owner = this.getOwner();
                        if (owner != null) this.updatePosition();
                    }
                    protected void updatePosition() {
                        this.setLocationAndAngles(this.owner.posX, this.owner.posY + 1.0F, this.owner.posZ, 0.0F, 0.0F);
                    }
                    public void setLives(int lives) { this.data.set(LIVES, MathHelper.clamp(lives, 0, 6)); }
                    public int getLives() { return this.data.get(LIVES); }
                    public void removeLives(int lives) { this.setLives(this.getLives() - lives); }
                    public void trueDamageEffect(Entity attacker, CustomDamageResult result) {
                        result.setHitMissed();
                        this.removeLives(1);
                        if (this.getLives() <= 0) this.setDead();
                    }
                    protected void entityInit() { this.data.set(LIVES, 1); }
                }
            "#.to_owned(),
        }];
        let items = vec![NativeHeldItemReductionInput {
            registry_name: "aura_of_allegiance".to_owned(),
            class_name: "ItemAuraOfAllegiance".to_owned(),
            source_text: r#"
                class ItemAuraOfAllegiance extends ItemCooldown implements ISummon {
                    public ActionResult<ItemStack> onItemRightClick(World worldIn, EntityPlayer playerIn,
                        EnumHand handIn) {
                        ItemStack stack = playerIn.getHeldItem(handIn);
                        if (!worldIn.isRemote) {
                            EntityAuraOfAllegiance aura = new EntityAuraOfAllegiance(worldIn);
                            aura.setOwner(playerIn);
                            aura.setLives(2);
                            worldIn.spawnEntity(aura);
                        }
                        this.startCooldown(stack);
                        return super.onItemRightClick(worldIn, playerIn, handIn);
                    }
                    protected int getCooldown() { return 4000; }
                }
            "#.to_owned(),
        }];
        let (minions, summons, warnings) = discover_owner_reactive_minions(&entities, &items);
        assert_eq!(minions.len(), 1);
        assert_eq!(minions[0].maximum_lives, 6);
        assert_eq!(minions[0].initial_lives, 1);
        assert!(minions[0].follows_owner);
        assert_eq!(summons.len(), 1);
        assert_eq!(summons[0].entity_registry_name, "aura_of_allegiance");
        assert_eq!(summons[0].initial_lives, 2);
        assert_eq!(summons[0].cooldown_millis, 4000);
        assert!(warnings.is_empty());

        let java = generate_owner_reactive_minion_hooks_java("com.example", "ported", &minions, &summons, &[]);
        assert!(java.contains("modport_legacy_minion_owner"));
        assert!(java.contains("result.markMissed()"));
        assert!(java.contains("Math.max(0, currentLives - 1)"));
        assert!(java.contains(r#"new SummonRule(ResourceLocation.fromNamespaceAndPath("ported", "aura_of_allegiance"), ResourceLocation.fromNamespaceAndPath("ported", "aura_of_allegiance"),"#));
        assert!(java.contains("itemData.putLong(\"lastUse\", now)"));
    }

    #[test]
    fn recovers_andromeda_despawn_when_reused_during_cooldown() {
        let entities = vec![
            NativeHeldItemReductionInput {
                registry_name: "andromeda_controller".into(),
                class_name: "EntityAndromedaController".into(),
                source_text: "class EntityAndromedaController extends EntityMinion {}".into(),
            },
            NativeHeldItemReductionInput {
                registry_name: "abyssal_crabulon".into(),
                class_name: "EntityAbyssalCrabulon".into(),
                source_text: "class EntityAbyssalCrabulon extends EntityMinion {}".into(),
            },
        ];
        let items = vec![
            NativeHeldItemReductionInput {
                registry_name: "andromeda".into(),
                class_name: "ItemAndromeda".into(),
                source_text: r#"
                    class ItemAndromeda extends ItemCooldown implements ISummon {
                        ActionResult func_77659_a(World world, EntityPlayer player, EnumHand hand) {
                            ItemStack stack = player.getHeldItem(hand);
                            if (!this.showDurabilityBar(stack)) {
                                if (!world.field_72995_K) {
                                    this.despawnPrevious(player);
                                    EntityAndromedaController andromeda = new EntityAndromedaController(world);
                                    andromeda.setOwner(player);
                                    andromeda.setHand(hand);
                                    andromeda.setLastSlot(player.inventory.currentItem);
                                    andromeda.setTrackedItemStack(stack);
                                    world.spawnEntity(andromeda);
                                }
                                this.startCooldown(stack);
                            } else if (!world.field_72995_K) {
                                this.despawnPrevious(player);
                            }
                            return super.func_77659_a(world, player, hand);
                        }
                        protected int getCooldown() { return 5000; }
                    }
                "#.into(),
            },
            NativeHeldItemReductionInput {
                registry_name: "abyssal_lantern".into(),
                class_name: "ItemAbyssalLantern".into(),
                source_text: r#"
                    class ItemAbyssalLantern extends ItemCooldown implements ISummon {
                        ActionResult func_77659_a(World world, EntityPlayer player, EnumHand hand) {
                            ItemStack stack = player.getHeldItem(hand);
                            if (!this.showDurabilityBar(stack)) {
                                if (!world.field_72995_K) {
                                    this.despawnPrevious(player);
                                    EntityAbyssalCrabulon crab = new EntityAbyssalCrabulon(world);
                                    crab.setOwner(player);
                                    crab.setHand(hand);
                                    crab.setLastSlot(player.inventory.currentItem);
                                    crab.setTrackedItemStack(stack);
                                    world.spawnEntity(crab);
                                }
                                this.startCooldown(stack);
                            }
                            return super.func_77659_a(world, player, hand);
                        }
                        protected int getCooldown() { return 5000; }
                    }
                "#.into(),
            },
        ];

        let (minions, summons, warnings) = discover_owner_reactive_minions(&entities, &items);
        assert_eq!(summons.len(), 2, "{warnings:?}");
        let andromeda = summons.iter().find(|rule| rule.item_registry_name == "andromeda").unwrap();
        assert_eq!(andromeda.cooldown_millis, 5000);
        assert!(andromeda.despawn_previous);
        assert!(andromeda.despawn_on_cooldown);
        let lantern = summons.iter().find(|rule| rule.item_registry_name == "abyssal_lantern").unwrap();
        assert!(lantern.despawn_previous);
        assert!(!lantern.despawn_on_cooldown);
        assert!(warnings.is_empty(), "{warnings:?}");

        let java = generate_owner_reactive_minion_hooks_java("com.example", "lostinfinity", &minions, &summons, &[]);
        assert!(java.contains("boolean despawnOnCooldown"));
        assert!(java.contains("if (rule.despawnOnCooldown())"));
        assert!(java.contains("for (Entity previous : allOwnedMinions(player)) previous.discard();"));
    }

    #[test]
    fn discovers_fireball_shooter_for_hotbar_minion_retargeting() {
        let minions = vec![NativeOwnerReactiveMinionRule {
            registry_name: "deviant_minion".into(),
            entity_class: "EntityDeviantMinion".into(),
            owner_reactive: false,
            max_health_reactive: false,
            maximum_lives: 1,
            initial_lives: 1,
            follows_owner: false,
            mode_tag: None,
            standby_mode: 0,
            reactive_mode: 0,
            target_mode: 0,
            genocide_mode: 0,
            pose_count: 0,
            attack_divisor: 0,
            attack_cooldown_millis: 0,
            attack_speed: 0.0,
            genocide_radius: 0.0,
            attack_damage_classes: Vec::new(),
        }];
        let items = vec![NativeHeldItemReductionInput {
            registry_name: "reactive_command_blade".into(),
            class_name: "ItemReactiveCommandBlade".into(),
            source_text: r#"
                class ItemReactiveCommandBlade extends Item implements IHotbarHit {
                    int getMode(ItemStack stack) {
                        return stack.getTagCompound().getInteger("blade_mode");
                    }
                    void hitReaction(EntityPlayer player, Entity attacker,
                        CustomDamageResult result, ItemStack stack) {
                        if (this.getMode(stack) == BladeMode.REACTIVE) {
                            if (attacker instanceof EntityFireball) {
                                attacker = ((EntityFireball) attacker).shootingEntity;
                            }
                            if (attacker instanceof EntityLivingBase) {
                                EntityLivingBase living = (EntityLivingBase) attacker;
                                for (EntityMinion minion : this.getCurrentMinion(player)) {
                                    if (minion instanceof EntityDeviantMinion) {
                                        ((EntityDeviantMinion) minion).setTarget(living);
                                    }
                                }
                            }
                        }
                    }
                    enum BladeMode { STANDBY, REACTIVE, TARGET }
                }
            "#.into(),
        }];
        let (rules, warnings) = discover_hotbar_minion_target_reactions(&items, &minions);
        assert_eq!(rules.len(), 1, "{warnings:?}");
        assert_eq!(rules[0].item_registry_name, "reactive_command_blade");
        assert_eq!(rules[0].minion_registry_name, "deviant_minion");
        assert_eq!(rules[0].mode_tag, "blade_mode");
        assert_eq!(rules[0].reactive_mode, 1);
        assert!(rules[0].unwrap_projectile_owner);
        assert!(warnings.is_empty(), "{warnings:?}");
        let java = generate_owner_reactive_minion_hooks_java(
            "com.example", "ported", &minions, &[], &rules
        );
        assert!(java.contains("resolved instanceof Projectile projectile"));
        assert!(java.contains("projectile.getOwner()"));
    }

    #[test]
    fn recovers_lost_blades_hotbar_reactive_target_and_six_minion_summon() {
        let entities = vec![NativeHeldItemReductionInput {
            registry_name: "lost_blade".to_owned(),
            class_name: "EntityLostBlade".to_owned(),
            source_text: r#"
                class EntityLostBlade extends EntityMinion {
                    private static final double VELOCITY = 2.0F;
                    private static final double ATTACK_COOLDOWN = 400.0F;
                    protected void livingUpdate() {
                        BladeMode bladeMode = this.getMode(this.trackedItemStack);
                        if (bladeMode == BladeMode.STANDBY) { this.setLocation(); return; }
                        switch (bladeMode) {
                            case GENOCIDE: this.findClosestTarget(); break;
                            case TARGET: this.target = owner.getLastAttackedEntity(); break;
                        }
                    }
                    private BladeMode getMode(ItemStack stack) {
                        return BladeMode.values()[stack.getTagCompound().getInteger("blade_mode")];
                    }
                    protected void func_82167_n(Entity entityIn) {
                        if (entityIn instanceof EntityLivingBase) {
                            IMaxAttack.dealMaxHealth(this.getOwner(), (EntityLivingBase)entityIn, 5, Arrays.asList("Aquatic"));
                        }
                    }
                    private void findClosestTarget() {
                        world.getEntitiesWithinAABB(EntityLivingBase.class, owner.getEntityBoundingBox().grow(24.0F));
                    }
                }
            "#.to_owned(),
        }];
        let items = vec![NativeHeldItemReductionInput {
            registry_name: "lost_blades_of_infinity".to_owned(),
            class_name: "ItemLostBladesOfInfinity".to_owned(),
            source_text: r#"
                class ItemLostBladesOfInfinity extends ItemCooldown implements IModeSelect, IHotbarHit, ISummon {
                    public ActionResult<ItemStack> func_77659_a(World world, EntityPlayer player, EnumHand hand) {
                        ItemStack stack = player.getHeldItem(hand);
                        if (!world.isRemote) {
                            this.despawnPrevious(player);
                            for (int i = 0; i < 6; ++i) {
                                EntityLostBlade blade = new EntityLostBlade(world);
                                blade.setOwner(player);
                                blade.setHand(hand);
                                blade.setLastSlot(player.inventory.currentItem);
                                blade.setPose(i);
                                blade.setTrackedItemStack(stack);
                                world.spawnEntity(blade);
                            }
                        }
                        this.startCooldown(stack);
                        return super.onItemRightClick(world, player, hand);
                    }
                    public void hitReaction(EntityPlayer player, Entity attacker, CustomDamageResult result, ItemStack stack) {
                        if (this.getMode(stack) == BladeMode.REACTIVE) {
                            if (attacker instanceof EntityThrowable) attacker = ((EntityThrowable)attacker).getThrower();
                            if (attacker instanceof EntityArrow) attacker = ((EntityArrow)attacker).shootingEntity;
                            if (attacker instanceof EntityLivingBase) {
                                EntityLivingBase living = (EntityLivingBase)attacker;
                                for (EntityMinion minion : this.getCurrentMinion(player)) {
                                    if (minion instanceof EntityLostBlade) ((EntityLostBlade)minion).setTarget(living);
                                }
                            }
                        }
                    }
                    private BladeMode getMode(ItemStack stack) { return BladeMode.values()[stack.getTagCompound().getInteger("blade_mode")]; }
                    public enum BladeMode { STANDBY, REACTIVE, TARGET, GENOCIDE; }
                }
            "#.to_owned(),
        }];
        let (minions, summons, warnings) = discover_owner_reactive_minions(&entities, &items);
        assert_eq!(minions.len(), 1);
        assert!(!minions[0].owner_reactive);
        assert_eq!(minions[0].mode_tag.as_deref(), Some("blade_mode"));
        assert_eq!(minions[0].attack_divisor, 5);
        assert_eq!(minions[0].attack_cooldown_millis, 400);
        assert_eq!(minions[0].attack_speed, 2.0);
        assert_eq!(minions[0].genocide_radius, 24.0);
        assert_eq!(summons.len(), 1);
        assert_eq!(summons[0].spawn_count, 6);
        assert!(summons[0].sets_pose);
        assert!(summons[0].tracks_item_stack);
        assert!(summons[0].sets_hand);
        assert!(summons[0].sets_last_slot);

        let (targets, target_warnings) = discover_hotbar_minion_target_reactions(&items, &minions);
        assert_eq!(targets.len(), 1);
        assert_eq!(targets[0].item_registry_name, "lost_blades_of_infinity");
        assert_eq!(targets[0].minion_registry_name, "lost_blade");
        assert_eq!(targets[0].mode_tag, "blade_mode");
        assert_eq!(targets[0].reactive_mode, 1);
        assert!(targets[0].unwrap_projectile_owner);
        assert!(warnings.is_empty());
        assert!(target_warnings.is_empty());

        let java = generate_owner_reactive_minion_hooks_java(
            "com.example", "ported", &minions, &summons, &targets
        );
        assert!(java.contains("int spawnCount = Math.max(1, rule.spawnCount());"));
        assert!(java.contains("spawnIndex < spawnCount"));
        assert!(java.contains("private record SummonRule(ResourceLocation item, ResourceLocation entityType,"));
        assert!(java.contains("BuiltInRegistries.ENTITY_TYPE.containsKey(rule.entityType())"));
        assert!(java.contains("BuiltInRegistries.ENTITY_TYPE.get(rule.entityType())"));
        assert!(java.contains("Entity minion = entityType.create(player.level());"));
        assert!(java.contains(r#"new SummonRule(ResourceLocation.fromNamespaceAndPath("ported", "lost_blades_of_infinity"), ResourceLocation.fromNamespaceAndPath("ported", "lost_blade"),"#));
        assert!(!java.contains("ModEntities."));
        assert!(java.contains(", true, false, false, 6, true, true, true, true)"));
        assert!(java.contains("minionData.putInt(POSE_TAG, spawnIndex)"));
        assert!(java.contains("tickCommandMinion(player, minion, rule)"));
        assert!(java.contains("projectile.getOwner()"));
        assert!(java.contains("CombatDamage.dealMaxHealthDamage"));
        assert!(java.contains("itemData.getInt(rule.modeTag()) == rule.reactiveMode()"));
    }

    #[test]
    fn missed_damage_callback_remains_missed_after_damage_finalization() {
        let java = generate_damage_result_java("com.example");
        assert!(java.contains("private boolean missedHit;"));
        assert!(java.contains("this.missedHit = true;"));
        assert!(java.contains("this.validHit && !this.missedHit && accepted"));
        assert!(java.contains("public boolean wasHitMissed()"));
    }

    #[test]
    fn discovers_post_hit_effects_only_after_successful_max_health_damage() {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("PotionInit.java"), r#"
            class PotionInit {
                static final Potion BLOOD_TOXIN = new PotionBasic("blood_toxin", true);
            }
        "#).unwrap();
        let items = vec![
            NativeHeldItemReductionInput {
                registry_name: "abyssal_curse".into(),
                class_name: "ItemAbyssalCurse".into(),
                source_text: r#"
                    class ItemAbyssalCurse extends ItemSword implements IMaxAttack {
                        public boolean hit(ItemStack stack, LivingEntity target, LivingEntity attacker) {
                            if (IMaxAttack.dealMaxHealth(attacker, target, 1).didSuccessfulHit()) {
                                if (target.isPotionActive(PotionInit.BLOOD_TOXIN)) {
                                    int level = target.getActivePotionEffect(PotionInit.BLOOD_TOXIN).getAmplifier() + 1;
                                    target.addPotionEffect(new PotionEffect(PotionInit.BLOOD_TOXIN, 200, Math.min(9, level)));
                                } else {
                                    target.addPotionEffect(new PotionEffect(PotionInit.BLOOD_TOXIN, 200));
                                }
                            }
                            return true;
                        }
                    }
                "#.into(),
            },
        ];
        let rules = discover_max_health_attack_items(
            &items, &BTreeMap::new(), &[dir.path().to_path_buf()]
        );
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].divisor, 1);
        assert_eq!(rules[0].post_hit_effects.len(), 1);
        let effect = &rules[0].post_hit_effects[0];
        assert_eq!(effect.effect_registry_name, "blood_toxin");
        assert_eq!(effect.duration_ticks, 200);
        assert!(effect.increment_existing);
        assert_eq!(effect.maximum_amplifier, Some(9));
    }

    #[test]
    fn discovers_legacy_potion_registry_fields_from_compiled_class_initializer() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("PotionInit.class");
        fs::write(&path, compiled_potion_initializer_fixture()).unwrap();
        let class_files = BTreeMap::from([("PotionInit".to_owned(), path)]);
        let effects = discover_legacy_potion_effects(&[], &class_files);
        assert_eq!(effects.len(), 1);
        assert_eq!(effects[0].field_name, "BLOOD_TOXIN");
        assert_eq!(effects[0].registry_name, "blood_toxin");
        assert!(effects[0].negative_lost_effect);
        assert_eq!(effects[0].liquid_color, 16_711_757);
        assert_eq!((effects[0].icon_x, effects[0].icon_y), (0, 0));

        let fields = discover_potion_field_registry_names(&[], &class_files);
        assert_eq!(fields.get("BLOOD_TOXIN").map(String::as_str), Some("blood_toxin"));
    }

    #[test]
    fn discovers_and_registers_generic_legacy_potion_definitions() {
        let dir = tempdir().unwrap();
        let source = r#"
            class PotionInit {
                public static final Potion BLOOD_TOXIN =
                    new PotionBasic("blood_toxin", true, 16711757, 22, 0);
                public static final Potion ADRENALINE =
                    new PotionBasic("adrenaline", false, 16711757, 2, 0);
            }
        "#;
        fs::write(dir.path().join("PotionInit.java"), source).unwrap();
        let effects = discover_legacy_potion_effects(&[dir.path().to_path_buf()], &BTreeMap::new());
        assert_eq!(effects.len(), 2);
        let blood = effects.iter().find(|effect| effect.registry_name == "blood_toxin").unwrap();
        assert_eq!(blood.field_name, "BLOOD_TOXIN");
        assert!(blood.negative_lost_effect);
        assert_eq!(blood.liquid_color, 16711757);
        assert_eq!(blood.icon_x, 22);
        let registry = generate_legacy_potion_effect_registry_java("com.example", "ported", &effects);
        assert!(registry.contains("EFFECTS.register(\"blood_toxin\", () -> new LegacyMobEffect(true, 16711757));"));
        assert!(registry.contains("DeferredRegister.create(Registries.MOB_EFFECT, \"ported\")"));
        let subclass = generate_legacy_mob_effect_java("com.example");
        assert!(subclass.contains("super(negativeLostEffect ? MobEffectCategory.HARMFUL : MobEffectCategory.BENEFICIAL, liquidColor);"));
        assert!(subclass.contains("negativeLostEffect()"));
        assert!(subclass.contains("fillEffectCures(Set<EffectCure> cures, MobEffectInstance effectInstance)"));
        assert!(subclass.contains("PotionBasic.getCurativeItems() returned an empty list."));
    }

    #[test]
    fn recovers_incrementing_capped_effect_from_nested_potion_check() {
        let fields = BTreeMap::from([(
            "BLOOD_TOXIN".to_owned(),
            "blood_toxin".to_owned(),
        )]);
        let body = r#"
            if (IMaxAttack.dealMaxHealth(attacker, target, 1).didSuccessfulHit()) {
                if (target.func_70644_a(PotionInit.BLOOD_TOXIN)) {
                    int level = target.func_70660_b(PotionInit.BLOOD_TOXIN).func_76458_c() + 1;
                    target.func_70690_d(new PotionEffect(PotionInit.BLOOD_TOXIN, 200, Math.min(9, level)));
                } else {
                    target.func_70690_d(new PotionEffect(PotionInit.BLOOD_TOXIN, 200));
                }
            }
            return true;
        "#;
        let effects = discover_successful_hit_effects(body, &fields);
        assert_eq!(effects.len(), 1);
        assert_eq!(effects[0].effect_registry_name, "blood_toxin");
        assert_eq!(effects[0].duration_ticks, 200);
        assert!(effects[0].increment_existing);
        assert_eq!(effects[0].maximum_amplifier, Some(9));
    }

    #[test]
    fn recovers_health_restoring_effect_charge_as_a_lethal_damage_guard() {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("PotionInit.java"), r#"
            class PotionInit {
                static Potion SUPERCHARGED = new PotionBasic("supercharged", true, 0xFFFFFF, 0, 0);
            }
        "#).unwrap();
        fs::write(dir.path().join("Combat.java"), r#"
            class Combat {
                float performTrueReduction(Player playerIn, float damage) {
                    float newDamage = damage;
                    if (playerIn.func_70644_a(PotionInit.SUPERCHARGED)) {
                        int amp = playerIn.func_70660_b(PotionInit.SUPERCHARGED).func_76458_c();
                        if (damage / 2.0F > playerIn.func_110143_aJ() && amp > 0) {
                            newDamage = 0.0F;
                            playerIn.func_70606_j(playerIn.func_110138_aP());
                            playerIn.func_184589_d(PotionInit.SUPERCHARGED);
                            playerIn.func_70690_d(new PotionEffect(PotionInit.SUPERCHARGED, 72000, amp - 1));
                        } else {
                            newDamage = damage / 2.0F;
                        }
                    }
                    return newDamage;
                }
            }
        "#).unwrap();

        let rules = discover_potion_damage_rules(&[dir.path().to_path_buf()], &BTreeMap::new());
        assert_eq!(rules.len(), 1);
        let rule = &rules[0];
        assert_eq!(rule.effect_registry_name, "supercharged");
        assert!(!rule.applies_to_attacker);
        assert!(rule.lethal_guard);
        assert!(!rule.deny_damage);
        assert_eq!(rule.base_multiplier, 0.5);
        assert_eq!(rule.lethal_guard_duration_ticks, Some(72000));

        let java = generate_damage_policy_registry_java("com.example", "ported", &rules);
        assert!(java.contains("context.amount() * 0.5F > target.getHealth()"));
        assert!(java.contains("target.setHealth(target.getMaxHealth())"));
        assert!(java.contains("target.removeEffect(effect.getEffect())"));
        assert!(java.contains("new MobEffectInstance(effect.getEffect(), 72000, effect.getAmplifier() - 1)"));
    }

    #[test]
    fn preserves_constant_true_hit_hook_return_while_gating_potion_effects_on_damage_success() {
        let items = vec![NativeHeldItemReductionInput {
            registry_name: "abyssal_curse".to_owned(),
            class_name: "ItemAbyssalCurse".to_owned(),
            source_text: r#"
                class ItemAbyssalCurse extends ItemSword implements IMaxAttack {
                    public boolean func_77644_a(ItemStack stack, EntityLivingBase target, EntityLivingBase attacker) {
                        if (IMaxAttack.dealMaxHealth(attacker, target, 1).didSuccessfulHit()) {
                            target.addPotionEffect(new PotionEffect(PotionInit.BLOOD_TOXIN, 200));
                        }
                        return true;
                    }
                }
            "#.to_owned(),
        }];
        let rules = discover_max_health_attack_items(&items, &BTreeMap::new(), &[]);
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].hit_return_value, Some(true));
    }

    #[test]
    fn discovers_generic_hotbar_damage_charge_and_bound_target_keys() {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("CombatHooks.java"), r#"
            class CombatHooks {
                void onPlayerHit(Player targeted, float effective_damage) {
                    for (int slot = 0; slot <= 8; ++slot) {
                        ItemStack stack = targeted.inventory.getStackInSlot(slot);
                        if (stack.getItem().equals(ItemInit.echoVessel)) {
                            if (!stack.hasTagCompound()) stack.setTagCompound(new NBTTagCompound());
                            float charge = stack.getTagCompound().getFloat("stored_charge");
                            if (charge != 100.0F) {
                                if (stack.getTagCompound().hasUniqueId("bound_player")) {
                                    EntityPlayer bound = findPlayer(stack.getTagCompound().getUniqueId("bound_player"));
                                    if (bound != null) dealTrueDamage(targeted, bound, effective_damage);
                                } else {
                                    float gain = effective_damage / targeted.getMaxHealth() * 50.0F;
                                    gain += charge;
                                    if (gain >= 100.0F) gain = 100.0F;
                                    stack.getTagCompound().setFloat("stored_charge", gain);
                                }
                            }
                        }
                    }
                }
            }
        "#).unwrap();
        let items = vec![NativeHeldItemReductionInput {
            registry_name: "echo_vessel".to_owned(),
            class_name: "ItemEchoVessel".to_owned(),
            source_text: r#"
                class ItemEchoVessel {
                    public ActionResult<ItemStack> func_77659_a(World world, EntityPlayer player, EnumHand hand) {
                        if (player.getHeldItem(hand).getTagCompound().getFloat("stored_charge") == 100.0F) {
                            if (player.isSneaking()) {
                                for (EntityLivingBase found : world.getEntitiesWithinAABB(EntityLivingBase.class,
                                        player.getBoundingBox().inflate(20.0D, 10.0D, 20.0D))) {
                                    if (found != player) IMaxAttack.dealMaxHealth(player, found, 10, 7.0F);
                                }
                            } else player.setHealth(player.getMaxHealth());
                        }
                        return super.use(world, player, hand);
                    }
                    public boolean onLeftClickEntity(ItemStack stack, EntityPlayer player, Entity entity) {
                        if (!stack.getTagCompound().func_186855_b("bound_player")
                                && stack.getTagCompound().getFloat("stored_charge") == 100.0F) {
                            stack.getTagCompound().func_186854_a("bound_player", entity.func_110124_au());
                            stack.getTagCompound().func_74778_a("bound_name", entity.getDisplayNameString());
                            stack.getTagCompound().putFloat("stored_charge", 0.0F);
                            return true;
                        }
                        return false;
                    }
                }
            "#.to_owned(),
        }];
        let rules = discover_hotbar_damage_charge_items(&items, &[dir.path().to_path_buf()]);
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].registry_name, "echo_vessel");
        assert_eq!(rules[0].charge_tag, "stored_charge");
        assert_eq!(rules[0].maximum_charge, 100.0);
        assert_eq!(rules[0].charge_per_max_health_percent, 50.0);
        assert_eq!(rules[0].bound_target_tag.as_deref(), Some("bound_player"));
        assert_eq!(rules[0].bound_target_name_tag.as_deref(), Some("bound_name"));
        assert!(rules[0].heal_to_full_on_use);
        assert_eq!(rules[0].area_attack_divisor, Some(10));
        assert_eq!(rules[0].area_attack_multiplier, Some(7.0));
        assert_eq!(rules[0].area_radius, Some([20.0, 10.0, 20.0]));
        assert!(rules[0].bind_target_on_attack);

        let java = generate_hotbar_damage_charge_java("com.example.ported", "ported", &rules);
        assert!(java.contains("effectiveDamage / player.getMaxHealth() * 50.0F"));
        assert!(java.contains("tag.hasUUID(\"bound_player\")"));
        assert!(java.contains("DataComponents.CUSTOM_DATA"));
        assert!(java.contains("CustomData.of(tag)"));
        assert!(java.contains("saveCustomData(stack, tag)"));
        assert!(java.contains("CombatDamage.dealTrueDamage(player, bound, effectiveDamage)"));

        assert!(java.contains("PlayerInteractEvent.RightClickItem"));
        assert!(java.contains("PlayerInteractEvent.RightClickBlock"));
        assert!(java.contains("PlayerInteractEvent.EntityInteract"));
        assert!(java.contains("PlayerInteractEvent.EntityInteractSpecific"));
        assert!(java.contains("AttackEntityEvent"));
        assert!(java.contains("player.setHealth(player.getMaxHealth())"));
        assert!(java.contains("player.getBoundingBox().inflate(20.0F, 10.0F, 20.0F)"));
        assert!(java.contains("CombatDamage.dealMaxHealthDamage(player, victim, 10, 7.0F)"));
        assert!(java.contains("tag.putUUID(\"bound_player\", bound.getUUID())"));
    }

    #[test]
    fn discovers_max_health_item_attack_divisors_from_hit_hooks() {
        let items = vec![
            NativeHeldItemReductionInput {
                registry_name: "fractional_blade".to_owned(),
                class_name: "ItemFractionalBlade".to_owned(),
                source_text: r#"
                    class ItemFractionalBlade extends ItemSword implements IMaxAttack {
                        public boolean func_77644_a(ItemStack stack, EntityLivingBase target, EntityLivingBase attacker) {
                            CustomDamageResult result = IMaxAttack.dealMaxHealth(attacker, target, 4);
                            return result.didSuccessfulHit();
                        }
                    }
                "#.to_owned(),
            },
            NativeHeldItemReductionInput {
                registry_name: "ordinary_blade".to_owned(),
                class_name: "ItemOrdinaryBlade".to_owned(),
                source_text: r#"
                    class ItemOrdinaryBlade extends ItemSword {
                        public boolean func_77644_a(ItemStack stack, EntityLivingBase target, EntityLivingBase attacker) {
                            return target.attackEntityFrom(source, 5.0F);
                        }
                    }
                "#.to_owned(),
            },
        ];
        let rules = discover_max_health_attack_items(&items, &BTreeMap::new(), &[]);
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].registry_name, "fractional_blade");
        assert_eq!(rules[0].divisor, 4);
        assert_eq!(rules[0].multiplier, 1.0);

        let scaled = vec![NativeHeldItemReductionInput {
            registry_name: "life_vessel".to_owned(),
            class_name: "ItemLifeVessel".to_owned(),
            source_text: r#"
                class ItemLifeVessel extends Item implements IMaxAttack {
                    public boolean func_77644_a(ItemStack stack, EntityLivingBase target, EntityLivingBase attacker) {
                        return IMaxAttack.dealMaxHealth(attacker, target, 10, 7.0F).didSuccessfulHit();
                    }
                }
            "#.to_owned(),
        }];
        let scaled_rules = discover_max_health_attack_items(&scaled, &BTreeMap::new(), &[]);
        assert_eq!(scaled_rules.len(), 1);
        assert_eq!(scaled_rules[0].divisor, 10);
        assert!((scaled_rules[0].multiplier - 7.0).abs() < 0.0001);
    }

    #[test]
    fn discovers_effect_scaled_mode_gated_melee_ability_and_mode_toggle() {
        let item = NativeHeldItemReductionInput {
            registry_name: "cane_of_venoms".into(),
            class_name: "ItemCaneOfVenoms".into(),
            source_text: r#"
                class ItemCaneOfVenoms implements IModeSelect {
                    public boolean func_77644_a(ItemStack stack, EntityLivingBase target, EntityLivingBase attacker) {
                        if (this.isBaneMode(stack)) {
                            int potion_count = target.func_70651_bq().size();
                            if (potion_count > 0) {
                                IMaxAttack.dealMaxHealth(attacker, target, 5, (float)potion_count);
                            }
                        }
                        return true;
                    }
                    private void toggleBaneMode(ItemStack stack) {
                        this.setBaneMode(stack, !this.isBaneMode(stack));
                    }
                    private void setBaneMode(ItemStack stack, boolean flag) {
                        stack.func_77978_p().func_74757_a("bane_mode", flag);
                    }
                    private boolean isBaneMode(ItemStack stack) {
                        return stack.func_77978_p().func_74767_n("bane_mode");
                    }
                    public void modeUpdate(ItemStack stack, EntityPlayer player) {
                        this.toggleBaneMode(stack);
                    }
                }
            "#.into(),
        };
        let rules = discover_max_health_attack_items(&[item], &BTreeMap::new(), &[]);
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].divisor, 5);
        assert!(rules[0].target_effect_count_multiplier);
        assert_eq!(rules[0].required_stack_boolean_tag.as_deref(), Some("bane_mode"));
        assert_eq!(rules[0].mode_toggle_tag.as_deref(), Some("bane_mode"));
    }

    #[test]
    fn recovers_health_gated_damage_and_tooltips_per_shared_registry_variant() {
        let shared = r#"
            class ItemGalaxyBlade extends ItemSword implements IMaxAttack {
                private String wep = "";
                public ItemGalaxyBlade(String regName) {
                    this.wep = regName;
                }
                public boolean func_77644_a(ItemStack stack, EntityLivingBase target, EntityLivingBase attacker) {
                    switch (this.wep) {
                        case "novacron_blade":
                            if (target.func_110143_aJ() <= target.func_110138_aP() / 2.0F) {
                                IMaxAttack.dealMaxHealth(attacker, target, 4);
                            }
                            break;
                        case "aurorus_blade":
                            if (target.func_110143_aJ() >= target.func_110138_aP() / 2.0F) {
                                IMaxAttack.dealMaxHealth(attacker, target, 4);
                            }
                            break;
                        case "moonglow_blade":
                            if (attacker.func_110143_aJ() >= 4.0F * (attacker.func_110138_aP() / 5.0F)) {
                                IMaxAttack.dealMaxHealth(attacker, target, 3);
                            }
                            break;
                        case "starfire_blade":
                            if (attacker.func_110143_aJ() <= attacker.func_110138_aP() / 5.0F) {
                                IMaxAttack.dealMaxHealth(attacker, target, 3);
                            }
                            break;
                    }
                    return true;
                }
            }
        "#;
        let items = ["novacron_blade", "aurorus_blade", "moonglow_blade", "starfire_blade"]
            .into_iter()
            .map(|registry_name| NativeHeldItemReductionInput {
                registry_name: registry_name.to_owned(),
                class_name: "ItemGalaxyBlade".to_owned(),
                source_text: shared.to_owned(),
            })
            .collect::<Vec<_>>();
        let rules = discover_max_health_attack_items(&items, &BTreeMap::new(), &[]);
        assert_eq!(rules.len(), 4);

        let novacron = rules.iter().find(|rule| rule.registry_name == "novacron_blade").unwrap();
        assert_eq!(novacron.divisor, 4);
        assert_eq!(novacron.health_conditions.target_health_max_fraction, Some(0.5));

        let aurorus = rules.iter().find(|rule| rule.registry_name == "aurorus_blade").unwrap();
        assert_eq!(aurorus.divisor, 4);
        assert_eq!(aurorus.health_conditions.target_health_min_fraction, Some(0.5));

        let moonglow = rules.iter().find(|rule| rule.registry_name == "moonglow_blade").unwrap();
        assert_eq!(moonglow.divisor, 3);
        assert_eq!(moonglow.health_conditions.attacker_health_min_fraction, Some(0.8));

        let starfire = rules.iter().find(|rule| rule.registry_name == "starfire_blade").unwrap();
        assert_eq!(starfire.divisor, 3);
        assert_eq!(starfire.health_conditions.attacker_health_max_fraction, Some(0.2));
    }

    #[test]
    fn recognizes_effect_count_multiplier_with_legacy_float_cast() {
        let source = r#"
            class VenomBlade {
                boolean hit(ItemStack stack, EntityLivingBase target, EntityLivingBase attacker) {
                    int potion_count = target.func_70651_bq().size();
                    if (potion_count > 0) {
                        IMaxAttack.dealMaxHealth(attacker, target, 5, (float)potion_count);
                    }
                    return true;
                }
            }
        "#;
        assert!(source_max_health_attack_uses_target_effect_count(source));
    }

    #[test]
    fn discovers_direct_and_chained_potion_scaled_right_click_weapons() {
        let cane = NativeHeldItemReductionInput {
            registry_name: "cane_of_venoms".into(),
            class_name: "ItemCaneOfVenoms".into(),
            source_text: r#"
                class ItemCaneOfVenoms {
                    ActionResult use(World worldIn, EntityPlayer playerIn, EnumHand handIn) {
                        ItemStack stack = playerIn.getHeldItem(handIn);
                        if (!this.showDurabilityBar(stack) && !this.isBaneMode(stack)) {
                            CustomRayTraceResult trace_result = this.standardFXTrace(
                                worldIn, playerIn, 45, EnumParticleTypes.SMOKE_NORMAL, EntityLivingBase.class);
                            if (trace_result != null) {
                                EntityLivingBase target = (EntityLivingBase)trace_result.getResultEntity();
                                int potion_count = target.getActivePotionEffects().size();
                                if (potion_count > 0) {
                                    IMaxAttack.dealMaxHealth(playerIn, target, 10, (float)potion_count);
                                }
                            }
                        }
                        return super.use(worldIn, playerIn, handIn);
                    }
                    private boolean isBaneMode(ItemStack stack) {
                        return stack.getTagCompound().getBoolean("bane_mode");
                    }
                    protected int getCooldown() { return 100; }
                }
            "#.into(),
        };
        let chain = NativeHeldItemReductionInput {
            registry_name: "chain_of_venoms".into(),
            class_name: "ItemChainOfVenoms".into(),
            source_text: r#"
                class ItemChainOfVenoms {
                    private ArrayList<EntityLivingBase> findChainEnemies(EntityLivingBase target, EntityPlayer player, World world) {
                        ArrayList<EntityLivingBase> hits = new ArrayList();
                        for (int count = 0; count < 4; ++count) {
                            AxisAlignedBB box = new AxisAlignedBB(pos.func_177982_a(-10,-10,-10), pos.func_177982_a(10,10,10));
                        }
                        return hits;
                    }
                    private void dealChainDamage(EntityPlayer player, ArrayList<EntityLivingBase> targets) {
                        for (EntityLivingBase target : targets) {
                            int potion_count = target.func_70651_bq().size();
                            if (potion_count > 0) IMaxAttack.dealMaxHealth(player, target, 10, (float)potion_count);
                        }
                    }
                    ActionResult func_77659_a(World worldIn, EntityPlayer playerIn, EnumHand handIn) {
                        if (!this.showDurabilityBar(stack) && !playerIn.func_70093_af()) {
                            CustomRayTraceResult trace = this.standardFXTrace(worldIn, playerIn, 45,
                                EnumParticleTypes.SMOKE_NORMAL, EntityLivingBase.class);
                            if (trace != null) {
                                ArrayList<EntityLivingBase> targets = this.findChainEnemies(trace.getResultEntity(), playerIn, worldIn);
                                this.dealChainDamage(playerIn, targets);
                            }
                        }
                        return super.func_77659_a(worldIn, playerIn, handIn);
                    }
                    protected int getCooldown() { return 300; }
                }
            "#.into(),
        };
        let rules = discover_right_click_max_health_items(&[cane, chain]);
        assert_eq!(rules.len(), 2);
        let cane = rules.iter().find(|rule| rule.registry_name == "cane_of_venoms").unwrap();
        assert_eq!(cane.divisor, 10);
        assert_eq!(cane.range, 45.0);
        assert_eq!(cane.cooldown_ticks, 2);
        assert!(cane.target_effect_count_multiplier);
        assert_eq!(cane.required_stack_boolean_tag.as_deref(), Some("bane_mode"));
        assert_eq!(cane.required_stack_boolean_value, Some(false));
        assert!(cane.require_bar_hidden);
        assert_eq!(cane.chain_extra_targets, 0);

        let chain = rules.iter().find(|rule| rule.registry_name == "chain_of_venoms").unwrap();
        assert_eq!(chain.divisor, 10);
        assert_eq!(chain.range, 45.0);
        assert_eq!(chain.cooldown_ticks, 6);
        assert!(chain.target_effect_count_multiplier);
        assert!(chain.require_bar_hidden);
        assert_eq!(chain.chain_extra_targets, 4);
        assert_eq!(chain.chain_radius, 10.0);
        assert!(chain.require_not_sneaking);
    }

    #[test]
    fn discovers_phantom_style_teleport_and_negative_effect_transfer() {
        let source = r#"
            class PhaseDagger {
                ActionResult func_77659_a(World world, EntityPlayer player, EnumHand hand) {
                    CustomRayTraceResult trace = complexTrace(world, player, 25,
                        null, 0, 0, false, EntityLivingBase.class, 1, 0.3F);
                    if (trace != null) {
                        EntityLivingBase target = trace.getResultEntity();
                        player.func_70634_a(target.posX, target.posY, target.posZ);
                        List<PotionEffect> effectsToAdd = new ArrayList();
                        for (PotionEffect effect : player.func_70651_bq()) {
                            Potion potion = effect.func_188419_a();
                            if (potion.func_76398_f()) effectsToAdd.add(effect);
                            else if (potion instanceof PotionBasic
                                && ((PotionBasic)potion).negativeLostEffect()) effectsToAdd.add(effect);
                        }
                        if (effectsToAdd.size() > 0 && IMaxAttack.dealMaxHealth(
                            player, target, 10, (float)effectsToAdd.size()).didSuccessfulHit()) {
                            for (PotionEffect effect : effectsToAdd) target.func_70690_d(effect);
                        }
                        player.func_70674_bp();
                    }
                    return super.func_77659_a(world, player, hand);
                }
                protected int getCooldown() { return 500; }
            }
        "#;
        let input = NativeHeldItemReductionInput {
            registry_name: "phase_dagger".into(),
            class_name: "PhaseDagger".into(),
            source_text: source.into(),
        };
        let rules = discover_phantom_blade_items(&[input]);
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].registry_name, "phase_dagger");
        assert_eq!(rules[0].range, 25.0);
        assert_eq!(rules[0].ray_tolerance, 0.3);
        assert_eq!(rules[0].cooldown_ticks, 10);
        assert_eq!(rules[0].damage_divisor, 10);
    }

    #[test]
    fn generates_registry_driven_teleport_and_effect_transfer_runtime() {
        let rules = vec![NativePhantomBladeRule {
            registry_name: "phase_dagger".into(),
            range: 25.0,
            ray_tolerance: 0.3,
            cooldown_ticks: 10,
            damage_divisor: 10,
        }];
        let java = generate_phantom_blade_ability_java("com.example", "example", &rules);
        assert!(java.contains("import net.minecraft.world.effect.MobEffect;"));
        assert!(java.contains("PlayerInteractEvent.RightClickItem"));
        assert!(java.contains("player.teleportTo(traced.getX(), traced.getY(), traced.getZ())"));
        assert!(java.contains("MobEffectCategory.HARMFUL"));
        assert!(java.contains("CombatDamage.dealMaxHealthDamage("));
        assert!(java.contains("(float)transfer.size()"));
        assert!(java.contains("traced.addEffect(new MobEffectInstance(effect))"));
        assert!(java.contains("phase_dagger"));
        assert!(java.contains("), 25D, 0.3F, 10, 10)"), "float literals must have exactly one Java suffix: {java}");
        assert!(!java.contains("0.3FF"), "generated Java must not duplicate float suffixes: {java}");
    }

    #[test]
    fn discovers_generic_long_range_player_ray_true_damage_weapon() {
        let source = r#"
            class ItemDimensionalRifle extends ItemCooldown {
                public ActionResult<ItemStack> func_77659_a(World world, EntityPlayer player, EnumHand hand) {
                    Vec3d eye = player.func_174824_e(1.0F);
                    Vec3d dir = player.func_70040_Z();
                    for (EntityPlayer target : world.getPlayerList().getPlayers()) {
                        if (target != player) {
                            Vec3d delta = eye.subtract(target.func_174824_e(1.0F));
                            double lSqr = delta.lengthSquared();
                            if (!(lSqr > (double)250000.0F)) {
                                AxisAlignedBB box = target.getBoundingBox();
                                Vec3d tracePoint = eye.add(dir.scale(5.0D));
                                if (box.clip(tracePoint.x - 0.3, tracePoint.y - 0.3, tracePoint.z - 0.3)) {
                                    IMaxAttack.dealTrueDamage(player, target, player.getMaxHealth() * 2.0F);
                                }
                            }
                        }
                    }
                    return ActionResult.newResult(EnumActionResult.SUCCESS, stack);
                }
                protected int getCooldown() { return 1000; }
                public void heldTick(EntityPlayer player, EnumHand hand, ItemStack stack) {
                    if (!player.world.isRemote) {
                        for (EntityPlayer other : player.world.getPlayerList().getPlayers()) {
                            if (other != player) {
                                packetHandler.sendToPlayer(player, new PacketHeadHunterUpdate(other));
                            }
                        }
                    }
                }
            }
        "#;
        let input = NativeHeldItemReductionInput {
            registry_name: "dimensional_rifle".into(),
            class_name: "ItemDimensionalRifle".into(),
            source_text: source.into(),
        };
        let rules = discover_right_click_true_damage_items(&[input]);
        assert_eq!(rules.len(),1);
        let rule = &rules[0];
        assert_eq!(rule.registry_name,"dimensional_rifle");
        assert_eq!(rule.max_health_multiplier,2.0);
        assert_eq!(rule.range,500.0);
        assert_eq!(rule.ray_tolerance,0.3);
        assert_eq!(rule.cooldown_ticks,20);
        assert!(rule.target_players_only);
        assert!(rule.track_players_while_held);

        let java = generate_right_click_true_damage_java("com.example","example",&rules);
        assert!(java.contains("PlayerInteractEvent.RightClickItem"));
        assert!(java.contains("player.getCooldowns().addCooldown(stack.getItem(), rule.cooldownTicks())"));
        assert!(java.contains("player.getEyePosition()"));
        assert!(java.contains("player.getLookAngle().scale(rule.range())"));
        assert!(java.contains("target.getBoundingBox().inflate(rule.tolerance()).clip(start, end)"));
        assert!(java.contains("selectedTarget.getMaxHealth() * rule.multiplier()"));
        assert!(java.contains("boolean trackPlayersWhileHeld"));
        let tracker = generate_headhunter_tracker_java("com.example", "example", &rules);
        assert!(tracker.contains("PositionPayload"));
        assert!(tracker.contains("PacketDistributor.sendToPlayer"));
        assert!(tracker.contains("PlayerTickEvent.Post"));
        assert!(tracker.contains("headhunter_position"));
        let client = generate_headhunter_tracker_client_java("com.example", "example", &rules);
        assert!(client.contains("RenderGuiEvent.Post"));
        assert!(client.contains("marker.name()"));
    }

    #[test]
    fn discovers_multiversal_ghost_strikes_as_living_entity_true_damage() {
        let item = NativeHeldItemReductionInput {
            registry_name: "multiversal_blade".into(),
            class_name: "ItemMultiversalBlade".into(),
            source_text: r#"
                class ItemMultiversalBlade {
                    ActionResult func_77659_a(World world, EntityPlayer player, EnumHand hand) {
                        CustomRayTraceResult trace = this.complexTrace(
                            world, player, 32, null, 0, 0, false, EntityLivingBase.class, 1, 0.3F);
                        if (trace != null) {
                            EntityMultiverseGhost ghost = new EntityMultiverseGhost(
                                world, trace.getResultVector());
                            ghost.setCopiedPlay(player);
                            world.spawnEntity(ghost);
                        }
                        return ActionResult.SUCCESS;
                    }
                    protected int getCooldown() { return 1000; }
                    void addTooltip(List<String> tooltip) {
                        tooltip.add("Your alternate self deals 75% Health True Damage");
                    }
                }
            "#.into(),
        };
        let rules = discover_right_click_true_damage_items(&[item]);
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].registry_name, "multiversal_blade");
        assert!((rules[0].max_health_multiplier - 0.75).abs() < 0.001);
        assert_eq!(rules[0].range, 32.0);
        assert_eq!(rules[0].cooldown_ticks, 20);
        assert!(!rules[0].target_players_only);

        let java = generate_right_click_true_damage_java("com.example", "example", &rules);
        assert!(java.contains("LivingEntity.class, searchBounds"));
        assert!(java.contains("selectedTarget.getMaxHealth() * rule.multiplier()"));
        assert!(java.contains("boolean targetPlayersOnly"));
        assert!(java.contains("interface MultiversalGhostOwner"));
        assert!(java.contains("ghostOwner.initializeMultiversalOwner(player.getStringUUID(), player.getRandom().nextInt(3))"));
    }

    #[test]
    fn recognizes_player_health_percentage_exchange_without_item_name_checks() {
        let items = vec![NativeHeldItemReductionInput {
            registry_name: "vital_exchange".to_owned(),
            class_name: "ItemVitalExchange".to_owned(),
            source_text: r#"
                class ItemVitalExchange {
                    public boolean hit(ItemStack stack, EntityLivingBase target, EntityLivingBase attacker) {
                        if (target instanceof EntityPlayer && !attacker.world.isClientSide()) {
                            int target_percentage = Math.round(
                                target.func_110143_aJ() / target.func_110138_aP() * 100.0F);
                            int attacker_percentage = Math.round(
                                attacker.func_110143_aJ() / attacker.func_110138_aP() * 100.0F);
                            target.func_70606_j(target.func_110138_aP() * attacker_percentage / 100.0F);
                            attacker.func_70606_j(attacker.func_110138_aP() * target_percentage / 100.0F);
                        }
                        return true;
                    }
                }
            "#.to_owned(),
        }];
        let rules = discover_max_health_attack_items(&items, &BTreeMap::new(), &[]);
        assert_eq!(rules.len(), 1);
        assert!(rules[0].health_exchange);
        assert!(rules[0].health_exchange_target_players_only);
        assert_eq!(rules[0].hit_return_value, Some(true));
    }

    #[test]
    fn discovers_avenger_style_true_damage_lifesteal_and_kill_reward() {
        let item = NativeHeldItemReductionInput {
            registry_name: "lostinfinity:avenger".to_owned(),
            class_name: "ItemAvenger".to_owned(),
            source_text: r#"
                class ItemAvenger extends ItemSword implements IMaxAttack {
                    public boolean func_77644_a(ItemStack stack, EntityLivingBase target, EntityLivingBase attacker) {
                        CustomDamageResult dr = IMaxAttack.dealTrueDamage(
                            attacker, target, target.getMaxHealth() * 0.5F, Arrays.asList("Aquatic")
                        );
                        float damageDealt = dr.getDamageDealt();
                        if (dr.wasTargetKilled()) {
                            this.killReward(attacker);
                        } else if (dr.didSuccessfulHit()) {
                            attacker.heal(damageDealt);
                        }
                        return true;
                    }
                    private void killReward(EntityLivingBase player) {
                        for (PotionEffect effect : player.getActivePotionEffects()) {
                            int amplifier = effect.getAmplifier() - 1;
                        }
                        player.removeAllEffects();
                        player.heal(player.getMaxHealth());
                    }
                }
            "#.to_owned(),
        };
        let rules = discover_melee_true_damage_items(&[item]);
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].registry_name, "avenger");
        assert!((rules[0].max_health_multiplier - 0.5).abs() < 0.0001);
        assert_eq!(rules[0].damage_classes, vec!["Aquatic"]);
        assert!(rules[0].lifesteal_on_hit);
        assert!(rules[0].cleanse_negative_effects_on_kill);
        assert!(rules[0].reduce_negative_effect_amplifiers);
        assert!(rules[0].heal_to_full_on_kill);

        let java = generate_melee_true_damage_ability_java("com.example", "lostinfinity", &rules);
        assert!(java.contains("LivingDamageEvent.Post"));
        assert!(java.contains("event.getSource().getDirectEntity() != attacker"));
        assert!(java.contains("target.getMaxHealth() * rule.maxHealthMultiplier()"));
        assert!(java.contains("List.of(\"Aquatic\")"));
        assert!(java.contains("attacker.heal(result.getDamageDealt())"));
        assert!(java.contains("player.removeAllEffects()"));
        assert!(java.contains("player.setHealth(player.getMaxHealth())"));
    }

    #[test]
    fn discovers_percentage_true_damage_lifesteal_without_kill_reward() {
        let item = NativeHeldItemReductionInput {
            registry_name: "lostinfinity:life_reaver".to_owned(),
            class_name: "ItemLifeReaver".to_owned(),
            source_text: r#"
                class ItemLifeReaver extends ItemSword {
                    public boolean hitEntity(ItemStack stack, EntityLivingBase target, EntityLivingBase attacker) {
                        CustomDamageResult result = IMaxAttack.dealTrueDamage(
                            attacker, target, target.getMaxHealth() / 4.0F
                        );
                        if (result.didSuccessfulHit()) attacker.heal(result.getDamageDealt());
                        return true;
                    }
                }
            "#.to_owned(),
        };
        let rules = discover_melee_true_damage_items(&[item]);
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].registry_name, "life_reaver");
        assert!((rules[0].max_health_multiplier - 0.25).abs() < 0.0001);
        assert!(rules[0].damage_classes.is_empty());
        assert!(rules[0].lifesteal_on_hit);
        assert!(!rules[0].heal_to_full_on_kill);
    }

    #[test]
    fn discovers_max_health_attack_from_compiled_lost_infinity_item_fixture() {
        let class_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/lost-infinity-1.12.2/xol/lostinfinity/item/weapon/ItemAbyssalCurse.class");
        assert!(class_path.is_file(), "compiled Lost Infinity item fixture must exist");
        let input = NativeHeldItemReductionInput {
            registry_name: "abyssal_curse".to_owned(),
            class_name: "ItemAbyssalCurse".to_owned(),
            source_text: String::new(),
        };
        let potion_dir = tempdir().unwrap();
        let potion_path = potion_dir.path().join("PotionInit.class");
        fs::write(&potion_path, compiled_potion_initializer_fixture()).unwrap();
        let class_files = BTreeMap::from([
            ("ItemAbyssalCurse".to_owned(), class_path),
            ("PotionInit".to_owned(), potion_path),
        ]);
        let rules = discover_max_health_attack_items(&[input], &class_files, &[]);
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].registry_name, "abyssal_curse");
        assert_eq!(rules[0].divisor, 1);
        assert_eq!(rules[0].hit_return_value, Some(true));
        assert_eq!(rules[0].post_hit_effects.len(), 1);
        assert_eq!(rules[0].post_hit_effects[0].effect_registry_name, "blood_toxin");
        assert_eq!(rules[0].post_hit_effects[0].duration_ticks, 200);
        assert!(rules[0].post_hit_effects[0].increment_existing);
        assert_eq!(rules[0].post_hit_effects[0].maximum_amplifier, Some(9));
    }

    #[test]
    fn preserves_held_item_mitigation_when_no_armor_set_is_discovered() {
        let rule = NativeHeldItemReductionRule {
            registry_name: "fractional_guard".to_owned(),
            health_threshold_fraction: Some(0.5),
            above_threshold_reduction: 0.2,
            at_or_below_threshold_reduction: 0.45,
            cooldown_visible_reduction: None,
            charge_tag: None,
            charge_maximum: 0,
            charge_per_max_health_percent: 0.0,
            charge_attack_threshold: 0,
            charge_player_target_divisor: 0,
            charge_other_target_divisor: 0,
            charge_multiplier_divisor: 0,
            true_damage_reduction: Some(0.15),
            damage_type_immunities: Vec::new(),
        };
        let plan = merge_held_item_reductions(None, vec![rule])
            .expect("held-item mitigation must create an equipment adapter by itself");
        assert!(plan.armor_piece_ids.is_empty());
        assert!(plan.armor_sets.is_empty());
        assert_eq!(plan.held_item_reductions.len(), 1);

        let java = generate_equipment_damage_reduction_java(
            "com.example.ported", "ported", Some(&plan)
        );
        assert!(java.contains("HELD_ITEM_RULES = List.of("));
        assert!(java.contains("fractional_guard"));
        assert!(java.contains("player.getHealth() > player.getMaxHealth() * rule.healthThreshold()"));
        assert!(java.contains("applyTrueDamage"));
        assert!(java.contains("TRUE_HELD_ITEM_RULES"));
        assert!(java.contains("cooldownVisibleReduction"));
        assert!(java.contains("held.getItem().isBarVisible(held)"));
    }


    #[test]
    fn left_click_potion_effects_are_not_registered_twice_for_post_damage() {
        let item = NativeHeldItemReductionInput {
            registry_name: "lostinfinity:left_click_venom".into(),
            class_name: "ItemLeftClickVenom".into(),
            source_text: r#"
                class ItemLeftClickVenom extends ItemSword {
                    public boolean onLeftClickEntity(ItemStack stack, EntityPlayer player,
                            EntityLivingBase target) {
                        target.addPotionEffect(new PotionEffect(PotionInit.VENOM, 160, 2));
                        return false;
                    }
                }
            "#.into(),
        };
        let effects = BTreeMap::from([("VENOM".to_owned(), "venom".to_owned())]);
        let rules = discover_melee_potion_effect_items(&[item], &effects);
        assert!(rules.is_empty(),
            "the generated onLeftClickEntity override owns this direct effect; do not add a second LivingDamageEvent.Post application");
    }

    #[test]
    fn source_hurt_enemy_potion_effects_are_not_registered_again_for_post_damage() {
        let item = NativeHeldItemReductionInput {
            registry_name: "lostinfinity:venom_blade".into(),
            class_name: "ItemVenomBlade".into(),
            source_text: r#"
                class ItemVenomBlade extends ItemSword {
                    public boolean hitEntity(ItemStack stack, EntityLivingBase target,
                            EntityLivingBase attacker) {
                        target.addPotionEffect(new PotionEffect(PotionInit.VENOM, 160, 2));
                        attacker.addPotionEffect(new PotionEffect(PotionInit.PHASED, 80, 0));
                        stack.damageItem(1, attacker);
                        return true;
                    }
                }
            "#.into(),
        };
        let effects = BTreeMap::from([
            ("VENOM".to_owned(), "venom".to_owned()),
            ("PHASED".to_owned(), "phased".to_owned()),
        ]);
        let rules = discover_melee_potion_effect_items(&[item], &effects);
        assert!(rules.is_empty(),
            "supported hitEntity effects are emitted in Item#hurtEnemy and must not be duplicated by LivingDamageEvent.Post");
    }

    #[test]
    fn discovers_and_generates_direct_melee_potion_effect_side_effects() {
        let items = vec![NativeHeldItemReductionInput {
            registry_name: "lostinfinity:venom_blade".into(),
            class_name: "ItemVenomBlade".into(),
            source_text: r#"
                class ItemVenomBlade extends ItemSword {
                    public boolean hitEntity(ItemStack stack, EntityLivingBase target, EntityLivingBase attacker) {
                        target.addPotionEffect(new PotionEffect(PotionInit.VENOM, 160, 2));
                        // Unsupported side effect keeps this on the event fallback path.
                        attacker.setFire(1);
                        return true;
                    }
                }
            "#.into(),
        }];
        let effects = BTreeMap::from([("VENOM".to_owned(), "venom".to_owned())]);
        let rules = discover_melee_potion_effect_items(&items, &effects);
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].registry_name, "venom_blade");
        assert_eq!(rules[0].effect_registry_name, "venom");
        assert_eq!(rules[0].duration_ticks, 160);
        assert_eq!(rules[0].amplifier, 2);

        let java = generate_melee_potion_effects_java("com.example", "ported", &rules);
        assert!(java.contains("MeleePotionEffects"));
        assert!(java.contains("ResourceLocation.fromNamespaceAndPath(\"ported\", \"venom_blade\")"));
        assert!(java.contains("ResourceLocation.fromNamespaceAndPath(\"ported\", \"venom\")"));
        assert!(java.contains("new MobEffectInstance(effect, rule.durationTicks(), rule.amplifier())"));
        assert!(java.contains("LivingDamageEvent.Post"));
    }

    #[test]
    fn discovers_sword_of_reverberance_charge_and_release_generically() {
        let source = r#"
            class ItemResonantSword extends ItemSword implements IMaxAttack, IMaxReducible {
                public boolean func_77644_a(ItemStack stack, EntityLivingBase target, EntityLivingBase attacker) {
                    EntityPlayer player = (EntityPlayer)attacker;
                    int charge = stack.func_77978_p().func_74762_e("sword_charge");
                    if (charge >= 10) {
                        int percent_multi = Math.floorDiv(charge, 10);
                        int divBase = 10;
                        if (!(target instanceof EntityPlayer)) divBase = 30;
                        IMaxAttack.dealMaxHealth(player, target, divBase, (float)percent_multi);
                        stack.func_77978_p().func_74768_a("sword_charge", 0);
                    }
                    return false;
                }
                public float reduceMaxDamage(EntityPlayer player, boolean isMainHand, float damage, float reductionMultiplier, ItemStack stack) {
                    if (!stack.func_77942_o()) {
                        stack.func_77982_d(new NBTTagCompound());
                        stack.func_77978_p().func_74768_a("sword_charge", 0);
                    }
                    float newMulti = reductionMultiplier - 0.1F;
                    int chargeGained = Math.round(damage / player.func_110138_aP() * 100.0F);
                    int newChargeTotal = stack.func_77978_p().func_74762_e("sword_charge") + chargeGained;
                    if (newChargeTotal > 250) newChargeTotal = 250;
                    stack.func_77978_p().func_74768_a("sword_charge", newChargeTotal);
                    return newMulti;
                }
            }
        "#;
        let rules = discover_held_item_reductions(&[NativeHeldItemReductionInput {
            registry_name: "example:resonant_sword".into(),
            class_name: "ItemResonantSword".into(),
            source_text: source.into(),
        }]);
        assert_eq!(rules.len(), 1);
        let rule = &rules[0];
        assert!((rule.above_threshold_reduction - 0.1).abs() < 0.001);
        assert_eq!(rule.charge_tag.as_deref(), Some("sword_charge"));
        assert_eq!(rule.charge_maximum, 250);
        assert!((rule.charge_per_max_health_percent - 100.0).abs() < 0.001);
        assert_eq!(rule.charge_attack_threshold, 10);
        assert_eq!(rule.charge_player_target_divisor, 10);
        assert_eq!(rule.charge_other_target_divisor, 30);
        assert_eq!(rule.charge_multiplier_divisor, 10);

        let plan = merge_held_item_reductions(None, rules).unwrap();
        let generated = generate_equipment_damage_reduction_java("com.example", "example", Some(&plan));
        assert!(generated.contains("chargeTag"));
        assert!(generated.contains("CombatDamage.dealMaxHealthDamage(player, target, divisor, multiplier)"));
        assert!(generated.contains("Math.floorDiv(charge, rule.chargeMultiplierDivisor())"));
        assert!(generated.contains("customData.putInt(rule.chargeTag(), updated)"));
    }

    #[test]
    fn discovers_target_and_attacker_effect_damage_rules_from_source() {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("PotionInit.java"), r#"
            class PotionInit {
                static final Potion VULNERABILITY = new PotionBasic("vulnerability", false);
                static final Potion IRONHEART = new PotionBasic("ironheart", false);
                static final Potion ADRENALINE = new PotionBasic("adrenaline", false);
                static final Potion SHATTERED = new PotionBasic("shattered", false);
            }
        "#).unwrap();
        fs::write(dir.path().join("CombatMath.java"), r#"
            class CombatMath {
                static float targetEffects(Entity attacker, EntityLivingBase target, float damage) {
                    float newDmg = damage;
                    if (target.hasEffect(PotionInit.VULNERABILITY)) {
                        int level = target.getEffect(PotionInit.VULNERABILITY).getAmplifier();
                        newDmg = damage * (1.2F + 0.2F * (float)level);
                    }
                    if (target.hasEffect(PotionInit.IRONHEART)) {
                        newDmg = 0.0F;
                    }
                    if (target.hasEffect(PotionInit.SHATTERED)) {
                        newDmg = 0.0F;
                        int level = target.getEffect(PotionInit.SHATTERED).getAmplifier();
                        target.removeEffect(PotionInit.SHATTERED);
                        float multi = 1.0F + (float)level * 0.2F;
                        dealTrueDamage(attacker, target, damage * multi);
                    }
                    return newDmg;
                }
                static float attackerEffects(EntityLivingBase attacker, float damage) {
                    float newDmg = damage;
                    if (attacker.hasEffect(PotionInit.ADRENALINE)) {
                        int level = attacker.getEffect(PotionInit.ADRENALINE).getAmplifier();
                        newDmg = damage * (1.3F + 0.3F * (float)level);
                    }
                    return newDmg;
                }
            }
        "#).unwrap();
        let rules = discover_potion_damage_rules(&[dir.path().to_path_buf()], &BTreeMap::new());
        assert_eq!(rules.len(), 4);
        let vulnerability = rules.iter().find(|rule| rule.effect_registry_name == "vulnerability").unwrap();
        assert!(!vulnerability.applies_to_attacker);
        assert!((vulnerability.base_multiplier - 1.2).abs() < 0.00001);
        assert!((vulnerability.per_level_multiplier - 0.2).abs() < 0.00001);
        let ironheart = rules.iter().find(|rule| rule.effect_registry_name == "ironheart").unwrap();
        assert!(ironheart.deny_damage);
        let shattered = rules.iter().find(|rule| rule.effect_registry_name == "shattered").unwrap();
        assert!(shattered.deny_damage && shattered.consume_effect);
        assert!((shattered.secondary_true_damage_base.unwrap() - 1.0).abs() < 0.00001);
        assert!((shattered.secondary_true_damage_per_level.unwrap() - 0.2).abs() < 0.00001);
        let adrenaline = rules.iter().find(|rule| rule.effect_registry_name == "adrenaline").unwrap();
        assert!(adrenaline.applies_to_attacker);
        assert!((adrenaline.base_multiplier - 1.3).abs() < 0.00001);
        let java = generate_damage_policy_registry_java("com.example.ported", "ported", &rules);
        assert!(java.contains("registerTargetEffectPolicy"));
        assert!(java.contains("registerAttackerEffectPolicy"));
        assert!(java.contains("effect.getAmplifier()"));
        assert!(java.contains("removeEffect(effect.getEffect())"));
        assert!(java.contains("CombatDamage.dealTrueDamage"));
        assert!(java.contains("List.copyOf(entity.getActiveEffects())"));
        assert!(java.contains("boolean allowed = true"));
        assert!(java.contains("float currentAmount = targetDecision.amount()"));
    }

    #[test]
    fn discovers_affinity_chance_dodges_and_damage_class_gates_generically() {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("PotionInit.java"), r#"
            class PotionInit {
                static final Potion AFFINITY = new PotionBasic("affinity", false);
                static final Potion PLANE_SPLIT = new PotionBasic("plane_split", false);
                static final Potion FEARED = new PotionBasic("feared", false);
                static final Potion TERRIFIED = new PotionBasic("terrified", false);
                static final Potion OTHERWORLDLY = new PotionBasic("otherworldly", false);
            }
        "#).unwrap();
        fs::write(dir.path().join("CombatMath.java"), r#"
            class CombatMath {
                float applyEffects(Entity attacker, EntityLivingBase target, float damage, List<String> damageClass) {
                    float newDamage = damage;
                    if (target.hasEffect(PotionInit.AFFINITY)) {
                        int amp = target.getEffect(PotionInit.AFFINITY).getAmplifier();
                        newDamage = Math.max(0.0F, 0.9F - 0.1F * (float)amp);
                    }
                    if (target.hasEffect(PotionInit.PLANE_SPLIT)) {
                        int level = target.getEffect(PotionInit.PLANE_SPLIT).getAmplifier();
                        int roll = target.getRandom().nextInt(100);
                        if (roll <= 10 + 10 * level) postReducedDamage = 0.0F;
                    }
                    if (target.hasEffect(PotionInit.FEARED) && attacker.hasEffect(PotionInit.TERRIFIED)
                            && target.getRandom().nextBoolean()) {
                        postReducedDamage = 0.0F;
                    }
                    if (target.hasEffect(PotionInit.OTHERWORLDLY)
                            && (damageClass == null || !damageClass.contains("Darkborn"))) {
                        postReducedDamage = 0.0F;
                    }
                    return newDamage;
                }
            }
        "#).unwrap();
        let rules = discover_potion_damage_rules(&[dir.path().to_path_buf()], &BTreeMap::new());
        let affinity = rules.iter().find(|rule| rule.effect_registry_name == "affinity").unwrap();
        assert!((affinity.base_multiplier - 0.9).abs() < 0.0001);
        assert!((affinity.per_level_multiplier + 0.1).abs() < 0.0001);
        assert_eq!(affinity.minimum_multiplier, Some(0.0));
        assert!(affinity.absolute_amount);

        let plane_split = rules.iter().find(|rule| rule.effect_registry_name == "plane_split").unwrap();
        assert!((plane_split.random_block_chance.unwrap() - 11.0).abs() < 0.0001);
        assert!((plane_split.random_block_per_level.unwrap() - 10.0).abs() < 0.0001);

        let feared = rules.iter().find(|rule| rule.effect_registry_name == "feared").unwrap();
        assert_eq!(feared.random_block_chance, Some(50.0));
        assert_eq!(feared.required_attacker_effect.as_deref(), Some("terrified"));

        let otherworldly = rules.iter().find(|rule| rule.effect_registry_name == "otherworldly").unwrap();
        assert!(otherworldly.deny_damage);
        assert_eq!(otherworldly.required_damage_class.as_deref(), Some("Darkborn"));

        let java = generate_damage_policy_registry_java("com.example", "ported", &rules);
        assert!(java.contains("context.target().getRandom().nextFloat()"));
        assert!(java.contains("DamageDecision.replace(context, Math.max(0.0F, 0.9F - 0.1F * (effect.getAmplifier() + 0.0F)))"));
        assert!(java.contains("livingAttacker.hasEffect(prerequisite.get())"));
        assert!(java.contains("context.classifications().contains(\"Darkborn\")"));
    }

    #[test]
    fn keeps_potion_true_and_max_health_effects_in_their_original_pipelines() {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("PotionInit.java"), r#"
            class PotionInit {
                static final Potion AFFINITY = new PotionBasic("affinity", false);
                static final Potion PROTECTED = new PotionBasic("protected", false);
                static final Potion VULNERABILITY = new PotionBasic("vulnerability", false);
            }
        "#).unwrap();
        fs::write(dir.path().join("Combat.java"), r#"
            class Combat {
                float dealPotionDamage(EntityLivingBase target, float damage) {
                    float newDamage = damage;
                    if (target.hasEffect(PotionInit.AFFINITY)) {
                        int amp = target.getEffect(PotionInit.AFFINITY).getAmplifier();
                        newDamage = Math.max(0.0F, 0.9F - 0.1F * (float)amp);
                    }
                    return newDamage;
                }
                float dealTrueDamage(Entity attacker, EntityLivingBase target, float damage) {
                    float postReducedDamage = damage;
                    if (target.hasEffect(PotionInit.PROTECTED)) {
                        postReducedDamage = 0.0F;
                    }
                    return postReducedDamage;
                }
                float performTargetPotionChecks(Entity attacker, EntityLivingBase target, float damage) {
                    float newDmg = damage;
                    if (target.hasEffect(PotionInit.VULNERABILITY)) {
                        int level = target.getEffect(PotionInit.VULNERABILITY).getAmplifier();
                        newDmg = damage * (1.2F + 0.2F * (float)level);
                    }
                    return newDmg;
                }
            }
        "#).unwrap();

        let rules = discover_potion_damage_rules(&[dir.path().to_path_buf()], &BTreeMap::new());
        let affinity = rules.iter().find(|rule| rule.effect_registry_name == "affinity").unwrap();
        let protected = rules.iter().find(|rule| rule.effect_registry_name == "protected").unwrap();
        let vulnerability = rules.iter().find(|rule| rule.effect_registry_name == "vulnerability").unwrap();
        assert_eq!(affinity.damage_channel, "potion_damage");
        assert_eq!(protected.damage_channel, "true_damage");
        assert_eq!(vulnerability.damage_channel, "max_health_damage");

        let policies = generate_damage_policy_registry_java("com.example", "ported", &rules);
        assert!(policies.contains(r#"if (!"potion_damage".equals(context.damageType()))"#));
        assert!(policies.contains(r#"if (!"true_damage".equals(context.damageType()))"#));
        assert!(policies.contains(r#"if (!"max_health_damage".equals(context.damageType()))"#));
        assert!(policies.contains("evaluatePotionEffects"));
    }

    #[test]
    fn discovers_sword_of_selection_style_name_group_cycle_and_damage() {
        let item = NativeHeldItemReductionInput {
            registry_name: "sword_of_selection".into(),
            class_name: "ItemSwordOfSelection".into(),
            source_text: r#"
                class ItemSwordOfSelection {
                    private static Pattern pattern_ah = Pattern.compile("[a-h]");
                    private static Pattern pattern_io = Pattern.compile("[i-o]");
                    private static Pattern pattern_pz = Pattern.compile("[p-z]");
                    private static Pattern pattern_09 = Pattern.compile("[0-9]");
                    ActionResult func_77659_a(World worldIn, EntityPlayer playerIn, EnumHand handIn) {
                        ItemStack stack = playerIn.func_184586_b(handIn);
                        if (!stack.hasTagCompound()) {
                            stack.func_77982_d(new NBTTagCompound());
                            stack.func_77978_p().func_74757_a("cycling_style", true);
                            stack.func_77978_p().func_74768_a("characters_data", 0);
                        } else {
                            stack.func_77978_p().func_74757_a("cycling_style", !stack.func_77978_p().func_74767_n("cycling_style"));
                        }
                        return super.func_77659_a(worldIn, playerIn, handIn);
                    }
                    boolean func_77644_a(ItemStack stack, EntityLivingBase target, EntityLivingBase attacker) {
                        String hit_name = target.getName().toLowerCase();
                        if (!hit_name.isEmpty() && this.regexMatch(stack.getTagCompound().getInteger("characters_data"), hit_name.substring(0, 1))) {
                            IMaxAttack.dealMaxHealth(attacker, target, 2, 3.0F);
                        }
                        return true;
                    }
                    private boolean regexMatch(int selection, String ch) {
                        switch (selection) {
                            case 0: return pattern_ah.matcher(ch).matches();
                            case 1: return pattern_io.matcher(ch).matches();
                            case 2: return pattern_pz.matcher(ch).matches();
                            case 3: return pattern_09.matcher(ch).matches();
                            default: return false;
                        }
                    }
                    public void heldTick(EntityPlayer player, EnumHand hand, ItemStack stack) {
                        if (stack.getTagCompound().hasKey("cycling_style") && player.ticksExisted % 5 == 0 && stack.getTagCompound().getBoolean("cycling_style")) {
                            int data = stack.getTagCompound().getInteger("characters_data");
                            if (data < 3) ++data; else data = 0;
                            stack.getTagCompound().setInteger("characters_data", data);
                        }
                    }
                }
            "#.into(),
        };
        let rules = discover_name_selection_items(&[item]);
        assert_eq!(rules.len(), 1);
        let rule = &rules[0];
        assert_eq!(rule.registry_name, "sword_of_selection");
        assert_eq!(rule.group_tag, "characters_data");
        assert_eq!(rule.cycling_tag, "cycling_style");
        assert_eq!(rule.cycle_interval_ticks, 5);
        assert!(rule.toggle_on_right_click, "Sword of Selection toggles from its right-click source hook");
        assert_eq!(rule.damage_divisor, 2);
        assert_eq!(rule.damage_multiplier, 3.0);
        assert_eq!(rule.group_patterns, vec!["[a-h]", "[i-o]", "[p-z]", "[0-9]"]);

        let java = generate_name_selection_ability_java("com.example", "example", &rules);
        assert!(java.contains("PlayerInteractEvent.RightClickItem"));
        assert!(java.contains("PlayerTickEvent.Post"));
        assert!(java.contains("rule.toggleOnRightClick()"));
        assert!(java.contains("LivingDamageEvent.Post"));
        assert!(java.contains("event.getSource().getDirectEntity() != player"));
        assert!(java.contains("targetName.substring(0, 1).matches(rule.patterns().get(selected))"));
        assert!(java.contains("CombatDamage.dealMaxHealthDamage(player, target, rule.damageDivisor(), rule.damageMultiplier())"));
        assert!(java.contains("rule.damageDivisor() <= 0"));
        assert!(java.contains("rule.cyclingTag()"));
        assert!(java.contains("player.tickCount % rule.cycleIntervalTicks() == 0"));
        assert!(java.contains("Math.floorMod(selected + 1, rule.patterns().size())"));
        assert!(java.contains("data.putInt(rule.groupTag(), selected)"));
        assert!(java.contains("modport_name_selection_model"));
        assert!(java.contains("!stack.has(DataComponents.CUSTOM_MODEL_DATA)"));
        assert!(java.contains("event.setCanceled(true)"));
        assert!(java.contains("player.level().playSound(null, player.blockPosition()"));
        assert!(java.contains("new CustomModelData(selected)"));
        assert!(!java.contains("new CustomModelData(selected + 1)"));
        // Attack filtering/damage is emitted by the max-health item adapter;
        // this listener owns one-step selection changes and their cycle sound.
        assert!(!java.contains("AttackEntityEvent"));

        let mut multiple_rules = rules.clone();
        let mut second_rule = rule.clone();
        second_rule.registry_name = "sniper_of_selection".to_owned();
        second_rule.cycling_tag = "alternate_cycle_key".to_owned();
        second_rule.cycle_interval_ticks = 9;
        second_rule.toggle_on_right_click = false;
        multiple_rules.push(second_rule);
        let multiple_java = generate_name_selection_ability_java(
            "com.example", "example", &multiple_rules
        );
        assert!(multiple_java.contains("),\n        new Rule("));
        assert!(!multiple_java.contains("),\\n        new Rule("));
        assert!(multiple_java.contains("\"alternate_cycle_key\", 9, false"));
    }

    #[test]
    fn discovers_mode_switch_melee_with_nonstandard_stack_parameter_names() {
        let item = NativeHeldItemReductionInput {
            registry_name: "lostinfinity:bladesofduality".into(),
            class_name: "ItemBladesOfDuality".into(),
            source_text: r#"
                class ItemBladesOfDuality {
                    boolean hit(ItemStack heldStack, EntityLivingBase target, EntityLivingBase attacker) {
                        if (this.isMode(heldStack)) {
                            if (target.field_70163_u > (double)100.0F) {
                                IMaxAttack.dealMaxHealth(attacker, target, 1);
                            }
                        } else if (attacker instanceof EntityPlayerMP) {
                            target.field_70181_x = (double)4.0F;
                            attacker.field_70181_x = (double)4.0F;
                        }
                        this.toggleMode(heldStack);
                        return true;
                    }
                    private void toggleMode(ItemStack modeStack) {
                        this.setMode(modeStack, !this.isMode(modeStack));
                    }
                    private void setMode(ItemStack itemIn, boolean enabled) {
                        itemIn.func_77978_p().func_74757_a("mode", enabled);
                    }
                    private boolean isMode(ItemStack selectedStack) {
                        return selectedStack.func_77978_p().func_74767_n("mode");
                    }
                }
            "#.into(),
        };

        let rules = discover_mode_switch_melee_items(&[item]);
        assert_eq!(rules.len(), 1);
        let rule = &rules[0];
        assert_eq!(rule.registry_name, "bladesofduality");
        assert_eq!(rule.mode_tag, "mode");
        assert_eq!(rule.max_health_divisor, 1);
        assert_eq!(rule.launch_velocity_y, 4.0);
        assert!(rule.launch_attacker);

        let java = generate_mode_switch_melee_java("com.example", "lostinfinity", &rules);
        // Both player and direct target use the shared synchronized launch helper.
        assert!(java.contains("if (rule.launchAttacker()) launch(player, rule.launchY());"));
        assert!(java.contains("launch(directTarget, rule.launchY());"));
        assert!(java.contains("entity.setDeltaMovement(0.0D, velocityY, 0.0D);"));
        assert!(java.contains("serverPlayer.connection.send(new ClientboundSetEntityMotionPacket(serverPlayer))"));
        assert!(java.contains("new Rule(ResourceLocation.fromNamespaceAndPath(\"lostinfinity\", \"bladesofduality\")"));
    }


    #[test]
    fn discovers_right_click_potion_effects_on_the_ray_traced_target() {
        let item = NativeHeldItemReductionInput {
            registry_name: "lostinfinity:contagionater".into(),
            class_name: "ItemContagionater".into(),
            source_text: r#"
                public class ItemContagionater extends ItemCooldown {
                    public ActionResult<ItemStack> func_77659_a(
                        World worldIn, EntityPlayer playerIn, EnumHand handIn
                    ) {
                        ItemStack stack = playerIn.func_184586_b(handIn);
                        if (!this.showDurabilityBar(stack)) {
                            CustomRayTraceResult trace_result = this.entityTrace(
                                worldIn, playerIn, 45, EntityLivingBase.class);
                            if (trace_result != null && trace_result.getResultEntity() != null) {
                                EntityLivingBase hit_entity =
                                    (EntityLivingBase)trace_result.getResultEntity();
                                hit_entity.func_70690_d(new PotionEffect(PotionInit.PLAGUE, 500, 5));
                                hit_entity.func_70690_d(new PotionEffect(PotionInit.CONTAGIOUS, 500));
                            }
                        }
                        return super.func_77659_a(worldIn, playerIn, handIn);
                    }
                    protected int getCooldown() { return 100; }
                }
            "#.into(),
        };
        let effects = BTreeMap::from([
            ("PLAGUE".to_owned(), "lostinfinity:plague".to_owned()),
            ("CONTAGIOUS".to_owned(), "lostinfinity:contagious".to_owned()),
        ]);
        let rules = discover_right_click_target_effect_items(&[item], &effects);
        assert_eq!(rules.len(), 1);
        let rule = &rules[0];
        assert_eq!(rule.registry_name, "contagionater");
        assert_eq!(rule.range, 45.0);
        assert_eq!(rule.cooldown_ticks, 2);
        assert!(rule.require_bar_hidden);
        assert_eq!(rule.effects.len(), 2);
        assert_eq!(rule.effects[0].effect_registry_name, "lostinfinity:plague");
        assert_eq!((rule.effects[0].duration_ticks, rule.effects[0].amplifier), (500, 5));
        assert_eq!(rule.effects[1].effect_registry_name, "lostinfinity:contagious");
        assert_eq!((rule.effects[1].duration_ticks, rule.effects[1].amplifier), (500, 0));
    }

    #[test]
    fn discovers_right_click_mode_gates_with_nonstandard_stack_parameter_names() {
        let item = NativeHeldItemReductionInput {
            registry_name: "lostinfinity:venom_ray".into(),
            class_name: "ItemVenomRay".into(),
            source_text: r#"
                class ItemVenomRay {
                    ActionResult func_77659_a(World worldIn, EntityPlayer playerIn, EnumHand handIn) {
                        ItemStack heldStack = playerIn.getHeldItem(handIn);
                        if (this.isMode(heldStack)) {
                            CustomRayTraceResult result = this.entityTrace(
                                worldIn, playerIn, 45, EntityLivingBase.class);
                            if (result != null && result.getResultEntity() instanceof EntityLivingBase) {
                                EntityLivingBase hitEntity = (EntityLivingBase)result.getResultEntity();
                                IMaxAttack.dealMaxHealth(playerIn, hitEntity, 10);
                            }
                        }
                        return super.func_77659_a(worldIn, playerIn, handIn);
                    }
                    private boolean isMode(ItemStack selectedStack) {
                        return selectedStack.getTagCompound().getBoolean("mode");
                    }
                }
            "#.into(),
        };
        let rule = source_right_click_max_health_rule(&item, &BTreeMap::new()).unwrap();
        assert_eq!(rule.registry_name, "venom_ray");
        assert_eq!(rule.required_stack_boolean_tag.as_deref(), Some("mode"));
        assert_eq!(rule.required_stack_boolean_value, Some(true));
        assert_eq!(rule.divisor, 10);
    }

    #[test]
    fn discovers_mode_update_helpers_with_nonstandard_stack_parameter_names() {
        let item = NativeHeldItemReductionInput {
            registry_name: "lostinfinity:mode_blade".into(),
            class_name: "ItemModeBlade".into(),
            source_text: r#"
                class ItemModeBlade {
                    boolean func_77644_a(ItemStack heldStack, EntityLivingBase target, EntityLivingBase attacker) {
                        if (this.isMode(heldStack)) {
                            IMaxAttack.dealMaxHealth(attacker, target, 5);
                        }
                        return true;
                    }
                    public void modeUpdate(ItemStack heldStack) {
                        this.toggleMode(heldStack);
                    }
                    private void toggleMode(ItemStack modeStack) {
                        this.setMode(modeStack, !this.isMode(modeStack));
                    }
                    private void setMode(ItemStack itemIn, boolean enabled) {
                        itemIn.getTagCompound().setBoolean("mode", enabled);
                    }
                    private boolean isMode(ItemStack selectedStack) {
                        return selectedStack.getTagCompound().getBoolean("mode");
                    }
                }
            "#.into(),
        };
        let rules = discover_max_health_attack_items(&[item], &BTreeMap::new(), &[]);
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].required_stack_boolean_tag.as_deref(), Some("mode"));
        assert_eq!(rules[0].mode_toggle_tag.as_deref(), Some("mode"));
    }

    #[test]
    fn discovers_duality_and_convergence_style_mode_switch_melee() {
        let duality = NativeHeldItemReductionInput {
            registry_name: "bladesofduality".into(),
            class_name: "ItemBladesOfDuality".into(),
            source_text: r#"
                class ItemBladesOfDuality {
                    boolean hit(ItemStack stack, EntityLivingBase target, EntityLivingBase attacker) {
                        if (this.isMode(stack)) {
                            if (target.field_70163_u > (double)100.0F) {
                                IMaxAttack.dealMaxHealth(attacker, target, 1);
                            }
                        } else if (attacker instanceof EntityPlayerMP) {
                            target.field_70181_x = (double)4.0F;
                            attacker.field_70181_x = (double)4.0F;
                        }
                        this.toggleMode(stack);
                        return true;
                    }
                    private void toggleMode(ItemStack stack) { this.setMode(stack, !this.isMode(stack)); }
                    private void setMode(ItemStack stack, boolean flag) { stack.func_77978_p().func_74757_a("mode", flag); }
                    private boolean isMode(ItemStack stack) { return stack.func_77978_p().func_74767_n("mode"); }
                }
            "#.into(),
        };
        let convergence = NativeHeldItemReductionInput {
            registry_name: "bladesofconvergence".into(),
            class_name: "ItemBladesOfConvergence".into(),
            source_text: r#"
                class ItemBladesOfConvergence {
                    boolean hit(ItemStack stack, EntityLivingBase target, EntityLivingBase attacker) {
                        if (this.isMode(stack)) {
                            for (EntityLivingBase nearPl : attacker.getEntitiesWithinAABB(
                                attacker.func_174813_aQ().func_72314_b((double)15.0F,(double)15.0F,(double)15.0F))) {
                                if (nearPl.field_70163_u > (double)100.0F) {
                                    IMaxAttack.dealMaxHealth(attacker, nearPl, 1);
                                }
                            }
                        } else if (attacker instanceof EntityPlayerMP) {
                            attacker.field_70181_x = (double)4.0F;
                            for (EntityLivingBase nearPl : attacker.getEntitiesWithinAABB(
                                attacker.func_174813_aQ().func_72314_b(15.0D,15.0D,15.0D))) {
                                nearPl.field_70181_x = (double)4.0F;
                            }
                        }
                        this.toggleMode(stack);
                        return true;
                    }
                    private void toggleMode(ItemStack stack) { this.setMode(stack, !this.isMode(stack)); }
                    private void setMode(ItemStack stack, boolean flag) { stack.func_77978_p().func_74757_a("mode", flag); }
                    private boolean isMode(ItemStack stack) { return stack.func_77978_p().func_74767_n("mode"); }
                }
            "#.into(),
        };
        let rules = discover_mode_switch_melee_items(&[duality, convergence]);
        assert_eq!(rules.len(), 2);
        let duality = rules.iter().find(|rule| rule.registry_name == "bladesofduality").unwrap();
        assert_eq!(duality.mode_tag, "mode");
        assert_eq!(duality.max_health_divisor, 1);
        assert_eq!(duality.target_y_min, Some(100.0));
        assert_eq!(duality.area_radius, None);
        assert_eq!(duality.launch_velocity_y, 4.0);
        assert_eq!(duality.launch_area_radius, None);
        assert!(duality.launch_attacker);

        let convergence = rules.iter().find(|rule| rule.registry_name == "bladesofconvergence").unwrap();
        assert_eq!(convergence.area_radius, Some(15.0));
        assert_eq!(convergence.launch_area_radius, Some(15.0));
        assert_eq!(convergence.target_y_min, Some(100.0));
    }

    #[test]
    fn generates_registry_driven_duality_mode_switch_runtime() {
        let java = generate_mode_switch_melee_java("com.example", "example", &[
            NativeModeSwitchMeleeRule {
                registry_name: "bladesofconvergence".into(),
                mode_tag: "mode".into(),
                max_health_divisor: 1,
                target_y_min: Some(100.0),
                area_radius: Some(15.0),
                launch_velocity_y: 4.0,
                launch_area_radius: Some(15.0),
                launch_attacker: true,
            }
        ]);
        assert!(java.contains("AttackEntityEvent"));
        assert!(java.contains("if (event.isCanceled()) return;"));
        assert!(java.contains("LivingKnockBackEvent"));
        assert!(java.contains("preserveLaunchThroughVanillaKnockback"));
        assert!(java.contains("PENDING_LAUNCHES.put(directTarget.getUUID(), rule.launchY())"));
        assert!(java.contains("event.setCanceled(true)"));
        assert!(java.contains("ClientboundSetEntityMotionPacket(serverPlayer)"));
        assert!(java.contains("ServerTickEvent.Post"));
        assert!(java.contains("candidate.getY() > rule.targetYMin()"));
        assert!(java.contains("CombatDamage.dealMaxHealthDamage(player, target, rule.divisor(), 1.0F)"));
        assert!(java.contains("launch(directTarget, rule.launchY())"));
        assert!(java.contains("tag.putBoolean(rule.modeTag(), nextMode)"));
        assert!(java.contains("candidate != player && candidate != directTarget"));
        assert!(java.contains("new CustomModelData(nextMode ? 2 : 1)"));
    }

    #[test]
    fn generates_registry_driven_potion_scaled_chain_ray_runtime() {
        let rules = vec![NativeRightClickMaxHealthRule {
            registry_name: "chain_of_venoms".into(),
            divisor: 10,
            damage_multiplier: 1.0,
            health_conditions: NativeMaxHealthAttackHealthConditions::default(),
            range: 45.0,
            cooldown_ticks: 6,
            target_effect_count_multiplier: true,
            required_stack_boolean_tag: None,
            required_stack_boolean_value: None,
            chain_extra_targets: 4,
            chain_radius: 10.0,
            require_not_sneaking: true,
            require_block_target: false,
            require_bar_hidden: false,
            area_radius: 0.0,
            target_effect: None,
            effect_level_offset: None,
            effect_base_level: None,
            apply_target_effect_duration: None,
            apply_effect_level_from_multiplier: false,
            name_prefix_group_tag: None,
            name_prefix_patterns: Vec::new(),
            target_lives_to_remove: None,
        }];
        let java = generate_right_click_max_health_java("com.example", "example", &rules);
        assert!(java.contains("PlayerInteractEvent.RightClickItem"));
        assert!(java.contains("player.getLookAngle().scale(rule.range())"));
        assert!(java.contains("for (int step = 0; step < rule.chainExtraTargets(); step++)"));
        assert!(java.contains("from.getBoundingBox().inflate(rule.chainRadius())"));
        assert!(java.contains("rule.requireBlockTarget()"));
        assert!(java.contains("ClipContext.Fluid.ANY"));
        assert!(java.contains("new AABB(blockHit.getBlockPos()).inflate(rule.areaRadius())"));
        assert!(java.contains("player.getCooldowns().isOnCooldown(stack.getItem())") && java.contains("stack.getItem().isBarVisible(stack)"));
        assert!(java.contains("target.getActiveEffects().size()"));
        assert!(java.contains("CombatDamage.dealMaxHealthDamage(player, target, rule.divisor(), multiplier)"));
        assert!(java.contains("chain_of_venoms"));
    }

    #[test]
    fn discovers_effect_level_scaled_ray_weapon_and_successful_stack_growth() {
        let source = r#"
            class ArcZapper {
                public ActionResult func_77659_a(World worldIn, EntityPlayer playerIn, EnumHand handIn) {
                    CustomRayTraceResult result = this.entityTrace(worldIn, playerIn, 45, EntityLivingBase.class);
                    if (result != null && result.getResultEntity() != null) {
                        EntityLivingBase hit_entity = (EntityLivingBase)result.getResultEntity();
                        int level = 1;
                        if (hit_entity.func_70644_a(PotionInit.SHOCKED)) {
                            level = hit_entity.func_70660_b(PotionInit.SHOCKED).func_76458_c() + 1;
                        }
                        if (IMaxAttack.dealMaxHealth(playerIn, hit_entity, 10, (float)level).didSuccessfulHit()) {
                            hit_entity.func_70690_d(new PotionEffect(PotionInit.SHOCKED, 80, level));
                        }
                    }
                    return super.func_77659_a(worldIn, playerIn, handIn);
                }
                protected int getCooldown() { return 100; }
            }
        "#;
        let item = NativeHeldItemReductionInput {
            registry_name: "lis:arc_zapper".into(),
            class_name: "ItemArcZapper".into(),
            source_text: source.into(),
        };
        let effects = BTreeMap::from([
            ("SHOCKED".to_owned(), "shocked".to_owned()),
        ]);
        let rule = source_right_click_max_health_rule(&item, &effects).unwrap();
        assert_eq!(rule.registry_name, "arc_zapper");
        assert_eq!(rule.divisor, 10);
        assert_eq!(rule.range, 45.0);
        assert_eq!(rule.cooldown_ticks, 2);
        assert_eq!(rule.target_effect.as_deref(), Some("shocked"));
        assert_eq!(rule.effect_level_offset, Some(1));
        assert_eq!(rule.effect_base_level, Some(1));
        assert_eq!(rule.apply_target_effect_duration, Some(80));
        assert!(rule.apply_effect_level_from_multiplier);

        let java = generate_right_click_max_health_java("com.example", "lis", &[rule]);
        assert!(java.contains("target.getEffect(effectHolder.get())"));
        assert!(java.contains("activeEffect.getAmplifier() + rule.effectLevelOffset()"));
        assert!(java.contains("new net.minecraft.world.effect.MobEffectInstance("));
        assert!(java.contains("applyTargetEffectDuration() > 0"));
        assert!(java.contains("arc_zapper"));
    }

    #[test]
    fn discovers_block_aimed_area_max_health_weapon() {
        let source = r#"
            class AreaStaff {
                ActionResult func_77659_a(World worldIn, EntityPlayer playerIn, EnumHand handIn) {
                    ItemStack stack = playerIn.getHeldItem(handIn);
                    if (!this.showDurabilityBar(stack)) {
                        RayTraceResult hit = this.func_77621_a(worldIn, playerIn, true);
                        if (hit == null || hit.typeOfHit != Type.BLOCK) return ActionResult.PASS;
                        BlockPos result = hit.getBlockPos();
                        AxisAlignedBB area = new AxisAlignedBB(
                            result.func_177982_a(-5, -5, -5), result.func_177982_a(5, 5, 5));
                        for (EntityLivingBase target : worldIn.getEntitiesWithinAABB(
                            EntityLivingBase.class, area)) {
                            IMaxAttack.dealMaxHealth(playerIn, target, 8);
                        }
                        stack.getTagCompound().setLong("lastUse", System.currentTimeMillis());
                    }
                    return super.func_77659_a(worldIn, playerIn, handIn);
                }
                protected RayTraceResult func_77621_a(World worldIn, EntityPlayer playerIn, boolean useLiquids) {
                    double distance = (double)40.0F;
                    Vec3d end = playerIn.getLook(1.0F).scale(distance);
                    return worldIn.rayTraceBlocks(start, end, useLiquids, !useLiquids, false);
                }
                public boolean showDurabilityBar(ItemStack stack) {
                    long maxDelay = TimeUnit.SECONDS.toMillis(3L);
                    return System.currentTimeMillis() - stack.getTagCompound().getLong("lastUse") <= maxDelay;
                }
            }
        "#;
        let input = NativeHeldItemReductionInput {
            registry_name: "moonglow_wand".into(),
            class_name: "AreaStaff".into(),
            source_text: source.into(),
        };
        let rules = discover_right_click_max_health_items(&[input]);
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].registry_name, "moonglow_wand");
        assert_eq!(rules[0].divisor, 8);
        assert_eq!(rules[0].range, 40.0);
        assert_eq!(rules[0].cooldown_ticks, 60);
        assert!(rules[0].require_block_target);
        assert_eq!(rules[0].area_radius, 5.0);
    }

    #[test]
    fn generates_shift_right_click_mode_toggle_for_item_nbt_flag() {
        let mut rule = NativeMaxHealthAttackItemRule {
            registry_name: "cane_of_venoms".into(),
            divisor: 5,
            multiplier: 1.0,
            hit_return_value: Some(true),
            post_hit_effects: Vec::new(),
            health_conditions: NativeMaxHealthAttackHealthConditions::default(),
            health_exchange: false,
            health_exchange_target_players_only: false,
            target_effect_count_multiplier: true,
            required_stack_boolean_tag: Some("bane_mode".into()),
            mode_toggle_tag: Some("bane_mode".into()),
            lifesteal_on_hit: false,
            cooldown_true_damage: None,
        };
        let java = generate_item_mode_toggle_java("com.example", "example", &[rule.clone()]);
        assert!(java.contains("PlayerInteractEvent.RightClickItem"));
        assert!(java.contains("player.isShiftKeyDown()"));
        assert!(java.contains("boolean nextMode = !tag.getBoolean(rule.tag())"));
        assert!(java.contains("tag.putBoolean(rule.tag(), nextMode)"));
        assert!(java.contains("CustomData.of(tag)"));
        assert!(java.contains("cane_of_venoms"));
        rule.mode_toggle_tag = None;
        let empty = generate_item_mode_toggle_java("com.example", "example", &[rule]);
        assert!(empty.contains("No source-backed item mode toggles"));
    }

    #[test]
    fn generates_full_set_armor_aura_tick_handler() {
        let mut plan = NativeEquipmentReductionPlan::default();
        plan.armor_set_auras.push(NativeArmorSetAuraRule {
            registry_names: vec![
                "drain_helmet".into(), "drain_chest".into(), "drain_legs".into(), "drain_boots".into()
            ],
            interval_ticks: 10,
            radius_x: 4.0, radius_y: 4.0, radius_z: 4.0,
            target_players_only: true,
            damage_divisor_above_threshold: 20,
            damage_divisor_below_threshold: None,
            health_threshold_fraction: None,
            heal_per_target_above_fraction: 0.02,
            heal_per_target_below_fraction: None,
            heal_cap_above_fraction: 0.1,
            heal_cap_below_fraction: None,
            excluded_entity_classes: Vec::new(),
            blocked_effect_registry_names: Vec::new(),
            required_helmet_boolean_tag: None,
            particle_chance_denominator: 0,
            particles: Vec::new(),
        });
        let java = generate_equipment_damage_reduction_java("com.example", "example", Some(&plan));
        assert!(java.contains("@EventBusSubscriber(modid = NeoForgeMod.MOD_ID)"));
        assert!(java.contains("PlayerTickEvent.Post"));
        assert!(java.contains("worn.containsAll(rule.pieces())"));
        assert!(java.contains("player.getBoundingBox().inflate(rule.radiusX(), rule.radiusY(), rule.radiusZ())"));
        assert!(java.contains("getEntitiesOfClass(Player.class"));
        assert!(java.contains("CombatDamage.dealMaxHealthDamage(player, target, divisor, 1.0F)"));
        assert!(java.contains("drained * player.getMaxHealth() * perTarget"));
    }

    #[test]
    fn generates_vampyreon_prime_aura_exclusions_effect_gate_and_particles() {
        let mut plan = NativeEquipmentReductionPlan::default();
        plan.armor_set_auras.push(NativeArmorSetAuraRule {
            registry_names: vec![
                "vampyreon_prime_helmet".into(), "vampyreon_prime_chestplate".into(),
                "vampyreon_prime_leggings".into(), "vampyreon_prime_boots".into(),
            ],
            interval_ticks: 10,
            radius_x: 25.0, radius_y: 15.0, radius_z: 25.0,
            target_players_only: false,
            damage_divisor_above_threshold: 8,
            damage_divisor_below_threshold: Some(4),
            health_threshold_fraction: Some(0.5),
            heal_per_target_above_fraction: 0.02,
            heal_per_target_below_fraction: Some(0.05),
            heal_cap_above_fraction: 0.25,
            heal_cap_below_fraction: Some(0.5),
            excluded_entity_classes: vec!["EntityImmaterial".into()],
            blocked_effect_registry_names: vec!["lostinfinity:nullified".into()],
            required_helmet_boolean_tag: Some("setBonus".into()),
            particle_chance_denominator: 2,
            particles: vec![NativeArmorSetAuraParticleEffect {
                registry_name: "blood_drop".into(),
                count: 2,
                spread_x: 2.0,
                spread_y: 1.0,
                spread_z: 2.0,
                target_height_offset_fraction: 0.5,
                ignore_range: true,
            }],
        });
        let java = generate_equipment_damage_reduction_java("xol.lostinfinity", "lostinfinity", Some(&plan));
        assert!(java.contains("hasBlockedAuraEffect(player, rule)"));
        assert!(java.contains("helmetSetBonusEnabled(player, rule)"));
        assert!(java.contains("tag.getBoolean(rule.helmetBooleanTag())"));
        assert!(java.contains("isExcludedAuraTarget(target, rule.excludedEntityClasses())"));
        assert!(java.contains("rule.particleChanceDenominator() > 0"));
        assert!(java.contains("level.random.nextInt(rule.particleChanceDenominator()) == 0"));
        assert!(java.contains("BuiltInRegistries.PARTICLE_TYPE.get(particle.particle())"));
        assert!(java.contains("recipient.distanceToSqr(x, y, z) > 8100.0D"));
        assert!(java.contains("level.sendParticles(recipient, simple, particle.ignoreRange()"));
        assert!(java.contains("new AuraParticle(ResourceLocation.fromNamespaceAndPath(\"lostinfinity\", \"blood_drop\"), 2, 2D, 1D, 2D, 0.5D, true)"));
    }

    #[test]
    fn legacy_blood_drop_particle_has_a_registered_client_provider() {
        let registry = generate_legacy_particle_registry_java("xol.lostinfinity", "lostinfinity");
        assert!(registry.contains("BLOOD_DROP"));
        let java = generate_legacy_blood_drop_particle_java("xol.lostinfinity");
        assert!(java.contains("LegacyParticleRegistry.BLOOD_DROP.get()"));
        assert!(java.contains("this.quadSize = random.nextFloat() * 0.1F;"));
        assert!(java.contains("this.quadSize < 2.0F"));
        assert!(java.contains("this.quadSize + 0.01F"));
        assert!(java.contains("this.alpha -= 0.05F"));
    }

    #[test]
    fn generates_separate_fixed_and_max_health_apis() {
        let java = generate_combat_damage_java("com.example.ported", "ported");
        assert!(java.contains("dealMaxHealthDamage"));
        assert!(java.contains("target.getMaxHealth() / (double)divisor"));
        assert!(java.contains("dealTrueDamage"));
        assert!(java.contains("EquipmentDamageReduction.apply(target, amount, result)"));
        let reduction = generate_equipment_damage_reduction_java(
            "com.example.ported", "ported", None
        );
        assert!(reduction.contains("event.getSource().is(DamageTypeTags.BYPASSES_ARMOR)"));
        assert!(reduction.contains("event.setAmount(event.getAmount() * armorMultiplier)"));
        assert!(reduction.contains("private static float armorPieceReductionMultiplier(Player player)"));
        assert!(reduction.contains("modport_armor_reduction_preapplied"));
        assert!(java.contains("modport_armor_reduction_preapplied"));
        assert!(java.contains("try {"));
        assert!(java.contains("finally {"));
        assert!(reduction.contains("return apply(target, result == null ? null : result.getAttacker(), damage, result);"));
        assert!(java.contains("if (!result.wasHitValid()) return result;"));
        assert!(java.contains("dealTrueDamage(new DamageResult(attacker, target, amount, damageClasses)"));
        assert!(java.contains("new DamageSource(type, attacker, attacker)"));
        let result = generate_damage_result_java("com.example.ported");
        assert!(result.contains("getInitialTargetHealth"));
        assert!(result.contains("getTargetEndHealth"));
        assert!(result.contains("damageClassifications"));
        assert!(java.contains("DamagePolicyRegistry.evaluate"));
        assert!(java.contains("DamagePolicyRegistry.evaluatePotionEffects"));
        let policies = generate_damage_policy_registry_java("com.example.ported", "ported", &[]);
        assert!(policies.contains("DamageDecision scale(DamageContext context, float multiplier)"));
        assert!(policies.contains("totalReduction += decision.reductionAmount()"));
        assert!(java.contains("result.addReduction(decision.reductionAmount())"));
        assert!(java.contains("result.addAmplification(decision.amplificationAmount())"));
        assert!(policies.contains("registerGlobalPolicy"));
        assert!(policies.contains("registerDamageTypePolicy"));
        assert!(policies.contains("registerAttackerPolicy"));
        assert!(policies.contains("registerAttackerEffectPolicy"));
        assert!(policies.contains("registerEntityPolicy"));
        assert!(policies.contains("registerTargetEffectPolicy"));
        assert!(policies.contains("applyEffectPolicies(TARGET_EFFECT_POLICIES, target, context)"));
        assert!(policies.contains("instance.getEffect().unwrapKey()"));
        assert!(policies.contains("registerAttackerBiomePolicy"));
        assert!(policies.contains("registerBiomeDamageClasses"));
        assert!(policies.contains("Collections.disjoint"));
        assert!(result.contains("before - after"));
        assert!(result.contains("Math.min(appliedAmount, before)"));
        assert!(java.contains("result.finish(before, target.getHealth(), accepted, amount);"));
        assert!(result.contains("consumedLife"));
        assert!(result.contains("targetLifeTaken = consumedLife"));
        assert!(result.contains("targetKilled = before > 0.0F && after <= 0.0F;"));
    }

    #[test]
    fn recovers_generic_mining_bonus_drops_from_harvest_events() {
        let dir = tempdir().unwrap();
        let source = r#"
            class HarvestHooks {
                void onHarvestBlock(BlockEvent.HarvestDropsEvent event) {
                    if (event.getState().func_177230_c() == Blocks.field_150482_ag) {
                        Item held = player.getHeldItem();
                        if (held == ItemInit.celestialMinersPickaxe && world.rand.nextInt(25) == 1) {
                            event.getDrops().add(new ItemStack(ItemInit.celestialDiamond));
                        }
                    } else if (event.getState().func_177230_c() == Blocks.field_150412_bA) {
                        if (held == ItemInit.celestialMinersPickaxe && world.rand.nextInt(15) == 1) {
                            event.getDrops().add(new ItemStack(ItemInit.celestialEmerald));
                        }
                    } else if (event.getState().func_177230_c() != Blocks.field_150450_ax
                            && event.getState().func_177230_c() != Blocks.field_150439_ay) {
                        if (event.getState().func_177230_c() == Blocks.field_150449_bY) {
                            if (held == ItemInit.celestialMinersPickaxe && world.rand.nextInt(35) == 1) {
                                event.getDrops().add(new ItemStack(ItemInit.celestialQuartz));
                            }
                        } else if (event.getState().func_177230_c() == Blocks.field_150366_p) {
                            if (held == ItemInit.celestialMinersPickaxe && world.rand.nextInt(25) == 1) {
                                event.getDrops().add(new ItemStack(ItemInit.celestialIron));
                            }
                        }
                    } else if (held == ItemInit.celestialMinersPickaxe && world.rand.nextInt(35) == 1) {
                        event.getDrops().add(new ItemStack(ItemInit.celestialRedstone));
                    }
                }
            }
        "#;
        fs::write(dir.path().join("HarvestHooks.java"), source).unwrap();
        let registered_items = vec![
            NativeHeldItemReductionInput { registry_name: "lostinfinity:celestial_miners_pickaxe".into(), class_name: "ItemCelestialMinersPickaxe".into(), source_text: String::new() },
            NativeHeldItemReductionInput { registry_name: "celestial_diamond".into(), class_name: "ItemCelestialDiamond".into(), source_text: String::new() },
            NativeHeldItemReductionInput { registry_name: "celestial_emerald".into(), class_name: "ItemCelestialEmerald".into(), source_text: String::new() },
            NativeHeldItemReductionInput { registry_name: "celestial_quartz".into(), class_name: "ItemCelestialQuartz".into(), source_text: String::new() },
            NativeHeldItemReductionInput { registry_name: "celestial_iron".into(), class_name: "ItemCelestialIron".into(), source_text: String::new() },
            NativeHeldItemReductionInput { registry_name: "celestial_redstone".into(), class_name: "ItemCelestialRedstone".into(), source_text: String::new() },
        ];
        let registered_blocks = Vec::new();
        let rules = discover_mining_bonus_drops(&[dir.path().to_path_buf()], &registered_items, &registered_blocks);
        assert_eq!(rules.len(), 5);
        let lookup = |id: &str| rules.iter().find(|rule| rule.drop_registry_name == id).unwrap();
        assert_eq!(lookup("celestial_diamond").block_registry_names, vec!["minecraft:diamond_ore"]);
        assert_eq!(lookup("celestial_diamond").chance_denominator, 25);
        assert_eq!(lookup("celestial_emerald").block_registry_names, vec!["minecraft:emerald_ore"]);
        assert_eq!(lookup("celestial_emerald").chance_denominator, 15);
        assert_eq!(lookup("celestial_quartz").block_registry_names, vec!["minecraft:nether_quartz_ore"]);
        assert_eq!(lookup("celestial_iron").block_registry_names, vec!["minecraft:iron_ore"]);
        assert_eq!(lookup("celestial_redstone").block_registry_names, vec!["minecraft:redstone_ore"]);
        assert_eq!(lookup("celestial_redstone").chance_denominator, 35);

        let java = generate_mining_bonus_drop_events_java("com.example", "example", &rules);
        assert!(java.contains("BlockDropsEvent"));
        assert!(java.contains("BuiltInRegistries.ITEM.getKey(event.getTool().getItem())"));
        assert!(java.contains("BuiltInRegistries.BLOCK.getKey(event.getState().getBlock())"));
        assert!(java.contains("new ItemEntity(event.getLevel()"));
        assert!(java.contains("event.getLevel().getRandom().nextInt(35) == 1"));
        assert!(java.contains("ModItems.ITEM_CELESTIAL_DIAMOND.get()"));
    }


    #[test]
    fn mining_bonus_recovery_supports_registered_ores_and_multiple_tool_classes() {
        let dir = tempdir().unwrap();
        let source = r#"
            class RegisteredHarvestHooks {
                void onHarvestBlock(BlockEvent.HarvestDropsEvent event) {
                    if (event.getState().getBlock() == BlockInit.emberleaf_ore) {
                        if (event.getHarvester().getHeldItemMainhand().getItem() == ToolInit.starforgePickaxe && world.rand.nextInt(9) == 0) {
                            event.getDrops().add(new ItemStack(ItemInit.emberleaf_shard, 2));
                        }
                    } else if (event.getState().getBlock() == BlockInit.radion_ore) {
                        if (held == ItemInit.celestialMinersPickaxe && world.rand.nextInt(5) == 0) {
                            event.getDrops().add(new ItemStack(BlockInit.radion_fragment, 4));
                        }
                    }
                }
            }
        "#;
        fs::write(dir.path().join("RegisteredHarvestHooks.java"), source).unwrap();

        let registered_items = vec![
            NativeHeldItemReductionInput { registry_name: "lostinfinity:starforge_pickaxe".into(), class_name: "ToolStarforgePickaxe".into(), source_text: String::new() },
            NativeHeldItemReductionInput { registry_name: "lostinfinity:celestial_miners_pickaxe".into(), class_name: "ItemCelestialMinersPickaxe".into(), source_text: String::new() },
            NativeHeldItemReductionInput { registry_name: "lostinfinity:emberleaf_shard".into(), class_name: "ItemEmberleafShard".into(), source_text: String::new() },
        ];
        let registered_blocks = vec![
            ("lostinfinity:emberleaf_ore".to_owned(), "BlockEmberleafOre".to_owned()),
            ("lostinfinity:radion_ore".to_owned(), "BlockRadionOre".to_owned()),
            ("lostinfinity:radion_fragment".to_owned(), "BlockRadionFragment".to_owned()),
        ];
        let rules = discover_mining_bonus_drops(
            &[dir.path().to_path_buf()], &registered_items, &registered_blocks
        );

        assert_eq!(rules.len(), 2);
        let shard = rules.iter().find(|rule| rule.drop_registry_name == "emberleaf_shard").unwrap();
        assert_eq!(shard.tool_registry_name, "starforge_pickaxe");
        assert_eq!(shard.block_registry_names, vec!["lostinfinity:emberleaf_ore"]);
        assert_eq!(shard.chance_denominator, 9);
        assert_eq!(shard.quantity, 2);

        let fragment = rules.iter().find(|rule| rule.drop_registry_name == "lostinfinity:radion_fragment").unwrap();
        assert_eq!(fragment.tool_registry_name, "celestial_miners_pickaxe");
        assert_eq!(fragment.block_registry_names, vec!["lostinfinity:radion_ore"]);
        assert_eq!(fragment.quantity, 4);
    }

    #[test]
    fn extracts_color_specific_tooltip_damage_thresholds_for_right_click_weapons() {
        let source = r#"
            class ItemGalaxyWand {
                private String wep = "";
                ItemGalaxyWand(String regName) { this.wep = regName; }
                void tooltip(List<String> tooltip) {
                    switch (this.wep) {
                        case "moonglow_wand":
                            tooltip.add("While Above 80% Life:");
                            tooltip.add("Deal 15% Max Health Damage");
                            break;
                        case "novacron_wand":
                            tooltip.add("To Targets Below 50% Health:");
                            tooltip.add("Deal 10% Max Health Damage");
                            break;
                        case "aurorus_wand":
                            tooltip.add("To Targets Above 50% Health:");
                            tooltip.add("Deal 10% Max Health Damage");
                            break;
                        case "starfire_wand":
                            tooltip.add("While Below 20% Life:");
                            tooltip.add("Deal 20% Max Health Damage");
                    }
                }
            }
        "#;
        let variants = [
            ("moonglow_wand", 15.0, Some(0.8), None, None, None),
            ("novacron_wand", 10.0, None, None, None, Some(0.5)),
            ("aurorus_wand", 10.0, None, None, Some(0.5), None),
            ("starfire_wand", 20.0, None, Some(0.2), None, None),
        ];
        for (id, percent, attacker_min, attacker_max, target_min, target_max) in variants {
            let filtered = crate::conversion::items::lore::filter_legacy_registry_variant(source, id).unwrap();
            let (damage, conditions) = source_tooltip_max_health_attack_profile(&filtered).unwrap();
            assert_eq!(damage, percent);
            assert_eq!(conditions.attacker_health_min_fraction, attacker_min);
            assert_eq!(conditions.attacker_health_max_fraction, attacker_max);
            assert_eq!(conditions.target_health_min_fraction, target_min);
            assert_eq!(conditions.target_health_max_fraction, target_max);
        }
    }


    #[test]
    fn discovers_vitalitus_style_health_exchange_from_actual_hit_hook_shape() {
        let item = NativeHeldItemReductionInput {
            registry_name: "vitalitus".into(),
            class_name: "ItemVitalitus".into(),
            source_text: r#"
                class ItemVitalitus {
                    boolean func_77644_a(ItemStack stack, EntityLivingBase target, EntityLivingBase attacker) {
                        if (target instanceof EntityPlayer && !attacker.world.isRemote) {
                            int target_percentage = Math.round(target.getHealth() / target.getMaxHealth() * 100.0F);
                            int attacker_percentage = Math.round(attacker.getHealth() / attacker.getMaxHealth() * 100.0F);
                            target.setHealth(target.getMaxHealth() * (float)attacker_percentage / 100.0F);
                            attacker.setHealth(attacker.getMaxHealth() * (float)target_percentage / 100.0F);
                        }
                        return true;
                    }
                }
            "#.into(),
        };
        let rules = discover_max_health_attack_items(&[item], &BTreeMap::new(), &[]);
        assert_eq!(rules.len(), 1);
        assert!(rules[0].health_exchange);
        assert!(rules[0].health_exchange_target_players_only);
    }

    #[test]
    fn discovers_bane_mode_potion_scaled_melee_hit_and_toggle() {
        let item = NativeHeldItemReductionInput {
            registry_name: "cane_of_venoms".into(),
            class_name: "ItemCaneOfVenoms".into(),
            source_text: r#"
                class ItemCaneOfVenoms {
                    boolean func_77644_a(ItemStack stack, EntityLivingBase target, EntityLivingBase attacker) {
                        if (this.isBaneMode(stack)) {
                            int potion_count = target.getActiveEffects().size();
                            if (potion_count > 0) IMaxAttack.dealMaxHealth(attacker, target, 5, (float)potion_count);
                        }
                        return true;
                    }
                    private boolean isBaneMode(ItemStack stack) {
                        return stack.getTagCompound().getBoolean("bane_mode");
                    }
                    private void setBaneMode(ItemStack stack, boolean mode) {
                        stack.func_77978_p().func_74757_a("bane_mode", mode);
                    }
                    private void toggleBaneMode(ItemStack stack) {
                        this.setBaneMode(stack, !this.isBaneMode(stack));
                    }
                    public void modeUpdate(ItemStack stack, EntityPlayer player) {
                        this.toggleBaneMode(stack);
                    }
                }
            "#.into(),
        };
        let rules = discover_max_health_attack_items(&[item], &BTreeMap::new(), &[]);
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].divisor, 5);
        assert!(rules[0].target_effect_count_multiplier);
        assert_eq!(rules[0].required_stack_boolean_tag.as_deref(), Some("bane_mode"));
        assert_eq!(rules[0].mode_toggle_tag.as_deref(), Some("bane_mode"));
    }

    #[test]
    fn generates_generic_melee_health_exchange_and_potion_scaled_damage_runtime() {
        let rules = vec![
            NativeMaxHealthAttackItemRule {
                registry_name: "vitalitus".into(),
                divisor: 1,
                multiplier: 0.0,
                hit_return_value: Some(true),
                post_hit_effects: Vec::new(),
                health_conditions: NativeMaxHealthAttackHealthConditions::default(),
                health_exchange: true,
                health_exchange_target_players_only: true,
                target_effect_count_multiplier: false,
                required_stack_boolean_tag: None,
                mode_toggle_tag: None,
                lifesteal_on_hit: false,
                cooldown_true_damage: None,
            },
            NativeMaxHealthAttackItemRule {
                registry_name: "cane_of_venoms".into(),
                divisor: 5,
                multiplier: 1.0,
                hit_return_value: Some(true),
                post_hit_effects: Vec::new(),
                health_conditions: NativeMaxHealthAttackHealthConditions::default(),
                health_exchange: false,
                health_exchange_target_players_only: false,
                target_effect_count_multiplier: true,
                required_stack_boolean_tag: Some("bane_mode".into()),
                lifesteal_on_hit: false,
                mode_toggle_tag: Some("bane_mode".into()),
                cooldown_true_damage: None,
            },
        ];
        let java = generate_melee_max_health_ability_java("com.example", "example", &rules);
        assert!(java.contains("AttackEntityEvent"));
        assert!(java.contains("attackerPercent = Math.round"));
        assert!(java.contains("target.setHealth(target.getMaxHealth() * attackerPercent / 100.0F)"));
        assert!(java.contains("attacker.setHealth(attacker.getMaxHealth() * targetPercent / 100.0F)"));
        assert!(java.contains("target.getActiveEffects().size()"));
        assert!(java.contains("rule.requiredStackBooleanTag()"));
        assert!(java.contains("CombatDamage.dealMaxHealthDamage"));
        assert!(java.contains("vitalitus"));
        assert!(java.contains("cane_of_venoms"));
    }


    #[test]
    fn discovers_rapier_of_revenge_cooldown_gated_true_damage_branch() {
        let item = NativeHeldItemReductionInput {
            registry_name: "lostinfinity:rapier_of_revenge".into(),
            class_name: "ItemRapierOfRevenge".into(),
            source_text: r#"
                class ItemRapierOfRevenge {
                    boolean func_77644_a(ItemStack stack, EntityLivingBase target, EntityLivingBase attacker) {
                        if (!this.isRevengeMode(attacker.getMainHandItem())) {
                            IMaxAttack.dealMaxHealth(attacker, target, 5, 4.0F);
                        } else {
                            IMaxAttack.dealTrueDamage(attacker, target, target.getMaxHealth() * 0.8F);
                        }
                        return true;
                    }
                    boolean isRevengeMode(ItemStack stack) {
                        long lastUse = stack.getTagCompound().getLong("lastUse");
                        long maxDelay = (long)(this.getCooldown() / 3);
                        return System.currentTimeMillis() - lastUse <= maxDelay;
                    }
                    protected int getCooldown() { return 33000; }
                }
            "#.into(),
        };
        let rules = discover_max_health_attack_items(&[item], &BTreeMap::new(), &[]);
        assert_eq!(rules.len(), 1);
        let branch = rules[0].cooldown_true_damage.as_ref().unwrap();
        assert_eq!(branch.last_use_tag, "lastUse");
        assert_eq!(branch.window_millis, 11_000);
        assert!((branch.multiplier - 0.8).abs() < 0.0001);

        let java = generate_melee_max_health_ability_java("com.example", "lostinfinity", &rules);
        assert!(java.contains("rule.cooldownTrueDamageWindowMillis() > 0L"));
        assert!(java.contains("System.currentTimeMillis() - lastUse"));
        assert!(java.contains("target.getMaxHealth() * rule.cooldownTrueDamageMultiplier()"));
        assert!(java.contains("CombatDamage.dealMaxHealthDamage"));
    }

    #[test]
    fn discovers_cane_of_venoms_right_click_mode_and_potion_damage() {
        let item = NativeHeldItemReductionInput {
            registry_name: "lostinfinity:cane_of_venoms".into(),
            class_name: "ItemCaneOfVenoms".into(),
            source_text: r#"
                class ItemCaneOfVenoms {
                    ActionResult func_77659_a(World worldIn, EntityPlayer playerIn, EnumHand handIn) {
                        ItemStack stack = playerIn.func_184586_b(handIn);
                        if (!this.showDurabilityBar(stack) && !this.isBaneMode(stack)) {
                            if (!worldIn.field_72995_K) {
                                CustomRayTraceResult result = this.standardFXTrace(
                                    worldIn, playerIn, 45, EnumParticleTypes.SMOKE_NORMAL,
                                    EntityLivingBase.class);
                                if (result != null && result.getResultEntity() != null) {
                                    EntityLivingBase target = (EntityLivingBase)result.getResultEntity();
                                    int potion_count = target.func_70651_bq().size();
                                    if (potion_count > 0) {
                                        IMaxAttack.dealMaxHealth(playerIn, target, 10, (float)potion_count);
                                    }
                                }
                            }
                        }
                        return super.func_77659_a(worldIn, playerIn, handIn);
                    }
                    private boolean isBaneMode(ItemStack heldStack) {
                        return heldStack.func_77978_p().func_74767_n("bane_mode");
                    }
                    private void setBaneMode(ItemStack modeStack, boolean enabled) {
                        modeStack.func_77978_p().func_74757_a("bane_mode", enabled);
                    }
                    private void toggleBaneMode(ItemStack selectedStack) {
                        this.setBaneMode(selectedStack, !this.isBaneMode(selectedStack));
                    }
                    public void modeUpdate(ItemStack updateStack, EntityPlayer player) {
                        this.toggleBaneMode(updateStack);
                    }
                    protected int getCooldown() { return 100; }
                }
            "#.into(),
        };
        let rules = discover_right_click_max_health_items_with_effects(&[item], &BTreeMap::new());
        assert_eq!(rules.len(), 1);
        let rule = &rules[0];
        assert_eq!(rule.registry_name, "cane_of_venoms");
        assert_eq!(rule.divisor, 10);
        assert_eq!(rule.range, 45.0);
        assert_eq!(rule.cooldown_ticks, 2);
        assert_eq!(rule.required_stack_boolean_tag.as_deref(), Some("bane_mode"));
        assert_eq!(rule.required_stack_boolean_value, Some(false));
        assert!(!rule.require_not_sneaking);
        assert!(rule.require_bar_hidden);
    }

    #[test]
    fn discovers_chain_of_venoms_right_click_chain_and_damage_profile() {
        let item = NativeHeldItemReductionInput {
            registry_name: "lostinfinity:chain_of_venoms".into(),
            class_name: "ItemChainOfVenoms".into(),
            source_text: r#"
                class ItemChainOfVenoms {
                    ActionResult func_77659_a(World worldIn, EntityPlayer playerIn, EnumHand handIn) {
                        ItemStack stack = playerIn.func_184586_b(handIn);
                        if (!this.showDurabilityBar(stack) && !playerIn.func_70093_af()) {
                            CustomRayTraceResult trace = this.standardFXTrace(
                                worldIn, playerIn, 45, EnumParticleTypes.SMOKE_NORMAL,
                                EntityLivingBase.class);
                            if (trace != null && trace.getResultEntity() != null) {
                                EntityLivingBase target = (EntityLivingBase)trace.getResultEntity();
                                ArrayList<EntityLivingBase> hits = this.findChainEnemies(target, playerIn, worldIn);
                                this.renderChains(worldIn, this.createChainRender(worldIn, playerIn, hits));
                                this.dealChainDamage(playerIn, hits);
                            }
                        }
                        return super.func_77659_a(worldIn, playerIn, handIn);
                    }
                    private ArrayList<EntityLivingBase> findChainEnemies(EntityLivingBase target,
                        EntityPlayer playerIn, World worldIn) {
                        ArrayList<EntityLivingBase> entitiesHit = new ArrayList();
                        ArrayList<EntityLivingBase> entitiesVisited = new ArrayList();
                        entitiesVisited.add(playerIn);
                        entitiesVisited.add(target);
                        entitiesHit.add(target);
                        for (int count = 0; count < 4; ++count) {
                            EntityLivingBase chainFrom = entitiesHit.get(entitiesHit.size() - 1);
                            BlockPos pos = chainFrom.func_180425_c();
                            AxisAlignedBB checkBox = new AxisAlignedBB(
                                pos.func_177982_a(-10, -10, -10),
                                pos.func_177982_a(10, 10, 10));
                            EntityLivingBase closest = null;
                            double minDist = 1000.0D;
                            for (EntityLivingBase entity : worldIn.func_72872_a(EntityLivingBase.class, checkBox)) {
                                if (!entitiesVisited.contains(entity)) {
                                    double dist = entity.func_70032_d(chainFrom);
                                    if (dist <= minDist) {
                                        minDist = dist;
                                        closest = entity;
                                    }
                                }
                            }
                            if (closest != null) {
                                entitiesVisited.add(closest);
                                entitiesHit.add(closest);
                            }
                        }
                        return entitiesHit;
                    }
                    private void dealChainDamage(EntityPlayer playerIn, ArrayList<EntityLivingBase> hits) {
                        for (EntityLivingBase target : hits) {
                            int potion_count = target.func_70651_bq().size();
                            if (potion_count > 0) {
                                IMaxAttack.dealMaxHealth(playerIn, target, 10, (float)potion_count);
                            }
                        }
                    }
                    protected int getCooldown() { return 300; }
                }
            "#.into(),
        };
        let rules = discover_right_click_max_health_items_with_effects(&[item], &BTreeMap::new());
        assert_eq!(rules.len(), 1);
        let rule = &rules[0];
        assert_eq!(rule.registry_name, "chain_of_venoms");
        assert_eq!(rule.range, 45.0);
        assert_eq!(rule.divisor, 10);
        assert!(rule.target_effect_count_multiplier);
        assert_eq!(rule.chain_extra_targets, 4);
        assert_eq!(rule.chain_radius, 10.0);
        assert_eq!(rule.cooldown_ticks, 6);
        assert!(rule.require_not_sneaking);
        assert!(rule.require_bar_hidden);
    }

    #[test]
    fn discovers_phantom_blade_teleport_and_effect_transfer_profile() {
        let item = NativeHeldItemReductionInput {
            registry_name: "lostinfinity:phantom_blade".into(),
            class_name: "ItemPhantomBlade".into(),
            source_text: r#"
                class ItemPhantomBlade {
                    ActionResult func_77659_a(World worldIn, EntityPlayer playerIn, EnumHand handIn) {
                        ItemStack stack = playerIn.func_184586_b(handIn);
                        if (!this.showDurabilityBar(stack)) {
                            if (!worldIn.field_72995_K) {
                                CustomRayTraceResult result = this.complexTrace(
                                    worldIn, playerIn, 25, (EnumParticleTypes)null,
                                    0, 0, false, EntityLivingBase.class, 1, 0.3F);
                                if (result != null && result.getResultEntity() != null) {
                                    EntityLivingBase tracedEntity = (EntityLivingBase)result.getResultEntity();
                                    playerIn.func_70634_a(tracedEntity.field_70165_t,
                                        tracedEntity.field_70163_u, tracedEntity.field_70161_v);
                                    List<PotionEffect> effectsToAdd = new ArrayList();
                                    for (PotionEffect effect : playerIn.func_70651_bq()) {
                                        Potion effPot = effect.func_188419_a();
                                        if (effPot.func_76398_f()) {
                                            effectsToAdd.add(effect);
                                        } else if (effPot instanceof PotionBasic) {
                                            PotionBasic basicPot = (PotionBasic)effPot;
                                            if (basicPot.negativeLostEffect()) effectsToAdd.add(effect);
                                        }
                                    }
                                    if (effectsToAdd.size() > 0
                                        && IMaxAttack.dealMaxHealth(playerIn, tracedEntity, 10,
                                            (float)effectsToAdd.size()).didSuccessfulHit()) {
                                        for (PotionEffect effect : effectsToAdd) {
                                            tracedEntity.func_70690_d(effect);
                                        }
                                    }
                                    playerIn.func_70674_bp();
                                }
                            }
                        }
                        return super.func_77659_a(worldIn, playerIn, handIn);
                    }
                    protected int getCooldown() { return 500; }
                }
            "#.into(),
        };
        let rules = discover_phantom_blade_items(&[item]);
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].registry_name, "phantom_blade");
        assert_eq!(rules[0].range, 25.0);
        assert_eq!(rules[0].ray_tolerance, 0.3);
        assert_eq!(rules[0].cooldown_ticks, 10);
        assert_eq!(rules[0].damage_divisor, 10);

        let java = generate_phantom_blade_ability_java("com.example", "lostinfinity", &rules);
        assert!(java.contains("player.removeAllEffects()"));
        assert!(java.contains("if (!transfer.isEmpty())"));
        assert!(java.contains("if (result.didSuccessfulHit())"));
        assert!(java.contains("isNegativeEffect(MobEffectInstance effect)"));
        assert!(java.contains("getMethod(\"negativeLostEffect\")"));
        assert!(java.contains("if (isNegativeEffect(effect))"));
        assert!(java.contains("traced.addEffect(new MobEffectInstance(effect))"));
    }

    #[test]
    fn discovers_headhunter_true_damage_and_held_player_tracker() {
        let item = NativeHeldItemReductionInput {
            registry_name: "lostinfinity:head_hunter".into(),
            class_name: "ItemHeadHunter".into(),
            source_text: r#"
                class ItemHeadHunter {
                    ActionResult func_77659_a(World worldIn, EntityPlayer playerIn, EnumHand handIn) {
                        if (!this.showDurabilityBar(playerIn.func_184586_b(handIn))) {
                            if (!worldIn.field_72995_K) {
                                Vec3d eye = playerIn.func_174824_e(1.0F);
                                Vec3d dir = playerIn.func_70040_Z();
                                for (EntityPlayer other : worldIn.getOnlinePlayers()) {
                                    if (other != playerIn) {
                                        Vec3d delta = eye.func_178788_d(other.func_174824_e(1.0F));
                                        double lSqr = delta.func_189985_c();
                                        if (!(lSqr > (double)250000.0F)) {
                                            AxisAlignedBB closerBB = other.getEntityBoundingBox();
                                            double distance = lSqr * MathHelper.func_181161_i(lSqr);
                                            if (distance > (double)5.0F) {
                                                Vec3d closer = delta.func_186678_a((distance - (double)5.0F) / distance);
                                                closerBB = closerBB.func_191194_a(closer);
                                                distance = (double)5.0F;
                                            }
                                            Vec3d tracePoint = eye.func_178787_e(dir.func_186678_a(distance));
                                            if (closerBB.func_186668_a(tracePoint.field_72450_a - 0.3,
                                                tracePoint.field_72448_b - 0.3, tracePoint.field_72449_c - 0.3,
                                                tracePoint.field_72450_a + 0.3, tracePoint.field_72448_b + 0.3,
                                                tracePoint.field_72449_c + 0.3)) {
                                                IMaxAttack.dealTrueDamage(playerIn, other,
                                                    other.func_110138_aP() * 2.0F);
                                            }
                                        }
                                    }
                                }
                            }
                            this.startCooldown(playerIn.getHeldItem(handIn));
                        }
                        return super.func_77659_a(worldIn, playerIn, handIn);
                    }
                    public void heldTick(EntityPlayer player, EnumHand hand, ItemStack stack) {
                        for (EntityPlayer other : worldIn.getOnlinePlayers()) {
                            if (other != player) {
                                packetHandler.sendToPlayer(player, new PacketHeadHunterUpdate(other));
                            }
                        }
                    }
                    protected int getCooldown() { return 1000; }
                }
            "#.into(),
        };
        let rules = discover_right_click_true_damage_items(&[item]);
        assert_eq!(rules.len(), 1);
        let rule = &rules[0];
        assert_eq!(rule.registry_name, "head_hunter");
        assert_eq!(rule.max_health_multiplier, 2.0);
        assert_eq!(rule.range, 500.0);
        assert_eq!(rule.ray_tolerance, 0.3);
        assert_eq!(rule.cooldown_ticks, 20);
        assert!(rule.track_players_while_held);

        let tracker = generate_headhunter_tracker_java("com.example", "lostinfinity", &rules);
        let client = generate_headhunter_tracker_client_java("com.example", "lostinfinity", &rules);
        let ray = generate_right_click_true_damage_java("com.example", "lostinfinity", &rules);
        assert!(tracker.contains("PacketDistributor.sendToPlayer(viewer"));
        assert!(tracker.contains("target.getX()"));
        assert!(client.contains("RenderGuiEvent.Post"));
        assert!(ray.contains("CombatDamage.dealTrueDamage"));
        assert!(ray.contains("player.getServer().getPlayerList().getPlayers()"));
        assert!(ray.contains("for (net.minecraft.server.level.ServerPlayer target"));
        assert!(ray.contains("target.getBoundingBox()"));
        assert!(ray.contains("target.getMaxHealth() * rule.multiplier()"));
    }

    #[test]
    fn recovers_melee_effect_consumption_true_damage_per_effect_level() {
        let items = vec![NativeHeldItemReductionInput {
            registry_name: "solar_spear".into(),
            class_name: "ItemSolarSpear".into(),
            source_text: r#"
                class ItemSolarSpear {
                    boolean func_77644_a(ItemStack stack, EntityLivingBase target, EntityLivingBase attacker) {
                        if (target.func_70644_a(PotionInit.SHOCKED)) {
                            int level = target.func_70660_b(PotionInit.SHOCKED).func_76458_c() + 1;
                            target.func_184589_d(PotionInit.SHOCKED);
                            IMaxAttack.dealTrueDamage(attacker, target,
                                (float)level * target.func_110138_aP() / 10.0F);
                        }
                        return true;
                    }
                }
            "#.into(),
        }];
        let effects = BTreeMap::from([("SHOCKED".to_owned(), "shocked".to_owned())]);
        let rules = discover_melee_potion_effect_items(&items, &effects);
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].registry_name, "solar_spear");
        assert_eq!(rules[0].effect_registry_name, "shocked");
        assert!(rules[0].consumes_effect);
        assert!((rules[0].true_damage_per_effect_level.unwrap() - 0.1).abs() < 0.00001);
        let java = generate_melee_potion_effects_java("com.example", "ported", &rules);
        assert!(java.contains("target.removeEffect(effect)"));
        assert!(java.contains("active.getAmplifier() + 1"));
        assert!(java.contains("CombatDamage.dealTrueDamage(attacker, target"));
    }

    #[test]
    fn recovers_lifesteal_from_max_health_melee_damage_result() {
        let items = vec![NativeHeldItemReductionInput {
            registry_name: "hyper_knuckle".into(),
            class_name: "ItemHyperKnuckle".into(),
            source_text: r#"
                class ItemHyperKnuckle {
                    boolean func_77644_a(ItemStack stack, EntityLivingBase target, EntityLivingBase attacker) {
                        float damageDealt = IMaxAttack.dealMaxHealth(attacker, target, 4, 3.0F).getDamageDealt();
                        attacker.func_70691_i(damageDealt);
                        return true;
                    }
                }
            "#.into(),
        }];
        let rules = discover_max_health_attack_items(&items, &BTreeMap::new(), &[]);
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].divisor, 4);
        assert!((rules[0].multiplier - 3.0).abs() < 0.00001);
        assert!(rules[0].lifesteal_on_hit);
        let java = generate_melee_max_health_ability_java("com.example", "ported", &rules);
        assert!(java.contains("rule.lifestealOnHit()"));
        assert!(java.contains("attacker.heal(result.getDamageDealt())"));
    }



    #[test]
    fn compiled_hyper_knuckle_secondary_execute_is_discovered_from_its_use_hook() {
        let directory = tempdir().unwrap();
        let class_path = directory.path().join("ItemHyperKnuckle.class");
        fs::write(
            &class_path,
            include_bytes!("../../../tests/fixtures/lost-infinity-1.12.2/xol/lostinfinity/item/weapon/ItemHyperKnuckle.class"),
        ).unwrap();
        let class_files = BTreeMap::from([("ItemHyperKnuckle".to_owned(), class_path)]);
        let items = vec![
            NativeHeldItemReductionInput {
                registry_name: "lostinfinity:hyper_knuckle".to_owned(),
                class_name: "ItemHyperKnuckle".to_owned(),
                source_text: String::new(),
            },
            NativeHeldItemReductionInput {
                registry_name: "lostinfinity:hypercron".to_owned(),
                class_name: "ItemHypercron".to_owned(),
                source_text: String::new(),
            },
        ];

        let rules = discover_hyper_knuckle_execute_items_with_classes(&items, &class_files);
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].registry_name, "hyper_knuckle");
        assert!(rules[0].offhand_item_registry_names.contains(&"hyper_knuckle".to_owned()));
        assert!(rules[0].offhand_item_registry_names.contains(&"hypercron".to_owned()));
        assert_eq!(rules[0].range, 10.0);
        assert_eq!(rules[0].cooldown_ticks, 10);
        assert!((rules[0].target_health_fraction - (1.0 / 3.0)).abs() < 0.0001);
        assert_eq!(rules[0].current_health_damage_multiplier, 2.0);
        assert!(rules[0].teleport_to_target);
        assert!(rules[0].heal_to_full);
        assert_eq!(rules[0].sound_registry_name.as_deref(), Some("execute_effect"));
        assert_eq!(rules[0].sound_category, "PLAYERS");
        assert!((rules[0].sound_volume - 1.0).abs() < 0.0001);
        assert!((rules[0].sound_pitch_base - 0.8).abs() < 0.0001);
        assert!((rules[0].sound_pitch_random_range - 0.4).abs() < 0.0001);
        assert_eq!(rules[0].particle_registry_name.as_deref(), Some("claw_marks"));
        assert_eq!(rules[0].particle_spread, [4.0, 1.0, 4.0]);
        assert_eq!(rules[0].particle_count, 8);
        assert!(rules[0].particle_ignore_range);
    }

    #[test]
    fn hyper_knuckle_execute_generator_emits_offhand_gate_and_execution_effects() {
        let java = generate_hyper_knuckle_execute_java("com.example", "lostinfinity", &[NativeHyperKnuckleExecuteRule {
            registry_name: "hyper_knuckle".to_owned(),
            offhand_item_registry_names: vec!["hyper_knuckle".to_owned(), "hypercron".to_owned()],
            range: 10.0,
            cooldown_ticks: 10,
            target_health_fraction: 1.0 / 3.0,
            current_health_damage_multiplier: 2.0,
            teleport_to_target: true,
            heal_to_full: true,
            sound_registry_name: Some("execute_effect".to_owned()),
            sound_category: "PLAYERS".to_owned(),
            sound_volume: 1.0,
            sound_pitch_base: 0.8,
            sound_pitch_random_range: 0.4,
            particle_registry_name: Some("claw_marks".to_owned()),
            particle_spread: [4.0, 1.0, 4.0],
            particle_count: 8,
            particle_ignore_range: true,
        }]);
        assert!(java.contains("player.getOffhandItem()"));
        assert!(java.contains("selected.getHealth() >= selected.getMaxHealth() *"));
        assert!(java.contains("player.teleportTo(selected.getX(), selected.getY(), selected.getZ())"));
        assert!(java.contains("CombatDamage.dealTrueDamage(player, selected, selected.getHealth() * rule.currentHealthMultiplier())"));
        assert!(java.contains("2.0F"));
        assert!(java.contains("player.setHealth(player.getMaxHealth())"));
        assert!(java.contains("ResourceLocation.fromNamespaceAndPath(\"lostinfinity\", \"execute_effect\")"));
        assert!(java.contains("SoundSource.PLAYERS"));
        assert!(java.contains("rule.soundPitchBase() + player.getRandom().nextFloat() * rule.soundPitchRandomRange()"));
        assert!(java.contains("LegacyParticleRegistry.CLAW_MARKS.get()"));
        assert!(java.contains("selected.getY() + selected.getBbHeight() / 2.0D"));
        assert!(java.contains("rule.particleSpreadX(), rule.particleSpreadY()"));
    }

    #[test]
    fn discovers_compiled_sniper_of_selection_prefix_shots() {
        let directory = tempdir().unwrap();
        let class_path = directory.path().join("ItemSniperOfSelection.class");
        fs::write(
            &class_path,
            include_bytes!("../../../tests/fixtures/lost-infinity-1.12.2/xol/lostinfinity/item/weapon/ItemSniperOfSelection.class"),
        ).unwrap();
        let class_files = BTreeMap::from([("ItemSniperOfSelection".to_owned(), class_path)]);
        let items = vec![NativeHeldItemReductionInput {
            registry_name: "lostinfinity:sniper_of_selection".to_owned(),
            class_name: "ItemSniperOfSelection".to_owned(),
            source_text: String::new(),
        }];

        let rules = discover_compiled_sniper_selection_items_with_classes(&items, &class_files);
        assert_eq!(rules.len(), 1);
        let rule = &rules[0];
        assert_eq!(rule.registry_name, "sniper_of_selection");
        assert_eq!(rule.range, 100.0);
        assert_eq!(rule.divisor, 2);
        assert!((rule.damage_multiplier - 3.0).abs() < 0.0001);
        assert_eq!(rule.cooldown_ticks, 50);
        assert!(rule.require_bar_hidden);
        assert_eq!(rule.name_prefix_group_tag.as_deref(), Some("characters_data"));
        assert_eq!(rule.name_prefix_patterns, vec![
            "[a-h]".to_owned(), "[i-o]".to_owned(), "[p-z]".to_owned(), "[0-9]".to_owned()
        ]);
        assert_eq!(rule.target_lives_to_remove, Some(4));
    }

    #[test]
    fn right_click_max_health_generator_applies_compiled_name_prefix_selection() {
        let mut rule = NativeRightClickMaxHealthRule {
            registry_name: "sniper_of_selection".to_owned(),
            divisor: 2,
            damage_multiplier: 3.0,
            health_conditions: NativeMaxHealthAttackHealthConditions::default(),
            range: 100.0,
            cooldown_ticks: 50,
            target_effect_count_multiplier: false,
            required_stack_boolean_tag: None,
            required_stack_boolean_value: None,
            chain_extra_targets: 0,
            chain_radius: 0.0,
            require_not_sneaking: false,
            require_block_target: false,
            require_bar_hidden: true,
            area_radius: 0.0,
            target_effect: None,
            effect_level_offset: None,
            effect_base_level: None,
            apply_target_effect_duration: None,
            apply_effect_level_from_multiplier: false,
            name_prefix_group_tag: Some("characters_data".to_owned()),
            name_prefix_patterns: vec!["[a-h]".into(), "[i-o]".into(), "[p-z]".into(), "[0-9]".into()],
            target_lives_to_remove: Some(4),
        };
        let java = generate_right_click_max_health_java("com.example", "lostinfinity", &[rule.clone()]);
        assert!(java.contains("selectionData.getInt(rule.namePrefixGroupTag())"));
        assert!(java.contains("targetName.substring(0, 1).matches(rule.namePrefixPatterns().get(selectedGroup))"));
        assert!(java.contains("CombatDamage.dealMaxHealthDamage(player, target, rule.divisor(), rule.multiplier())"));
        assert!(java.contains("MultiLifeEvents.removeLives(target, rule.targetLivesToRemove())"));
        assert!(java.contains("rule.requireBarHidden()"));
        rule.name_prefix_group_tag = None;
        rule.name_prefix_patterns.clear();
        let ordinary = generate_right_click_max_health_java("com.example", "lostinfinity", &[rule]);
        assert!(ordinary.contains("List.of()"));
    }
}


#[cfg(test)]
mod hotbar_death_save_regression_tests {
    use super::*;

    #[test]
    fn recovers_sabre_and_rapier_hotbar_death_save_hooks() {
        let items = vec![
            NativeHeldItemReductionInput {
                registry_name: "lostinfinity:sabre_of_the_pickle_lord".into(),
                class_name: "ItemPickleSabre".into(),
                source_text: r#"
                    class ItemPickleSabre {
                        protected int getCooldown() { return 20000; }
                        public boolean playedKilled(ItemStack stack, EntityPlayer player,
                                Entity attacker, float damageDealt) {
                            if (!this.showDurabilityBar(stack)) {
                                stack.getTagCompound().func_74772_a("lastUse", System.currentTimeMillis());
                                if (!player.world.isRemote) {
                                    player.world.func_184133_a((EntityPlayer)null, player.func_180425_c(),
                                        SoundInit.MAGIC_WEAPON_14, SoundCategory.MASTER, 1.0F, 1.0F);
                                    player.func_70691_i(player.func_110138_aP());
                                    float cappedDamage = Math.min(damageDealt, player.func_110138_aP());
                                    int stacksToAdd = MathHelper.floor(
                                        cappedDamage / (player.func_110138_aP() / 20.0F));
                                    stack.getTagCompound().func_74768_a("PickleStacks",
                                        Math.min(stack.getTagCompound().func_74762_e("PickleStacks") + stacksToAdd, 20));
                                }
                                return false;
                            }
                            return true;
                        }
                    }
                "#.into(),
            },
            NativeHeldItemReductionInput {
                registry_name: "lostinfinity:rapier_of_revenge".into(),
                class_name: "ItemRapierOfRevenge".into(),
                source_text: r#"
                    class ItemRapierOfRevenge {
                        protected int getCooldown() { return 33000; }
                        public boolean playedKilled(ItemStack stack, EntityPlayer player,
                                Entity attacker, float damageDealt) {
                            if (!this.showDurabilityBar(stack)) {
                                stack.getTagCompound().func_74772_a("lastUse", System.currentTimeMillis());
                                if (!player.world.isRemote) {
                                    player.world.func_184133_a((EntityPlayer)null, player.func_180425_c(),
                                        SoundInit.MAGIC_WEAPON_14, SoundCategory.MASTER, 1.0F, 1.0F);
                                    player.func_70691_i(player.func_110138_aP());
                                    player.addPotionEffect(new PotionEffect(PotionInit.RACING_HEART, 400));
                                }
                                return false;
                            }
                            return true;
                        }
                    }
                "#.into(),
            },
        ];
        let effects = BTreeMap::from([
            ("RACING_HEART".to_owned(), "lostinfinity:racing_heart".to_owned())
        ]);
        let rules = discover_hotbar_death_save_items(&items, &effects);
        assert_eq!(rules.len(), 2);

        let sabre = rules.iter().find(|rule| rule.registry_name == "sabre_of_the_pickle_lord").unwrap();
        assert_eq!(sabre.cooldown_millis, 20_000);
        assert!(sabre.heal_to_full);
        assert_eq!(sabre.last_use_tag, "lastUse");
        assert_eq!(sabre.damage_stack_tag.as_deref(), Some("PickleStacks"));
        assert_eq!(sabre.damage_stack_divisor, Some(20));
        assert_eq!(sabre.damage_stack_maximum, Some(20));
        assert_eq!(sabre.sound_registry_name.as_deref(), Some("magic_weapon_14"));
        assert_eq!(sabre.sound_category.as_deref(), Some("MASTER"));
        assert!((sabre.sound_volume - 1.0).abs() < 0.0001);
        assert!((sabre.sound_pitch - 1.0).abs() < 0.0001);

        let rapier = rules.iter().find(|rule| rule.registry_name == "rapier_of_revenge").unwrap();
        assert_eq!(rapier.cooldown_millis, 33_000);
        assert!(rapier.heal_to_full);
        assert_eq!(rapier.potion_effect_registry_name.as_deref(),
            Some("lostinfinity:racing_heart"));
        assert_eq!(rapier.potion_duration_ticks, Some(400));
        assert_eq!(rapier.sound_registry_name.as_deref(), Some("magic_weapon_14"));

        let java = generate_hotbar_death_save_java("com.example", "lostinfinity", &rules);
        // This is a directly invoked utility, not an event-bus listener.
        assert!(!java.contains("EventBusSubscriber"));
        assert!(!java.contains("NeoForgeMod"));
        assert!(java.contains("PickleStacks"));
        assert!(java.contains("player.setHealth(player.getMaxHealth())"));
        assert!(java.contains("rule.potionDurationTicks()"));
        assert!(java.contains("ResourceLocation.fromNamespaceAndPath(\"lostinfinity\", \"magic_weapon_14\")"));
        assert!(java.contains("SoundSource.MASTER"));
        assert!(java.contains("player.level().playSound(null, player.blockPosition()"));
        assert!(java.contains("33000L"));
        assert!(generate_combat_damage_java("com.example", "lostinfinity")
            .contains("HotbarDeathSave.trySave(player, attacker, amount)"));
    }

    #[test]
    fn max_health_damage_routes_life_vessel_before_generic_hit_callbacks() {
        let java = generate_combat_damage_java("com.example", "lostinfinity");
        assert!(java.contains("PlayerLifeEvents.handleLifeVesselMaxHealthHit(player, attacker, amount)"));
        let vessel_hook = java.find("PlayerLifeEvents.handleLifeVesselMaxHealthHit(player, attacker, amount)").unwrap();
        let generic_hit_hook = java.find("LegacyMaxAttackCallbacks.onMaxHealthHit(player, attacker, amount)").unwrap();
        assert!(generic_hit_hook < vessel_hook);
        assert!(java.contains("result.markMissed();"));
        assert!(!java.contains("PlayerLifeEvents.chargeLifeVessel"));
    }

    #[test]
    fn discovers_forbidden_blade_two_mode_area_health_rules() {
        let item = NativeHeldItemReductionInput {
            registry_name: "lostinfinity:blade_of_the_forbidden".into(),
            class_name: "ItemBladeOfTheForbidden".into(),
            source_text: r#"
                class ItemBladeOfTheForbidden implements IModeSelect {
                    public boolean func_77644_a(ItemStack stack, EntityLivingBase target,
                            EntityLivingBase attacker) {
                        if (!stack.func_77942_o()) stack.func_77982_d(new NBTTagCompound());
                        World world = attacker.field_70170_p;
                        int attack_style = stack.func_77978_p().func_74762_e("swordtype_data");
                        if (attack_style == 0) {
                            float lowestHP = attacker.func_110143_aJ();
                            for (EntityLivingBase near_pl : world.func_72872_a(
                                    EntityLivingBase.class,
                                    attacker.func_174813_aQ().func_72314_b(25.0F, 15.0F, 25.0F))) {
                                if (!near_pl.field_70128_L
                                        && near_pl.func_110143_aJ() < lowestHP) {
                                    lowestHP = near_pl.func_110143_aJ();
                                }
                            }
                            for (EntityLivingBase near_pl : world.func_72872_a(
                                    EntityLivingBase.class,
                                    attacker.func_174813_aQ().func_72314_b(25.0F, 15.0F, 25.0F))) {
                                if (!near_pl.func_110124_au().equals(attacker.func_110124_au())) {
                                    near_pl.func_70606_j(lowestHP);
                                    CustomParticleConfig config1 = new CustomParticleConfig();
                                    config1.createInstance().setParticle(ParticleInit.QUANTUM_MARK)
                                        .setSpread((double)2.0F, (double)1.0F, (double)2.0F)
                                        .setCount(10).setIgnoreRange(true);
                                    IParticleSpawner.spawnParticle(world, config1,
                                        near_pl.field_70165_t,
                                        near_pl.field_70163_u + (double)(near_pl.field_70131_O / 2.0F),
                                        near_pl.field_70161_v);
                                }
                            }
                            world.func_184133_a((EntityPlayer)null, attacker.func_180425_c(),
                                SoundInit.GENERIC_POP, SoundCategory.PLAYERS, 0.7F,
                                0.7F + attacker.field_70170_p.field_73012_v.nextFloat() * 0.6F);
                        } else {
                            for (EntityLivingBase near_pl : world.func_72872_a(
                                    EntityLivingBase.class,
                                    attacker.func_174813_aQ().func_72314_b(25.0F, 15.0F, 25.0F))) {
                                if (!near_pl.func_110124_au().equals(attacker.func_110124_au())) {
                                    int healthLossMulti = MathHelper.func_76141_d(
                                        100.0F - 100.0F * (near_pl.func_110143_aJ()
                                            / near_pl.func_110138_aP()) / 5.0F);
                                    IMaxAttack.dealMaxHealth(attacker, near_pl, 10,
                                        (float)healthLossMulti);
                                }
                            }
                            world.func_184133_a((EntityPlayer)null, attacker.func_180425_c(),
                                SoundInit.GENERIC_WEAPON_7, SoundCategory.PLAYERS, 0.7F,
                                0.7F + attacker.field_70170_p.field_73012_v.nextFloat() * 0.6F);
                        }
                        return true;
                    }
                    public void modeUpdate(ItemStack stack, EntityPlayer player) {
                        if (!stack.func_77942_o()) stack.func_77982_d(new NBTTagCompound());
                        int attack_style = stack.func_77978_p().func_74762_e("swordtype_data");
                        if (attack_style == 0) {
                            stack.func_77978_p().func_74768_a("swordtype_data", 1);
                        } else {
                            stack.func_77978_p().func_74768_a("swordtype_data", 0);
                        }
                    }
                }
            "#.into(),
        };
        let rules = discover_forbidden_blade_area_items(&[item]);
        assert_eq!(rules.len(), 1);
        let rule = &rules[0];
        assert_eq!(rule.registry_name, "blade_of_the_forbidden");
        assert_eq!(rule.mode_tag, "swordtype_data");
        assert_eq!([rule.radius_x, rule.radius_y, rule.radius_z], [25.0, 15.0, 25.0]);
        assert_eq!(rule.max_health_divisor, 10);
        assert_eq!(rule.missing_health_base, 100.0);
        assert_eq!(rule.missing_health_coefficient, 100.0);
        assert_eq!(rule.missing_health_divisor, 5.0);
        assert_eq!(rule.purple_sound_registry_name.as_deref(), Some("generic_pop"));
        assert_eq!(rule.red_sound_registry_name.as_deref(), Some("generic_weapon_7"));
        assert_eq!(rule.sound_category, "PLAYERS");
        assert!((rule.sound_volume - 0.7).abs() < 0.0001);
        assert!((rule.sound_pitch_base - 0.7).abs() < 0.0001);
        assert!((rule.sound_pitch_random_range - 0.6).abs() < 0.0001);
        assert_eq!(rule.particle_registry_name.as_deref(), Some("quantum_mark"));
        assert_eq!(rule.particle_spread, [2.0, 1.0, 2.0]);
        assert_eq!(rule.particle_count, 10);
        assert!(rule.particle_ignore_range);

        let java = generate_forbidden_blade_area_java("com.example", "lostinfinity", &rules);
        assert!(java.contains("attacker.getBoundingBox().inflate(rule.radiusX(), rule.radiusY(), rule.radiusZ())"));
        assert!(java.contains("candidate.setHealth(lowestHealth)"));
        assert!(java.contains("Math.floor(rule.missingHealthBase()"));
        assert!(java.contains("CombatDamage.dealMaxHealthDamage(attacker, candidate, rule.damageDivisor(), multiplier)"));
        assert!(java.contains("ResourceLocation.fromNamespaceAndPath(\"lostinfinity\", \"generic_pop\")"));
        assert!(java.contains("ResourceLocation.fromNamespaceAndPath(\"lostinfinity\", \"generic_weapon_7\")"));
        assert!(java.contains("rule.purpleSound()"));
        assert!(java.contains("rule.redSound()"));
        assert!(java.contains("rule.soundPitchBase()"));
        assert!(java.contains("player.getRandom().nextFloat() * rule.soundPitchRandomRange()"));
        assert!(java.contains("LegacyParticleRegistry.QUANTUM_MARK.get()"));
        assert!(java.contains("rule.particleSpreadX(), rule.particleSpreadY()"));
        assert!(java.contains("candidate.getY() + candidate.getBbHeight() / 2.0D"));
        assert!(java.contains("SoundSource.PLAYERS, 0.7F, 0.7F, 0.6F"));
        assert!(java.contains("if (event.isCanceled()) return;"));
        assert!(!java.contains("PlayerInteractEvent.RightClickItem"));
        assert!(!java.contains("CustomModelData"));
        assert!(!java.contains("SoundSource.0.7F"));
    }

    #[test]
    fn discovers_sniper_selection_mode_key_and_five_tick_cycle() {
        let item = NativeHeldItemReductionInput {
            registry_name: "lostinfinity:sniper_of_selection".into(),
            class_name: "ItemSniperOfSelection".into(),
            source_text: r#"
                class ItemSniperOfSelection implements IHeldTick, IModeSelect {
                    static Pattern pattern_ah = Pattern.compile("[a-h]");
                    static Pattern pattern_io = Pattern.compile("[i-o]");
                    static Pattern pattern_pz = Pattern.compile("[p-z]");
                    static Pattern pattern_09 = Pattern.compile("[0-9]");
                    ActionResult<ItemStack> func_77659_a(World world, EntityPlayer player, EnumHand hand) {
                        ItemStack stack = player.getHeldItem(hand);
                        String hit_name = target.getName().toLowerCase();
                        if (!hit_name.isEmpty()
                                && this.regexMatch(stack.getTagCompound().getInteger("characters_data"),
                                    hit_name.substring(0, 1))) {
                            IMaxAttack.dealMaxHealth(attacker, target, 2, 3.0F);
                        }
                        return true;
                    }
                    private boolean regexMatch(int selection, String ch) {
                        switch (selection) {
                            case 0: return pattern_ah.matcher(ch).matches();
                            case 1: return pattern_io.matcher(ch).matches();
                            case 2: return pattern_pz.matcher(ch).matches();
                            case 3: return pattern_09.matcher(ch).matches();
                            default: return false;
                        }
                    }
                    public void heldTick(EntityPlayer player, EnumHand hand, ItemStack stack) {
                        if (stack.hasTagCompound()
                                && player.ticksExisted % 5 == 0
                                && stack.getTagCompound().getBoolean("cycling_style")) {
                            int data = stack.getTagCompound().getInteger("characters_data");
                            if (data < 3) ++data; else data = 0;
                            stack.getTagCompound().setInteger("characters_data", data);
                        }
                    }
                    public void modeUpdate(ItemStack stack, EntityPlayer player) {
                        if (!stack.hasTagCompound()) {
                            stack.setTagCompound(new NBTTagCompound());
                            stack.getTagCompound().setBoolean("cycling_style", true);
                            stack.getTagCompound().setInteger("characters_data", 0);
                        } else {
                            stack.getTagCompound().setBoolean("cycling_style",
                                !stack.getTagCompound().getBoolean("cycling_style"));
                        }
                    }
                }
            "#.into(),
        };
        let rules = discover_name_selection_items(&[item]);
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].registry_name, "sniper_of_selection");
        assert_eq!(rules[0].group_tag, "characters_data");
        assert_eq!(rules[0].cycling_tag, "cycling_style");
        assert_eq!(rules[0].cycle_interval_ticks, 5);
        assert!(!rules[0].toggle_on_right_click, "Sniper mode selection is delegated to IModeSelect");
        assert_eq!(rules[0].damage_divisor, 2);
        assert!((rules[0].damage_multiplier - 3.0).abs() < 0.0001);
        assert_eq!(rules[0].group_patterns, vec![
            "[a-h]".to_owned(), "[i-o]".to_owned(), "[p-z]".to_owned(), "[0-9]".to_owned()
        ]);
    }

    #[test]
    fn discovers_compiled_only_sniper_selection_mode_and_five_tick_cycle() {
        let fixture_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/lost-infinity-1.12.2");
        let class_path = fixture_root.join(
            "xol/lostinfinity/item/weapon/ItemSniperOfSelection.class"
        );
        assert!(class_path.is_file(), "compiled Sniper of Selection fixture must exist");
        let items = vec![NativeHeldItemReductionInput {
            registry_name: "lostinfinity:sniper_of_selection".into(),
            class_name: "ItemSniperOfSelection".into(),
            source_text: String::new(),
        }];
        let class_files = BTreeMap::from([
            ("ItemSniperOfSelection".to_owned(), class_path),
        ]);
        let rules = discover_name_selection_items_with_classes(&items, &class_files);
        assert_eq!(rules.len(), 1, "compiled selection rule should be recovered");
        let rule = &rules[0];
        assert_eq!(rule.registry_name, "sniper_of_selection");
        assert_eq!(rule.group_tag, "characters_data");
        assert_eq!(rule.cycling_tag, "cycling_style");
        assert_eq!(rule.cycle_interval_ticks, 5);
        assert!(!rule.toggle_on_right_click);
        assert_eq!(rule.damage_divisor, 2);
        assert!((rule.damage_multiplier - 3.0).abs() < 0.001);
        assert_eq!(rule.group_patterns, vec!["[a-h]", "[i-o]", "[p-z]", "[0-9]"]);
        let cycle_sound = rule.cycle_sound.as_ref().expect("selection cycle sound");
        assert_eq!(cycle_sound.registry_name, "generic_weapon_3");
        assert_eq!(cycle_sound.category, "MASTER");
        assert!((cycle_sound.volume - 1.5).abs() < 0.0001);
        assert!((cycle_sound.pitch_base - 0.9).abs() < 0.0001);
        assert!((cycle_sound.pitch_random_range - 0.2).abs() < 0.0001);
    }

    #[test]
    fn generates_laser_fizzle_projectile_trail_runtime_and_provider() {
        let rule = NativeProjectileTrailRule {
            projectile_registry_name: "selection_laser".into(),
            particle_registry_name: "laser_fizzle".into(),
            particles_per_tick: 4,
        };
        let java = generate_legacy_projectile_trails_java(
            "com.example", "lostinfinity", &[rule]
        );
        assert!(java.contains("ResourceLocation.fromNamespaceAndPath(\"lostinfinity\", \"selection_laser\")"));
        assert!(java.contains("LegacyParticleRegistry.LASER_FIZZLE.get()"));
        assert!(java.contains("for (int i = 0; i < rule.particlesPerTick(); i++)"));
        assert!(java.contains("entity.getBbWidth()"));
        assert!(java.contains("random.nextDouble() * entity.getBbHeight() - 0.25D"));
        let registry = generate_legacy_particle_registry_java_with_laser_fizzle("com.example", "lostinfinity", true);
        assert!(registry.contains("PARTICLES.register(\"laser_fizzle\""));
        let provider = generate_legacy_laser_fizzle_particle_java("com.example");
        assert!(provider.contains("LegacyParticleRegistry.LASER_FIZZLE.get()"));
        assert!(provider.contains("this.yd += 0.002D"));
        assert!(provider.contains("this.yd = ySpeed * 0.2D"));
        assert!(provider.contains("this.lifetime = (int)(14.0D / (random.nextDouble() * 0.8D + 0.2D))"));
        assert!(provider.contains("this.xd *= 0.7D"));
        assert!(provider.contains("this.quadSize -= 0.5F"));
    }

    #[test]
    fn name_selection_generator_uses_recovered_toggles_and_syncs_paused_models() {
        let rule = NativeNameSelectionRule {
            registry_name: "sniper_of_selection".into(),
            group_tag: "characters_data".into(),
            cycling_tag: "cycling_style".into(),
            cycle_interval_ticks: 5,
            damage_divisor: 2,
            damage_multiplier: 3.0,
            group_patterns: vec![
                "[a-h]".into(), "[i-o]".into(), "[p-z]".into(), "[0-9]".into()
            ],
            toggle_on_right_click: false,
            cycle_sound: Some(NativeSelectionSoundCue {
                registry_name: "generic_weapon_3".into(),
                category: "MASTER".into(),
                volume: 1.5,
                pitch_base: 0.9,
                pitch_random_range: 0.2,
            }),
        };
        let java = generate_name_selection_ability_java("com.example", "lostinfinity", &[rule]);
        assert!(java.contains("PlayerInteractEvent.RightClickItem"));
        assert!(java.contains("player.isShiftKeyDown()"));
        assert!(!java.contains("ServerTickEvent"));
        assert!(java.contains("rule.cyclingTag()"));
        assert!(java.contains("rule.cycleIntervalTicks()"));
        assert!(java.contains("rule.toggleOnRightClick()"));
        assert!(java.contains("data.putInt(rule.groupTag(), selected)"));
        assert!(java.contains("modport_name_selection_model"));
        assert!(java.contains("!stack.has(DataComponents.CUSTOM_MODEL_DATA)"));
        assert!(java.contains("event.setCanceled(true)"));
        assert!(java.contains("Math.floorMod(selected + 1"));
        assert!(java.contains("new CustomModelData(selected)"));
        assert!(!java.contains("new CustomModelData(selected + 1)"));
        assert!(java.contains("ResourceLocation.fromNamespaceAndPath(\"lostinfinity\", \"generic_weapon_3\")"));
        assert!(java.contains("SoundSource.MASTER"));
        assert!(java.contains("cue.pitchBase() + player.getRandom().nextFloat() * cue.pitchRandomRange()"));
    }
}
