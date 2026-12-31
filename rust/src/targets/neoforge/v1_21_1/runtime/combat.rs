//! NeoForge 1.21.1 combat runtime orchestration and resource emission.

use anyhow::Result;
use serde_json::{json, Map, Value};
use std::fs;
use std::path::Path;

use crate::conversion::combat::plan::NativeCombatPlan;

/// Write the shared runtime classes with the historical Lost Infinity callback contract.
pub fn write_native_combat(
    output_root: &Path,
    resources_root: &Path,
    package: &str,
    mod_id: &str,
    plan: &NativeCombatPlan,
) -> Result<(Vec<String>, Vec<String>)> {
    write_native_combat_with_player_life(output_root, resources_root, package, mod_id, plan, true)
}

/// Write generic combat output with optional Lost Infinity player-life integration.
pub fn write_native_combat_with_player_life(
    output_root: &Path,
    resources_root: &Path,
    package: &str,
    mod_id: &str,
    plan: &NativeCombatPlan,
    include_player_life_hooks: bool,
) -> Result<(Vec<String>, Vec<String>)> {
    write_native_combat_with_adapters(
        output_root, resources_root, package, mod_id, plan,
        include_player_life_hooks, true,
    )
}

/// Write generic combat output with explicit Lost Infinity and Avaritia integration gates.
pub fn write_native_combat_with_adapters(
    output_root: &Path,
    resources_root: &Path,
    package: &str,
    mod_id: &str,
    plan: &NativeCombatPlan,
    include_player_life_hooks: bool,
    include_avaritia_mixins: bool,
) -> Result<(Vec<String>, Vec<String>)> {
    let java_root = output_root.join("src/main/java").join(package.replace('.', "/")).join("combat");
    fs::create_dir_all(&java_root)?;
    fs::write(java_root.join("CombatDamage.java"), crate::targets::neoforge::v1_21_1::runtime::combat_damage::generate_combat_damage_java_with_player_life(package, mod_id, include_player_life_hooks))?;
    let avaritia_mixin_java = if include_avaritia_mixins {
        crate::targets::neoforge::v1_21_1::runtime::avaritia_mixins::write_avaritia_mixins(
            output_root, resources_root, package, mod_id,
        )?
    } else {
        Vec::new()
    };
    fs::write(java_root.join("DamageResult.java"), crate::targets::neoforge::v1_21_1::runtime::combat_damage::generate_damage_result_java(package))?;
    fs::write(
        java_root.join("DamagePolicyRegistry.java"),
        crate::targets::neoforge::v1_21_1::runtime::damage_policy::generate_damage_policy_registry_java(package, mod_id, &plan.effect_damage_rules),
    )?;
    fs::write(
        java_root.join("EquipmentDamageReduction.java"),
        crate::targets::neoforge::v1_21_1::runtime::equipment_reduction::generate_equipment_damage_reduction_java(package, mod_id, plan.equipment_reduction.as_ref()),
    )?;
    if plan.equipment_reduction.as_ref().is_some_and(|equipment| !equipment.paired_weapon_reactions.is_empty()) {
        let equipment = plan.equipment_reduction.as_ref().expect("paired rules require equipment plan");
        fs::write(
            java_root.join("PairedWeaponHooks.java"),
            crate::targets::neoforge::v1_21_1::runtime::paired_weapons::generate_paired_weapon_hooks_java(
                package, mod_id, &equipment.paired_weapon_reactions
            ),
        )?;
    }
    if !plan.temporal_rewind_items.is_empty() {
        fs::write(
            java_root.join("TemporalRewindHooks.java"),
            crate::targets::neoforge::v1_21_1::runtime::temporal_rewind::generate_temporal_rewind_java(
                package, mod_id, &plan.temporal_rewind_items
            ),
        )?;
    }
    fs::write(
        java_root.join("HotbarDamageCharge.java"),
        crate::targets::neoforge::v1_21_1::runtime::hotbar_charge::generate_hotbar_damage_charge_java(package, mod_id, &plan.hotbar_damage_charge_items),
    )?;

    fs::write(
        java_root.join("RightClickTrueDamage.java"),
        crate::targets::neoforge::v1_21_1::runtime::right_click_true_damage::generate_right_click_true_damage_java(package, mod_id, &plan.right_click_true_damage_items),
    )?;

    if plan.right_click_true_damage_items.iter().any(|rule| rule.track_players_while_held) {
        fs::write(
            java_root.join("HeadHunterTracker.java"),
            crate::targets::neoforge::v1_21_1::runtime::headhunter_tracker::generate_headhunter_tracker_java(package, mod_id, &plan.right_click_true_damage_items),
        )?;
        fs::write(
            java_root.join("HeadHunterTrackerClient.java"),
            crate::targets::neoforge::v1_21_1::runtime::headhunter_tracker::generate_headhunter_tracker_client_java(package, mod_id, &plan.right_click_true_damage_items),
        )?;
    }

    fs::write(
        java_root.join("HyperKnuckleExecuteAbility.java"),
        crate::targets::neoforge::v1_21_1::runtime::hyper_knuckle_execute::generate_hyper_knuckle_execute_java(package, mod_id, &plan.hyper_knuckle_execute_items),
    )?;
    fs::write(
        java_root.join("LegacyParticleRegistry.java"),
        crate::targets::neoforge::v1_21_1::runtime::particles::generate_legacy_particle_registry_java_with_laser_fizzle(
            package, mod_id,
            plan.projectile_trails.iter().any(|rule| rule.particle_registry_name == "laser_fizzle")
        ),
    )?;
    fs::write(
        java_root.join("LegacyClawMarksParticle.java"),
        crate::targets::neoforge::v1_21_1::runtime::particles::generate_legacy_claw_marks_particle_java(package),
    )?;
    fs::write(
        java_root.join("LegacyBloodDropParticle.java"),
        crate::targets::neoforge::v1_21_1::runtime::particles::generate_legacy_blood_drop_particle_java(package),
    )?;
    fs::write(
        java_root.join("LegacyQuantumMarkParticle.java"),
        crate::targets::neoforge::v1_21_1::runtime::particles::generate_legacy_quantum_mark_particle_java(package),
    )?;
    fs::write(
        java_root.join("LegacyGravityRingParticle.java"),
        crate::targets::neoforge::v1_21_1::runtime::particles::generate_legacy_gravity_ring_particle_java(package),
    )?;
    if mod_id == "lostinfinity" {
        fs::write(
            java_root.join("LegacyMiasmaParticle.java"),
            crate::targets::neoforge::v1_21_1::runtime::particles::generate_legacy_miasma_particle_java(package),
        )?;
    }
    if !plan.projectile_trails.is_empty() {
        fs::write(
            java_root.join("LegacyLaserFizzleParticle.java"),
            crate::targets::neoforge::v1_21_1::runtime::particles::generate_legacy_laser_fizzle_particle_java(package),
        )?;
        fs::write(
            java_root.join("LegacyProjectileTrails.java"),
            crate::targets::neoforge::v1_21_1::runtime::particles::generate_legacy_projectile_trails_java(package, mod_id, &plan.projectile_trails),
        )?;
    }
    if plan.forbidden_blade_area_items.iter()
        .any(|rule| rule.particle_registry_name.as_deref() == Some("quantum_mark")) {
        let particle_dir = output_root.join("src/main/resources/assets")
            .join(mod_id).join("particles");
        fs::create_dir_all(&particle_dir)?;
        fs::write(
            particle_dir.join("quantum_mark.json"),
            format!(r#"{{"textures":["{mod_id}:quantum_mark"]}}"#),
        )?;
    }

    let aura_uses_particle = |name: &str| {
        plan.equipment_reduction.as_ref().is_some_and(|reduction| {
            reduction.armor_set_auras.iter().any(|rule| {
                rule.particles.iter().any(|particle| particle.registry_name == name)
            })
        })
    };
    let needs_claw_marks = plan.hyper_knuckle_execute_items.iter()
        .any(|rule| rule.particle_registry_name.as_deref() == Some("claw_marks"))
        || aura_uses_particle("claw_marks");
    let needs_blood_drop = aura_uses_particle("blood_drop");
    let needs_miasma = mod_id == "lostinfinity";
    if needs_claw_marks || needs_blood_drop || needs_miasma {
        let particle_dir = output_root.join("src/main/resources/assets")
            .join(mod_id).join("particles");
        fs::create_dir_all(&particle_dir)?;
        if needs_claw_marks {
            fs::write(
                particle_dir.join("claw_marks.json"),
                format!(r#"{{"textures":["{mod_id}:claw_marks"]}}"#),
            )?;
        }
        if needs_blood_drop {
            fs::write(
                particle_dir.join("blood_drop.json"),
                format!(r#"{{"textures":["{mod_id}:blood_drop"]}}"#),
            )?;
        }
        if needs_miasma {
            fs::write(
                particle_dir.join("miasma.json"),
                format!(r#"{{"textures":["{mod_id}:miasma"]}}"#),
            )?;
        }
    }

    fs::write(
        java_root.join("HotbarDeathSave.java"),
        crate::targets::neoforge::v1_21_1::runtime::hotbar_death_save::generate_hotbar_death_save_java(
            package, mod_id, &plan.hotbar_death_save_items,
        ),
    )?;
    fs::write(
        java_root.join("LegacyMinionHooks.java"),
        crate::targets::neoforge::v1_21_1::runtime::owner_reactive_minions::generate_owner_reactive_minion_hooks_java(
            package, mod_id, &plan.owner_reactive_minions, &plan.minion_summon_rules,
            &plan.hotbar_minion_target_reactions
        ),
    )?;
    fs::write(
        java_root.join("LegacyDamageRouting.java"),
        crate::targets::neoforge::v1_21_1::runtime::damage_routing::generate_legacy_damage_routing_java(package, mod_id, &plan.damage_redirect_rules),
    )?;
    if !plan.potion_add_reactions.is_empty() {
        fs::write(
            java_root.join("LegacyPotionItemReactions.java"),
            crate::targets::neoforge::v1_21_1::runtime::potion_reactions::generate_potion_reactive_callbacks_java(
                package, mod_id, &plan.potion_add_reactions
            ),
        )?;
    }

    fs::write(
        java_root.join("LegacyMaxAttackCallbacks.java"),
        crate::targets::neoforge::v1_21_1::runtime::hit_reactions::generate_max_attack_item_hit_reactions_java(
            package, mod_id, &plan.projectile_ward_hit_reactions,
            &plan.cooldown_acceleration_hit_reactions
        ),
    )?;

    fs::write(
        java_root.join("RightClickMaxHealth.java"),
        crate::targets::neoforge::v1_21_1::runtime::right_click_max_health::generate_right_click_max_health_java(package, mod_id, &plan.right_click_max_health_items),
    )?;
    fs::write(
        java_root.join("RightClickTargetEffects.java"),
        crate::targets::neoforge::v1_21_1::runtime::right_click_target_effects::generate_right_click_target_effects_java(
            package, mod_id, &plan.right_click_target_effect_items
        ),
    )?;

    fs::write(
        java_root.join("ModeSwitchMelee.java"),
        crate::targets::neoforge::v1_21_1::runtime::mode_switch_melee::generate_mode_switch_melee_java(package, mod_id, &plan.mode_switch_melee_items),
    )?;
    if !plan.forbidden_blade_area_items.is_empty() {
        fs::write(
            java_root.join("ForbiddenBladeAreaAbility.java"),
            crate::targets::neoforge::v1_21_1::runtime::forbidden_blade::generate_forbidden_blade_area_java(package, mod_id, &plan.forbidden_blade_area_items),
        )?;
    }

    fs::write(
        java_root.join("NameSelectionAbility.java"),
        crate::targets::neoforge::v1_21_1::runtime::name_selection::generate_name_selection_ability_java(package, mod_id, &plan.name_selection_items),
    )?;

    fs::write(
        java_root.join("PhantomBladeAbility.java"),
        crate::targets::neoforge::v1_21_1::runtime::phantom_blade::generate_phantom_blade_ability_java(package, mod_id, &plan.phantom_blade_items),
    )?;

    if !plan.mining_bonus_drops.is_empty() {
        fs::write(
            java_root.join("MiningBonusDrops.java"),
            crate::targets::neoforge::v1_21_1::runtime::mining_bonus_drops::generate_mining_bonus_drop_events_java(package, mod_id, &plan.mining_bonus_drops),
        )?;
    }

    fs::write(
        java_root.join("ItemModeToggle.java"),
        crate::targets::neoforge::v1_21_1::runtime::item_mode_toggle::generate_item_mode_toggle_java(package, mod_id, &plan.max_health_attack_items),
    )?;
    fs::write(
        java_root.join("MeleeMaxHealthAbility.java"),
        crate::targets::neoforge::v1_21_1::runtime::max_health_melee::generate_melee_max_health_ability_java(package, mod_id, &plan.max_health_attack_items),
    )?;

    if !plan.melee_potion_effect_items.is_empty() {
        fs::write(
            java_root.join("MeleePotionEffects.java"),
            crate::targets::neoforge::v1_21_1::runtime::melee_potion_effects::generate_melee_potion_effects_java(package, mod_id, &plan.melee_potion_effect_items),
        )?;
    }

    if !plan.melee_true_damage_items.is_empty() {
        fs::write(
            java_root.join("MeleeTrueDamageAbility.java"),
            crate::targets::neoforge::v1_21_1::runtime::melee_true_damage::generate_melee_true_damage_ability_java(package, mod_id, &plan.melee_true_damage_items),
        )?;
    }

    if !plan.biome_damage_classes.is_empty() {
        fs::write(
            java_root.join("DamagePolicyBootstrap.java"),
            crate::targets::neoforge::v1_21_1::runtime::damage_policy::generate_damage_policy_bootstrap_java(package, mod_id, &plan.biome_damage_classes),
        )?;
    }

    let mut generated_java = vec![
        format!("src/main/java/{}/combat/CombatDamage.java", package.replace('.', "/")),
        format!("src/main/java/{}/combat/DamageResult.java", package.replace('.', "/")),
        format!("src/main/java/{}/combat/DamagePolicyRegistry.java", package.replace('.', "/")),
        format!("src/main/java/{}/combat/EquipmentDamageReduction.java", package.replace('.', "/")),
        format!("src/main/java/{}/combat/HotbarDamageCharge.java", package.replace('.', "/")),
        format!("src/main/java/{}/combat/RightClickTrueDamage.java", package.replace('.', "/")),
        format!("src/main/java/{}/combat/RightClickMaxHealth.java", package.replace('.', "/")),
        format!("src/main/java/{}/combat/RightClickTargetEffects.java", package.replace('.', "/")),
        format!("src/main/java/{}/combat/HyperKnuckleExecuteAbility.java", package.replace('.', "/")),
        format!("src/main/java/{}/combat/HotbarDeathSave.java", package.replace('.', "/")),
        format!("src/main/java/{}/combat/LegacyMaxAttackCallbacks.java", package.replace('.', "/")),
        format!("src/main/java/{}/combat/ModeSwitchMelee.java", package.replace('.', "/")),
        format!("src/main/java/{}/combat/NameSelectionAbility.java", package.replace('.', "/")),
        format!("src/main/java/{}/combat/ItemModeToggle.java", package.replace('.', "/")),
        format!("src/main/java/{}/combat/MeleeMaxHealthAbility.java", package.replace('.', "/")),
        format!("src/main/java/{}/combat/PhantomBladeAbility.java", package.replace('.', "/")),
        format!("src/main/java/{}/combat/LegacyBloodDropParticle.java", package.replace('.', "/")),
    ];
    if mod_id == "lostinfinity" {
        generated_java.push(format!("src/main/java/{}/combat/LegacyMiasmaParticle.java", package.replace('.', "/")));
    }
    if !plan.potion_add_reactions.is_empty() {
        generated_java.push(format!("src/main/java/{}/combat/LegacyPotionItemReactions.java", package.replace('.', "/")));
    }
    generated_java.extend(avaritia_mixin_java);
    if !plan.projectile_trails.is_empty() {
        generated_java.push(format!("src/main/java/{}/combat/LegacyLaserFizzleParticle.java", package.replace('.', "/")));
        generated_java.push(format!("src/main/java/{}/combat/LegacyProjectileTrails.java", package.replace('.', "/")));
    }
    if !plan.forbidden_blade_area_items.is_empty() {
        generated_java.push(format!("src/main/java/{}/combat/ForbiddenBladeAreaAbility.java", package.replace('.', "/")));
    }
    if !plan.melee_potion_effect_items.is_empty() {
        generated_java.push(format!("src/main/java/{}/combat/MeleePotionEffects.java", package.replace('.', "/")));
    }
    generated_java.push(format!("src/main/java/{}/combat/LegacyMinionHooks.java", package.replace('.', "/")));
    generated_java.push(format!("src/main/java/{}/combat/LegacyDamageRouting.java", package.replace('.', "/")));
    if !plan.melee_true_damage_items.is_empty() {
        generated_java.push(format!("src/main/java/{}/combat/MeleeTrueDamageAbility.java", package.replace('.', "/")));
    }
    if !plan.mining_bonus_drops.is_empty() {
        generated_java.push(format!("src/main/java/{}/combat/MiningBonusDrops.java", package.replace('.', "/")));
    }
    if plan.right_click_true_damage_items.iter().any(|rule| rule.track_players_while_held) {
        generated_java.push(format!("src/main/java/{}/combat/HeadHunterTracker.java", package.replace('.', "/")));
        generated_java.push(format!("src/main/java/{}/combat/HeadHunterTrackerClient.java", package.replace('.', "/")));
    }
    if !plan.biome_damage_classes.is_empty() {
        generated_java.push(format!("src/main/java/{}/combat/DamagePolicyBootstrap.java", package.replace('.', "/")));
    }

    let mut generated_resources = vec![format!("{mod_id}.mixins.json")];
    let aura_uses_particle = |name: &str| {
        plan.equipment_reduction.as_ref().is_some_and(|reduction| {
            reduction.armor_set_auras.iter().any(|rule| {
                rule.particles.iter().any(|particle| particle.registry_name == name)
            })
        })
    };
    let needs_claw_marks = plan.hyper_knuckle_execute_items.iter()
        .any(|rule| rule.particle_registry_name.as_deref() == Some("claw_marks"))
        || aura_uses_particle("claw_marks");
    let needs_blood_drop = aura_uses_particle("blood_drop");
    if needs_claw_marks {
        generated_resources.push(format!("assets/{mod_id}/particles/claw_marks.json"));
    }
    if needs_blood_drop {
        generated_resources.push(format!("assets/{mod_id}/particles/blood_drop.json"));
    }
    if needs_miasma {
        generated_resources.push(format!("assets/{mod_id}/particles/miasma.json"));
    }
    if plan.projectile_trails.iter().any(|rule| rule.particle_registry_name == "laser_fizzle") {
        let particle_dir = resources_root.join("assets").join(mod_id).join("particles");
        fs::create_dir_all(&particle_dir)?;
        fs::write(
            particle_dir.join("laser_fizzle.json"),
            format!(r#"{{"textures":["{mod_id}:laser_fizzle"]}}"#),
        )?;
        generated_resources.push(format!("assets/{mod_id}/particles/laser_fizzle.json"));
    }
    let true_damage_enabled = true; // CombatDamage always exposes the fixed true-damage API.
    if true_damage_enabled {
        let damage_type = resources_root.join("data").join(mod_id).join("damage_type/true_damage.json");
        if let Some(parent) = damage_type.parent() { fs::create_dir_all(parent)?; }
        fs::write(&damage_type, format!("{}\n", serde_json::to_string_pretty(&json!({
            "message_id": format!("{mod_id}.true_damage"),
            "exhaustion": 0.0,
            "scaling": "never"
        }))?))?;

        // True damage deliberately skips armor, shields, potion/enchantment
        // mitigation and the vanilla hurt cooldown, but still respects immunity.
        // These are all 1.21.1 damage-type tags, not custom damage JSON fields.
        for tag in [
            "bypasses_armor",
            "bypasses_shield",
            "bypasses_cooldown",
            "bypasses_effects",
            "bypasses_resistance",
            "bypasses_enchantments",
            "bypasses_wolf_armor",
        ] {
            let relative = format!("data/minecraft/tags/damage_type/{tag}.json");
            let damage_tag = resources_root.join(&relative);
            if let Some(parent) = damage_tag.parent() { fs::create_dir_all(parent)?; }
            let mut tag_values = vec![json!(format!("{mod_id}:true_damage"))];
            if damage_tag.is_file() {
                if let Ok(existing) = serde_json::from_slice::<Value>(&fs::read(&damage_tag)?) {
                    if let Some(values) = existing.get("values").and_then(Value::as_array) {
                        tag_values.extend(values.iter().cloned());
                    }
                }
            }
            let mut unique = Vec::<Value>::new();
            for value in tag_values {
                if !unique.contains(&value) { unique.push(value); }
            }
            fs::write(&damage_tag, format!("{}\n", serde_json::to_string_pretty(&json!({
                "replace": false,
                "values": unique
            }))?))?;
            generated_resources.push(relative);
        }
        generated_resources.push(format!("data/{mod_id}/damage_type/true_damage.json"));
    }

    let lang = resources_root.join("assets").join(mod_id).join("lang/en_us.json");
    if !plan.damage_types.is_empty() || true_damage_enabled {
        if let Some(parent) = lang.parent() { fs::create_dir_all(parent)?; }
        let mut entries = if lang.is_file() {
            serde_json::from_slice::<Value>(&fs::read(&lang)?).ok()
                .and_then(|value| value.as_object().cloned()).unwrap_or_default()
        } else { Map::new() };

        if true_damage_enabled {
            entries.insert(format!("death.attack.{mod_id}.true_damage"), json!("%1$s was struck by true damage"));
            entries.insert(format!("death.attack.{mod_id}.true_damage.player"), json!("%1$s was struck by true damage while fighting %2$s"));
        }

        for damage in &plan.damage_types {
            let damage_path = format!("data/{mod_id}/damage_type/{}.json", damage.registry_name);
            let damage_file = resources_root.join(&damage_path);
            if let Some(parent) = damage_file.parent() { fs::create_dir_all(parent)?; }
            fs::write(&damage_file, format!("{}\n", serde_json::to_string_pretty(&json!({
                "message_id": format!("{mod_id}.{}", damage.registry_name),
                "exhaustion": 0.0,
                "scaling": "never"
            }))?))?;
            entries.insert(
                format!("death.attack.{mod_id}.{}", damage.registry_name),
                json!(damage.base_message)
            );
            entries.insert(
                format!("death.attack.{mod_id}.{}.player", damage.registry_name),
                json!(damage.player_message)
            );
            generated_resources.push(damage_path);
        }
        fs::write(&lang, format!("{}\n", serde_json::to_string_pretty(&Value::Object(entries))?))?;
        generated_resources.push(format!("assets/{mod_id}/lang/en_us.json"));
    }

    Ok((generated_java, generated_resources))
}


#[cfg(test)]
mod tests {
    use super::write_native_combat_with_adapters;
    use crate::conversion::combat::plan::NativeCombatPlan;
    use std::fs;

    #[test]
    fn writes_vampyreon_particle_texture_descriptors_from_aura_rules() {
        let output = tempfile::tempdir().unwrap();
        let resources = output.path().join("src/main/resources");
        fs::create_dir_all(&resources).unwrap();
        let mut equipment = crate::conversion::combat::plan::NativeEquipmentReductionPlan::default();
        equipment.armor_set_auras.push(crate::conversion::combat::plan::NativeArmorSetAuraRule {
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
            blocked_effect_registry_names: Vec::new(),
            required_helmet_boolean_tag: Some("setBonus".into()),
            particle_chance_denominator: 2,
            particles: vec![
                crate::conversion::combat::plan::NativeArmorSetAuraParticleEffect {
                    registry_name: "claw_marks".into(), count: 2,
                    spread_x: 2.0, spread_y: 1.0, spread_z: 2.0,
                    target_height_offset_fraction: 0.5, ignore_range: true,
                },
                crate::conversion::combat::plan::NativeArmorSetAuraParticleEffect {
                    registry_name: "blood_drop".into(), count: 2,
                    spread_x: 2.0, spread_y: 1.0, spread_z: 2.0,
                    target_height_offset_fraction: 0.5, ignore_range: true,
                },
            ],
        });
        let plan = NativeCombatPlan {
            equipment_reduction: Some(equipment),
            ..Default::default()
        };
        let (generated_java, generated_resources) = write_native_combat_with_adapters(
            output.path(), &resources, "xol.lostinfinity", "lostinfinity",
            &plan, false, false,
        ).unwrap();
        assert!(generated_java.iter().any(|path| path.ends_with("LegacyBloodDropParticle.java")));
        assert!(generated_java.iter().any(|path| path.ends_with("LegacyMiasmaParticle.java")));
        assert!(generated_resources.contains(&"assets/lostinfinity/particles/miasma.json".to_owned()));
        assert!(resources.join("assets/lostinfinity/particles/miasma.json").is_file());
        assert!(generated_resources.contains(&"assets/lostinfinity/particles/claw_marks.json".to_owned()));
        assert!(generated_resources.contains(&"assets/lostinfinity/particles/blood_drop.json".to_owned()));
        assert!(resources.join("assets/lostinfinity/particles/claw_marks.json").is_file());
        assert!(resources.join("assets/lostinfinity/particles/blood_drop.json").is_file());
    }

    #[test]
    fn avaritia_mixins_are_only_emitted_when_the_adapter_requests_them() {
        let unrelated = tempfile::tempdir().unwrap();
        let unrelated_resources = unrelated.path().join("src/main/resources");
        fs::create_dir_all(&unrelated_resources).unwrap();
        let empty_config = "{\n  \"mixins\": []\n}\n";
        fs::write(unrelated_resources.join("example.mixins.json"), empty_config).unwrap();

        let (unrelated_java, _) = write_native_combat_with_adapters(
            unrelated.path(),
            &unrelated_resources,
            "com.example",
            "example",
            &NativeCombatPlan::default(),
            false,
            false,
        ).unwrap();
        let unrelated_compat = unrelated.path().join(
            "src/main/java/com/example/combat/compat",
        );
        assert!(!unrelated_compat.join("AvaritiaInfinitySwordMixin.java").exists());
        assert!(!unrelated_compat.join("AvaritiaToolUtilsMixin.java").exists());
        assert!(!unrelated_java.iter().any(|path| path.contains("Avaritia")));
        assert!(!unrelated_java.iter().any(|path| path.ends_with("LegacyMiasmaParticle.java")));
        assert!(!unrelated_resources.join("assets/example/particles/miasma.json").exists());
        assert_eq!(
            fs::read_to_string(unrelated_resources.join("example.mixins.json")).unwrap(),
            empty_config,
        );

        let lis = tempfile::tempdir().unwrap();
        let lis_resources = lis.path().join("src/main/resources");
        fs::create_dir_all(&lis_resources).unwrap();
        let (lis_java, _) = write_native_combat_with_adapters(
            lis.path(),
            &lis_resources,
            "xol.lostinfinity",
            "lostinfinity",
            &NativeCombatPlan::default(),
            true,
            true,
        ).unwrap();
        let lis_compat = lis.path().join(
            "src/main/java/xol/lostinfinity/combat/compat",
        );
        assert!(lis_compat.join("AvaritiaInfinitySwordMixin.java").is_file());
        assert!(lis_compat.join("AvaritiaToolUtilsMixin.java").is_file());
        assert!(lis_java.iter().any(|path| path.ends_with("AvaritiaInfinitySwordMixin.java")));
        let config = fs::read_to_string(lis_resources.join("lostinfinity.mixins.json")).unwrap();
        assert!(config.contains("AvaritiaInfinitySwordMixin"));
        assert!(config.contains("AvaritiaToolUtilsMixin"));
    }
}
