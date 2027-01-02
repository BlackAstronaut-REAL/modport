//! NeoForge 1.21.1 target runtime adapters.

/// Shared helpers for Java source generation by the NeoForge runtime.
pub(crate) mod java;

/// NeoForge 1.21.1 runtime for source-recovered hotbar damage charging.
pub mod hotbar_charge;
pub use self::hotbar_charge::generate_hotbar_damage_charge_java;

/// NeoForge 1.21.1 runtime for source-recovered hotbar death-save behavior.
pub mod hotbar_death_save;
pub use self::hotbar_death_save::generate_hotbar_death_save_java;

/// NeoForge 1.21.1 combat damage and result runtime classes.
pub mod combat_damage;
pub use self::combat_damage::{generate_combat_damage_java, generate_damage_result_java};

/// NeoForge 1.21.1 equipment mitigation and armor aura runtime.
pub mod equipment_reduction;
pub use self::equipment_reduction::generate_equipment_damage_reduction_java;

/// NeoForge 1.21.1 target runtime for name-selection item abilities.
pub mod name_selection;
pub use self::name_selection::generate_name_selection_ability_java;

/// NeoForge 1.21.1 forbidden-blade area attack ability runtime.
pub mod forbidden_blade;
pub use self::forbidden_blade::generate_forbidden_blade_area_java;

/// NeoForge 1.21.1 melee mode-switch ability runtime.
pub mod mode_switch_melee;
pub use self::mode_switch_melee::generate_mode_switch_melee_java;

/// NeoForge 1.21.1 registry-driven item mode-toggle runtime.
pub mod item_mode_toggle;
pub use self::item_mode_toggle::generate_item_mode_toggle_java;

/// NeoForge 1.21.1 melee max-health and health-exchange ability runtime.
pub mod max_health_melee;
pub use self::max_health_melee::generate_melee_max_health_ability_java;

/// NeoForge 1.21.1 source-recovered Phantom Blade ability runtime.
pub mod phantom_blade;
pub use self::phantom_blade::generate_phantom_blade_ability_java;

/// NeoForge 1.21.1 secondary execute ability runtime.
pub mod hyper_knuckle_execute;
pub use self::hyper_knuckle_execute::generate_hyper_knuckle_execute_java;

/// NeoForge 1.21.1 melee true-damage and kill-reward ability runtime.
pub mod melee_true_damage;
pub use self::melee_true_damage::generate_melee_true_damage_ability_java;

/// NeoForge 1.21.1 ray attacks with health, mode, and effect conditions.
pub mod right_click_max_health;
pub use self::right_click_max_health::generate_right_click_max_health_java;

/// NeoForge 1.21.1 right-click ray target potion effects.
pub mod right_click_target_effects;
pub use self::right_click_target_effects::generate_right_click_target_effects_java;

/// NeoForge 1.21.1 server/client player-tracker runtime and HUD.
pub mod headhunter_tracker;
pub use self::headhunter_tracker::{
    generate_headhunter_tracker_client_java, generate_headhunter_tracker_java,
};

/// NeoForge 1.21.1 item hit-reaction callbacks for projectile wards and cooldown acceleration.
pub mod hit_reactions;
pub use self::hit_reactions::generate_max_attack_item_hit_reactions_java;

/// NeoForge 1.21.1 item callbacks for source-recovered harmful potion applications.
pub mod potion_reactions;
pub use self::potion_reactions::generate_potion_reactive_callbacks_java;

/// NeoForge 1.21.1 damage routing for relay entities and mounts.
pub mod damage_routing;
pub use self::damage_routing::generate_legacy_damage_routing_java;

/// NeoForge 1.21.1 owner-reactive minion, summon, and hotbar target runtime.
pub mod owner_reactive_minions;
pub use self::owner_reactive_minions::generate_owner_reactive_minion_hooks_java;

/// NeoForge 1.21.1 paired-mode weapon runtime.
pub mod paired_weapons;
pub use self::paired_weapons::generate_paired_weapon_hooks_java;

/// NeoForge 1.21.1 temporal rewind runtime.
pub mod temporal_rewind;
pub use self::temporal_rewind::generate_temporal_rewind_java;

/// NeoForge 1.21.1 melee weapon potion-effect runtime.
pub mod melee_potion_effects;
pub use self::melee_potion_effects::generate_melee_potion_effects_java;

/// NeoForge 1.21.1 source-recovered mining bonus drop runtime.
pub mod mining_bonus_drops;
pub use self::mining_bonus_drops::generate_mining_bonus_drop_events_java;

/// NeoForge 1.21.1 combat runtime orchestration and resource emission.
pub mod combat;
pub use self::combat::{
    write_native_combat, write_native_combat_with_adapters, write_native_combat_with_player_life,
};

/// NeoForge 1.21.1 ranged true-damage item ability runtime.
pub mod right_click_true_damage;
pub use self::right_click_true_damage::generate_right_click_true_damage_java;

/// NeoForge 1.21.1 legacy particle and projectile-trail runtime classes.
pub mod particles;
pub use self::particles::{
    generate_legacy_claw_marks_particle_java, generate_legacy_laser_fizzle_particle_java,
    generate_legacy_particle_registry_java, generate_legacy_particle_registry_java_with_laser_fizzle,
    generate_legacy_projectile_trails_java, generate_legacy_quantum_mark_particle_java,
};


/// Damage policy registry and biome bootstrap runtime writers.
pub mod damage_policy;
pub use self::damage_policy::{
    generate_damage_policy_bootstrap_java, generate_damage_policy_registry_java,
};


/// NeoForge 1.21.1 legacy potion effect classes, registry, and icon resources.
pub mod potion_effects;
pub use self::potion_effects::{
    generate_legacy_mob_effect_java, generate_legacy_potion_effect_registry_java,
    legacy_effect_java_field_name, write_legacy_potion_effect_icons, write_legacy_potion_effects,
};



/// NeoForge 1.21.1 Avaritia compatibility Mixin and refmap resources.
pub mod avaritia_mixins;
pub use self::avaritia_mixins::{
    generate_avaritia_mixin_config, generate_infinity_sword_mixin_java,
    generate_tool_utils_mixin_java, write_avaritia_mixins,
};




/// NeoForge 1.21.1 target implementation for world-splitter runtime behavior.
pub mod world_splitter;
pub use self::world_splitter::{generate_world_splitter_java, write_world_splitter_java};


/// NeoForge 1.21.1 target implementation for custom health overlay resources and GUI code.
pub mod health_overlay;
pub use self::health_overlay::{copy_health_overlay_texture, generate_health_overlay_java};


/// NeoForge 1.21.1 target implementation for crystal-charge tool event handling.
pub mod tool_charges;
pub use self::tool_charges::write_native_tool_charge_events_java;



/// NeoForge 1.21.1 machine recipe resource and inventory runtime writer.
pub mod machine_recipes;
pub use self::machine_recipes::{
    generate_machine_recipe_runtime_java, write_machine_recipe_resources,
};


/// NeoForge 1.21.1 player-life and armor passive runtime events.
pub mod player_life;
pub use self::player_life::{generate_player_life_events_java, write_player_life_events_java};

/// NeoForge 1.21.1 server/client runtime for Lost Infinity Puppet Master.
pub mod puppet_master;
pub use self::puppet_master::{generate_puppet_master_events_java, generate_puppet_master_client_java, write_puppet_master_runtime_java};


/// NeoForge 1.21.1 client-key and serverbound payload support for legacy IModeSelect items.
pub mod item_mode_key;

/// NeoForge 1.21.1 runtime for source-recovered multi-marker block actions and delayed blast effects.
pub mod marked_block_actions;


/// NeoForge 1.21.1 runtime writer for pickle-man stack buff behavior.
pub mod pickle_man_buff;
pub mod legacy_armor_sets;
pub mod lost_infinity_effects;
pub mod lost_infinity_player_events;
pub use self::pickle_man_buff::{generate_pickle_man_buff_java, write_pickle_man_buff_java};


/// NeoForge 1.21.1 target implementation for multi-life death-event behavior.
pub mod multilife;
pub use self::multilife::{generate_multi_life_events_java, write_multi_life_events_java};

/// NeoForge Ozor boss encounter runtime.
pub mod ozor_boss;
pub use self::ozor_boss::{generate_ozor_boss_events_java,write_ozor_boss_events_java};
pub mod droid_boss;
pub use self::droid_boss::{generate_droid_boss_events_java, write_droid_boss_events_java};
pub mod vycellia_boss;
pub use self::vycellia_boss::{generate_vycellia_boss_events_java, write_vycellia_boss_events_java};

/// NeoForge Cthulhu phase, barrier, minion and Rift Generator runtime.
pub mod cthulhu_boss;
pub use self::cthulhu_boss::{generate_cthulhu_boss_events_java, write_cthulhu_boss_events_java};

/// NeoForge 1.21.1 runtime for Lost Infinity maps, trials, and arena bosses.
pub mod lost_infinity_progression;
pub use self::lost_infinity_progression::{generate_lost_infinity_progression_java, write_lost_infinity_progression_java};


/// Legacy ModelBase motion translator emitted as NeoForge 1.21.1 setupAnim code.
pub mod model_motion;

/// NeoForge entity render-layer helper for textures with partial alpha.
pub mod translucent_mobs;


/// Optional JEI and EMI recipe-viewer plugin generation and acquisition catalog.
pub mod recipe_viewers;
