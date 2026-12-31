//! Compiled-registry worldgen and legacy compatibility output stage.
//!
//! The stage deliberately preserves the historical scan guard and write order.
//! It owns compiled biome/dimension recovery and the associated legacy post-passes.

use super::*;

pub(super) struct CompiledWorldgenStageContext<'a> {
    pub(super) input_roots: &'a [PathBuf],
    pub(super) roots: &'a [PathBuf],
    pub(super) graph: &'a crate::discovery::mod_graph::ModGraph,
    pub(super) native_entities: &'a [EntityMetadata],
    pub(super) native_combat: &'a mut Option<crate::conversion::combat::plan::NativeCombatPlan>,
    pub(super) source_mod_id: &'a str,
    pub(super) target_mod_id: &'a str,
    pub(super) target_package: &'a str,
    pub(super) output_root: &'a Path,
    pub(super) resources_root: &'a Path,
    pub(super) orespawn_adapter_active: bool,
    pub(super) generated_java_files: &'a mut Vec<String>,
    pub(super) generated_resource_files: &'a mut Vec<String>,
    pub(super) warnings: &'a mut Vec<String>,
}

pub(super) fn run_compiled_worldgen_stage(context: CompiledWorldgenStageContext<'_>) {
    let CompiledWorldgenStageContext {
        input_roots, roots, graph, native_entities, mut native_combat,
        source_mod_id, target_mod_id, target_package, output_root, resources_root,
        orespawn_adapter_active, generated_java_files, generated_resource_files, mut warnings,
    } = context;

crate::timing::lap("w_scan_registrations");
match crate::discovery::compiled_registry::scan_compiled_registrations(input_roots) {
    Ok(index) => {
crate::timing::lap("w_biomes");
        let biomes = crate::source::forge::common::worldgen::biomes::scan_legacy_biomes(&index);
        if let Some(combat) = native_combat.as_mut() {
            let mut biome_damage_classes =
                crate::conversion::combat::biome_damage::discover_biome_damage_classes(roots, &biomes);
            let compiled_biome_damage_classes =
                crate::conversion::combat::biome_damage::discover_compiled_biome_damage_classes(&graph.class_files, &biomes);
            for recovered in compiled_biome_damage_classes {
                if !biome_damage_classes.iter().any(|existing| existing.biome_slug == recovered.biome_slug) {
                    biome_damage_classes.push(recovered);
                }
            }
            biome_damage_classes.sort_by(|left, right| left.biome_slug.cmp(&right.biome_slug));
            combat.biome_damage_classes = biome_damage_classes;
            if !combat.biome_damage_classes.is_empty() {
                warnings.push(format!(
                    "Recovered damage-class allowlists for {} biome(s) from source and compiled return-value behavior.",
                    combat.biome_damage_classes.len()
                ));
            }
        }
        if !biomes.is_empty() {
            match crate::source::forge::common::worldgen::biomes::write_legacy_biomes(&resources_root, &target_mod_id, &biomes) {
                Ok(files) => {
                    warnings.push(format!(
                        "{} legacy biome(s) were emitted with recovered climate values; custom decorate hooks are translated separately when a matching source-backed generator/biome pair is recovered.",
                        files.len()
                    ));
                    generated_resource_files.extend(files);
                }
                Err(error) => warnings.push(format!("Could not write legacy biomes: {error:#}")),
            }
        }
        let mut biome_fields = crate::source::forge::common::worldgen::biomes::biome_static_fields(&index, &biomes);
        let mut spawn_rules = crate::source::forge::common::entities::spawn::scan_spawn_rules(&index);
crate::timing::lap("w_dimensions_scan");
        let scanned_dimensions = crate::source::forge::common::dimensions::providers::scan_legacy_dimensions(&index);
        let mut dimension_spawns = crate::source::forge::common::dimensions::compiled::scan_dimension_spawns(&index, &scanned_dimensions);
        let provider_listed: std::collections::BTreeSet<String> = dimension_spawns.iter()
            .flat_map(|r| r.biome_fields.iter().filter_map(|f| f.strip_prefix("DIM.")).map(str::to_owned)).collect();
        dimension_spawns.extend(crate::source::forge::common::dimensions::compiled::scan_biome_class_spawns(&index, &scanned_dimensions, &provider_listed));
        for rule in &dimension_spawns {
            for field in &rule.biome_fields {
                if let Some(slug) = field.strip_prefix("DIM.") {
                    biome_fields.insert(field.clone(), format!("dim_{slug}"));
                }
            }
        }
        spawn_rules.extend(dimension_spawns);
        let dimension_restricted_classes: BTreeSet<String> = native_entities.iter()
            .filter(|entity| entity.behavior.spawn_rules.dimension_id.is_some_and(|dimension| dimension != 0))
            .map(|entity| compact(&entity.class_name))
            .collect();
        spawn_rules.retain(|rule| {
            !dimension_restricted_classes.contains(&compact(&rule.entity_class))
                || !rule.biome_fields.is_empty()
                || !rule.biome_types.is_empty()
        });
        if !spawn_rules.is_empty() {
            let registry_by_class: BTreeMap<String, String> = native_entities.iter()
                .map(|entity| (entity.class_name.clone(), normalized_id(&entity.registry_name))).collect();
            match crate::source::forge::common::entities::spawn::write_spawn_rules(&resources_root, &target_mod_id, &spawn_rules, &registry_by_class, &biome_fields) {
                Ok(files) => {
                    if !files.is_empty() {
                        warnings.push(format!(
                            "{} natural spawn biome modifier(s) were emitted; mod biomes named in the spawn call are targeted directly, BiomeDictionary types map to tags, and unrestricted rules fall back to the overworld tag.",
                            files.len()
                        ));
                    }
                    generated_resource_files.extend(files);
                }
                Err(error) => warnings.push(format!("Could not write legacy spawn rules: {error:#}")),
            }
        }
crate::timing::lap("w_dimensions2");
        let mut dimensions = crate::source::forge::common::dimensions::providers::scan_legacy_dimensions(&index);
        for dim in &mut dimensions {
            if let Some(provider) = dim.biome_provider.clone() {
                dim.biome_slug = crate::source::forge::common::worldgen::biomes::biome_for_provider(&index, &provider, &biomes);
            }
        }
        if !dimensions.is_empty() {
crate::timing::lap("x_grid");
            let detected_grid_plans = crate::source::forge::common::worldgen::grid_source::scan_legacy_grid_generators(
                roots, &index, &dimensions, &source_mod_id, &target_mod_id
            );
crate::timing::lap("x_cartographer");
            let detected_cartographer_plans =
                crate::source::forge::common::worldgen::grid_source::scan_legacy_cartographer_generators(roots, &dimensions);
crate::timing::lap("x_random_template");
            let detected_random_template_plans =
                crate::source::forge::common::worldgen::grid_source::scan_legacy_outpost_random_generators(roots, &dimensions);
            let mut active_grid_plans = Vec::new();
            let mut active_cartographer_plans = Vec::new();
            let mut active_random_template_plans = Vec::new();
crate::timing::lap("x_mirror_scan");
            let detected_mirror_plans =
                crate::source::forge::common::dimensions::mirror::scan_legacy_dimension_mirror_plans(roots, &index, &dimensions);
crate::timing::lap("x_after_mirror_scan");
crate::timing::lap("y_mirror");
            let mut active_mirror_plans = Vec::new();
            if !detected_mirror_plans.is_empty() {
                match crate::source::forge::common::dimensions::mirror::write_legacy_dimension_mirror_java(
                    output_root, &target_package, &target_mod_id, &detected_mirror_plans
                ) {
                    Ok(files) => {
                        generated_java_files.extend(files);
                        active_mirror_plans = detected_mirror_plans.clone();
                        warnings.push(format!(
                            "{} legacy chunk-mirroring dimension handler(s) were translated from chunk-load behavior.",
                            active_mirror_plans.len()
                        ));
                    }
                    Err(error) => warnings.push(format!(
                        "Could not emit legacy chunk-mirroring dimension handler; affected dimensions retain the void fallback: {error:#}"
                    )),
                }
            }
            let needs_grid_codec = !detected_grid_plans.is_empty()
                || !detected_cartographer_plans.is_empty()
                || !detected_random_template_plans.is_empty()
                || dimensions.iter().any(|dimension| !dimension.fixed_placements.is_empty());
            if needs_grid_codec {
                match crate::source::forge::common::worldgen::grid_source::write_legacy_grid_generator_java(
                    output_root, &target_package, &target_mod_id
                ) {
                    Ok(files) => {
                        generated_java_files.extend(files);
                        active_grid_plans = detected_grid_plans.clone();
                        active_cartographer_plans = detected_cartographer_plans.clone();
                        active_random_template_plans = detected_random_template_plans.clone();
                    }
                    Err(error) => warnings.push(format!(
                        "Could not emit native legacy template chunk generator; affected dimensions retain the conservative fallback: {error:#}"
                    )),
                }
            }

crate::timing::lap("y_noise_scan");
            let mut detected_noise_plans = crate::source::forge::common::worldgen::noise::scan_legacy_noise_generators(
                roots, &source_mod_id, &target_mod_id, &index, &dimensions, &biomes, &biome_fields
            );
crate::timing::lap("y_bytecode_noise");
            let bytecode_noise_plans = crate::source::forge::common::dimensions::compiled::scan_noise_plans(
                &index, &dimensions, &biomes, &target_mod_id, &detected_noise_plans
            );
            detected_noise_plans.extend(bytecode_noise_plans);
crate::timing::lap("y_cave");
            let detected_cave_plans = crate::source::forge::common::worldgen::noise::scan_legacy_cave_generators(
                roots, &index, &detected_noise_plans, &target_mod_id
            );
            let cave_plan = detected_cave_plans.first();
            let mut active_noise_plans = Vec::new();
            if !detected_noise_plans.is_empty() {
                match crate::source::forge::common::worldgen::noise::write_legacy_noise_generator_java(
                    output_root, &target_package, &target_mod_id, cave_plan
                ) {
                    Ok(files) => {
                        generated_java_files.extend(files);
                        active_noise_plans = detected_noise_plans.clone();
                    }
                    Err(error) => warnings.push(format!(
                        "Could not emit native legacy octave-noise chunk generator; affected dimensions retain the conservative fallback: {error:#}"
                    )),
                }
            }

crate::timing::lap("y_decoration_scan");
            let detected_decoration_plans = crate::source::forge::common::worldgen::biome_decoration::scan_legacy_biome_decorations(
                roots, &index, &active_noise_plans, &biomes, &target_mod_id
            );
            if !detected_decoration_plans.is_empty() {
crate::timing::lap("w_biome_decoration");
                match crate::source::forge::common::worldgen::biome_decoration::write_legacy_biome_decoration(
                    output_root, &resources_root, &target_package, &target_mod_id,
                    &detected_decoration_plans
                ) {
                    Ok(files) => {
                        for file in files {
                            if file.ends_with(".java") {
                                generated_java_files.push(file);
                            } else {
                                generated_resource_files.push(file);
                            }
                        }
                        warnings.push(format!(
                            "{} custom legacy biome decoration feature(s) were emitted at VEGETAL_DECORATION; source block references were remapped into the target namespace. Coral family geometry currently uses the bounded procedural compatibility generator.",
                            detected_decoration_plans.len()
                        ));
                    }
                    Err(error) => warnings.push(format!(
                        "Could not emit custom legacy biome decoration feature; native terrain remains active but biome decoration was not translated: {error:#}"
                    )),
                }
            }

            // The three recoveries only read the registry index, so they run side by side.
crate::timing::lap("y_trees");
            let (provider_trees, recovered_structures, huge_trees) = if orespawn_adapter_active {
                crate::mods::orespawn::worldgen::code_structures::set_entity_ids(native_entities.iter().map(|e| (e.class_name.clone(), normalized_id(&e.registry_name))));
                let (provider_trees, (structures, huge)) = rayon::join(
                    || { let t = std::time::Instant::now(); let r = crate::mods::orespawn::worldgen::code_structures::recover_provider_trees(&index, &target_mod_id); if std::env::var_os("MODPORT_TIMING").is_some() { eprintln!("[timing] recover_provider_trees {:.2}s", t.elapsed().as_secs_f64()); } r },
                    || rayon::join(
                        || { let t = std::time::Instant::now(); let r = crate::mods::orespawn::worldgen::code_structures::recover_code_structures(&index, &target_mod_id); if std::env::var_os("MODPORT_TIMING").is_some() { eprintln!("[timing] recover_code_structures {:.2}s", t.elapsed().as_secs_f64()); } r },
                        || { let t = std::time::Instant::now(); let r = crate::mods::orespawn::worldgen::code_structures::recover_huge_trees(&index, &target_mod_id); if std::env::var_os("MODPORT_TIMING").is_some() { eprintln!("[timing] recover_huge_trees {:.2}s", t.elapsed().as_secs_f64()); } r },
                    ),
                );
                (provider_trees, structures, huge)
            } else {
                (Vec::new(), Vec::new(), Vec::new())
            };
            if orespawn_adapter_active {
                let mut code_structures = recovered_structures;
            code_structures.extend(provider_trees.iter().cloned());
            code_structures.extend(huge_trees);
            {
crate::timing::lap("y_after_trees");
                let veggie_biomes: Vec<String> = crate::mods::orespawn::worldgen::code_structures::veggie_dimension_suffixes(&index).iter().filter_map(|suffix| {
                    dimensions.iter().filter(|d| !d.void_terrain).find(|d| crate::mods::orespawn::worldgen::code_structures::provider_suffix(&d.provider_class) == suffix.as_str()).map(|d| {
                        d.biome_slug.as_deref().map(|s| format!("{target_mod_id}:{s}"))
                            .unwrap_or_else(|| crate::source::forge::common::dimensions::compiled::dimension_biome_id(&target_mod_id, &d.slug))
                    })
                }).collect();
                let has_duplicator = crate::mods::orespawn::worldgen::code_structures::has_duplicator_block(output_root, &target_package);
crate::timing::lap("w_veggies");
                match crate::mods::orespawn::worldgen::veggies::write(&resources_root, &target_mod_id, &veggie_biomes, has_duplicator, &std::fs::read_to_string(output_root.join("src/main/java").join(target_package.replace('.', "/")).join("registry/ModBlocks.java")).unwrap_or_default()) {
                    Ok(files) => generated_resource_files.extend(files),
                    Err(error) => warnings.push(format!("Could not emit veggie decoration: {error:#}")),
                }
            }
            if !code_structures.is_empty() {
crate::timing::lap("w_code_structures");
                match crate::mods::orespawn::worldgen::code_structures::write_code_structures(
                    output_root, &resources_root, &target_package, &target_mod_id, &code_structures,
                    &dimensions.iter().filter(|d| !d.void_terrain).map(|d| {
                        let suffix = crate::mods::orespawn::worldgen::code_structures::provider_suffix(&d.provider_class).to_owned();
                        let biome = d.biome_slug.as_deref().map(|s| format!("{target_mod_id}:{s}"))
                            .unwrap_or_else(|| crate::source::forge::common::dimensions::compiled::dimension_biome_id(&target_mod_id, &d.slug));
                        (suffix, biome)
                    }).collect()
                ) {
                    Ok(files) => {
                        for file in files {
                            if file.ends_with(".java") { generated_java_files.push(file); } else { generated_resource_files.push(file); }
                        }
                        let placed = code_structures.iter().filter(|s| s.chance > 0).count();
                        warnings.push(format!(
                            "{} code-built legacy structure(s) were recorded from bytecode and baked into NBT templates; {placed} generate in the world with the chance and biomes read from the original add* methods. Chest loot and some spawner mobs are not translated.",
                            code_structures.len()
                        ));
                    }
                    Err(error) => warnings.push(format!("Could not emit code-built legacy structures: {error:#}")),
                }
            }
            }


            if orespawn_adapter_active {
crate::timing::lap("w_machines");
match crate::mods::orespawn::blocks::vanilla_machines::write_vanilla_machines(output_root, &resources_root, &target_package, &target_mod_id, &index) {
                Ok(files) => {
                    if !files.is_empty() {
                        for file in files {
                            if file.ends_with(".java") { generated_java_files.push(file); } else { generated_resource_files.push(file); }
                        }
                        warnings.push("Legacy workbench and furnace blocks were rebuilt on the vanilla crafting table and furnace so their GUIs, recipes and fuel work.".to_owned());
                    }
                }
                Err(error) => warnings.push(format!("Could not rebuild legacy workbench/furnace blocks: {error:#}")),
            }
            }
            {
                let loot = crate::source::forge::v1_7_10::worldgen::chest_loot::LootIndex::scan(&index, &target_mod_id);
                match crate::source::forge::v1_7_10::worldgen::chest_loot::write_hooks(output_root, &target_package, &loot) {
                    Ok(files) if !files.is_empty() => {
                        generated_java_files.extend(files);
                        warnings.push("Items the legacy mod added to vanilla chest categories are appended to the vanilla loot tables.".to_owned());
                    }
                    Ok(_) => {}
                    Err(error) => warnings.push(format!("Could not emit chest loot hooks: {error:#}")),
                }
            }
crate::timing::lap("w_item_models");
            match crate::conversion::items::models::write_item_models(output_root, &resources_root, &target_package, &target_mod_id, &index, &graph.class_files, &mut warnings) {
                Ok(files) => {
                    if !files.is_empty() {
                        generated_java_files.extend(files);
                        warnings.push("Legacy held 3D item models are rendered through a custom item renderer while held; GL transforms were replayed from bytecode and may need in-game tuning.".to_owned());
                    }
                }
                Err(error) => warnings.push(format!("Could not emit held item models: {error:#}")),
            }
            match crate::source::forge::v1_7_10::recipes::write_recipes(output_root, &output_root.join("src/main/resources"), &target_mod_id, &graph.java_files) {
                Ok((0, 0)) => {}
                Ok((written, skipped)) => warnings.push(format!("Code-defined crafting recipes: {written} converted from GameRegistry calls, {skipped} skipped (unresolved items, spawn eggs or stack variables).")),
                Err(error) => warnings.push(format!("Could not convert code-defined recipes: {error:#}")),
            }
            {
                let removed = crate::source::forge::v1_7_10::recipes::clean_recipes(output_root, &output_root.join("src/main/resources"), &target_mod_id);
                if removed > 0 { warnings.push(format!("Recipe cleanup: removed {removed} duplicate or unresolved recipe files.")); }
            }
            if orespawn_adapter_active {
crate::timing::lap("w_spawn_eggs");
match crate::mods::orespawn::entities::spawn_eggs::write(output_root, &target_package, &target_mod_id, &graph.java_files) {
                Ok((0, 0)) => {}
                Ok((done, missed)) => warnings.push(format!("Spawn eggs: {done} eggs now spawn their mob, {missed} left as plain items (mob not found in the port).")),
                Err(error) => warnings.push(format!("Could not convert spawn eggs: {error:#}")),
            }
            }
            if orespawn_adapter_active {
match crate::mods::orespawn::projectiles::hits::write(output_root, &target_package, &target_mod_id, &graph.java_files) {
                Ok((0, 0)) => {}
                Ok((done, skipped)) => warnings.push(format!("Thrown projectiles: {done} got damage/effects from their original impact code, {skipped} left without impact logic (no recoverable damage).")),
                Err(error) => warnings.push(format!("Could not convert projectile impacts: {error:#}")),
            }
            }
            match crate::source::forge::common::dimensions::travel::write_entity_travel(output_root, &target_package, &target_mod_id, &graph.java_files, &dimensions) {
                Ok(0) => {}
                Ok(n) => warnings.push(format!("{n} entity(ies) that teleported players between dimensions on right-click now do so again (empty hand).")),
                Err(error) => warnings.push(format!("Could not add dimension travel: {error:#}")),
            }
            match crate::source::forge::common::dimensions::travel::write_village_sets(output_root, &target_mod_id, &graph.java_files, &dimensions) {
                Ok(0) => {}
                Ok(n) => warnings.push(format!("{n} custom village generator(s) were rebuilt as structure sets with the original spacing.")),
                Err(error) => warnings.push(format!("Could not add village structure sets: {error:#}")),
            }
            warnings.extend(crate::mods::registry::write_registered_adapters(
                output_root, &target_package, &target_mod_id,
            ));
            if orespawn_adapter_active {
crate::timing::lap("w_item_uses");
match crate::mods::orespawn::items::uses::write(output_root, &target_package, &target_mod_id, &graph.java_files) {
                Ok(0) => {}
                Ok(_) => warnings.push("Item uses: Thunder Staff, Squid Zooka, Step Up/Down/Across, Instant Shelter and Miner's Dream now work.".to_owned()),
                Err(error) => warnings.push(format!("Could not add item uses: {error:#}")),
            }
            }
            if orespawn_adapter_active {
match crate::mods::orespawn::blocks::tints::write(output_root, &target_package, &target_mod_id, &graph.java_files) {
                Ok(0) => {}
                Ok(count) => warnings.push(format!("Block tints: {count} blocks (leaves, ant blocks, crystal leaves) now get their original render-time colour.")),
                Err(error) => warnings.push(format!("Could not add block tints: {error:#}")),
            }
            }
            match crate::conversion::blocks::transparency::write(output_root) {
                Ok(0) => {}
                Ok(count) => warnings.push(format!("Block transparency: {count} block models with transparent textures now use the cutout/translucent render type.")),
                Err(error) => warnings.push(format!("Could not apply block transparency: {error:#}")),
            }
            match crate::targets::neoforge::v1_21_1::runtime::translucent_mobs::write(output_root, &target_package) {
                Ok(0) => {}
                Ok(count) => warnings.push(format!("Translucent mobs: {count} mob textures with semi-transparent pixels now use the translucent render layer.")),
                Err(error) => warnings.push(format!("Could not apply mob texture transparency: {error:#}")),
            }
            if orespawn_adapter_active {
crate::timing::lap("w_sword_hits");
match crate::mods::orespawn::items::sword_hits::write(output_root, &target_package, &target_mod_id, &graph.java_files) {
                Ok(0) => {}
                Ok(count) => warnings.push(format!("Sword hits: {count} swords now apply their original on-hit effects.")),
                Err(error) => warnings.push(format!("Could not convert sword hit effects: {error:#}")),
            }
            }
            if orespawn_adapter_active {
match crate::mods::orespawn::items::food_effects::write(output_root, &target_package, &graph.java_files) {
                Ok(0) => {}
                Ok(count) => warnings.push(format!("Food effects: {count} foods now apply their original potion effects when eaten.")),
                Err(error) => warnings.push(format!("Could not convert food effects: {error:#}")),
            }
            }
            if orespawn_adapter_active {
match crate::mods::orespawn::entities::easter_bunny_eggs::write(output_root, &target_package, &target_mod_id, &graph.java_files) {
                Ok(0) => {}
                Ok(count) => warnings.push(format!("Easter Bunny: now lays random spawn eggs ({count} outcomes).")),
                Err(error) => warnings.push(format!("Could not add Easter Bunny eggs: {error:#}")),
            }
            }
            if orespawn_adapter_active {
match crate::mods::orespawn::entities::beaver_chop::write(output_root, &target_package, graph.java_files.contains_key("Beaver")) {
                Ok(0) => {}
                Ok(_) => warnings.push("Beaver: now walks to nearby wood, fells the connected tree, heals and plays the chainsaw sound.".to_owned()),
                Err(error) => warnings.push(format!("Could not add the Beaver chopping goal: {error:#}")),
            }
            }
            if orespawn_adapter_active {
match crate::mods::orespawn::items::ultimate_bow::write(output_root, &target_package, &graph.java_files) {
                Ok(0) => {}
                Ok(_) => warnings.push("Ultimate Bow: now fires instantly at full velocity without ammo (original release-to-fire behaviour), with its built-in Flame/Power.".to_owned()),
                Err(error) => warnings.push(format!("Could not convert the Ultimate Bow: {error:#}")),
            }
            }
            if orespawn_adapter_active {
match crate::mods::orespawn::entities::spawn_rules::write(output_root, &target_package, &target_mod_id, &graph.java_files) {
                Ok((0, 0)) => {}
                Ok((done, missed)) => warnings.push(format!("Natural spawning: {done} addSpawn rule groups became biome spawn modifiers, {missed} skipped (mob or biome not mapped).")),
                Err(error) => warnings.push(format!("Could not convert spawn rules: {error:#}")),
            }
            }
            if orespawn_adapter_active {
crate::timing::lap("w_entity_stats");
match crate::mods::orespawn::entities::stats::write(output_root, &target_package, &graph.java_files) {
                Ok((0, 0)) => {}
                Ok((done, missed)) => warnings.push(format!("Mob stats: health/attack/armor patched on {done} mob entities from OreSpawnMain stats, {missed} not matched.")),
                Err(error) => warnings.push(format!("Could not apply mob stats: {error:#}")),
            }
            }
            match crate::source::forge::common::entities::effects::write(output_root, &target_package, &graph.java_files) {
                Ok((0, 0)) => {}
                Ok((written, skipped)) => warnings.push(format!("Mob effects: {written} mob(s) got on-hit potion effects and/or death clouds carried over from attackEntityAsMob/attackEntityFrom, {skipped} could not be placed.")),
                Err(error) => warnings.push(format!("Could not convert mob effects: {error:#}")),
            }
            match crate::source::forge::v1_7_10::entities::drops::write(output_root, &target_package, &target_mod_id, &graph.java_files) {
                Ok((0, 0)) => {}
                Ok((written, skipped)) => warnings.push(format!("Mob drops: {written} mob death-drop tables carried over from dropFewItems, {skipped} skipped (bodies using other entity state).")),
                Err(error) => warnings.push(format!("Could not convert mob drops: {error:#}")),
            }
            if orespawn_adapter_active {
                match crate::mods::orespawn::entities::bosses::write(output_root, &target_package, &target_mod_id) {
                    Ok(0) => {}
                    Ok(done) => warnings.push(format!("Mod-specific: OreSpawn boss combat rules (attack scaling, damage cap, large-attacker punishment, knockback, dragon damage) added to {done} boss mob(s).")),
                    Err(error) => warnings.push(format!("Could not add boss combat rules: {error:#}")),
                }
                match crate::mods::orespawn::entities::spider_robot::write(output_root, &target_package, &target_mod_id) {
                    Ok(0) => {}
                    Ok(_) => warnings.push("Mod-specific: OreSpawn giant robot spider legs, mounting and driving added.".to_owned()),
                    Err(error) => warnings.push(format!("Could not add robot spider behaviour: {error:#}")),
                }
                match crate::mods::orespawn::entities::enchant_glint::write(output_root, &target_package) {
                    Ok(false) => {}
                    Ok(true) => warnings.push("Mod-specific: OreSpawn Enchanted Golden Apple Cow got an enchantment glint layer.".to_owned()),
                    Err(error) => warnings.push(format!("Could not add cow glint: {error:#}")),
                }
                match crate::mods::orespawn::entities::giant_robot_model::write(output_root, &target_package, &target_mod_id) {
                    Ok(0) => {}
                    Ok(_) => warnings.push("Mod-specific: OreSpawn Jeffery walk-cycle model animation restored.".to_owned()),
                    Err(error) => warnings.push(format!("Could not fix Jeffery model: {error:#}")),
                }
                match crate::mods::orespawn::entities::mob_heads::write(output_root, &target_package, &target_mod_id) {
                    Ok(0) => {}
                    Ok(done) => warnings.push(format!("Mod-specific: OreSpawn {done} boss head entit(ies) locked to their body's head.")),
                    Err(error) => warnings.push(format!("Could not lock boss heads: {error:#}")),
                }
                match crate::mods::orespawn::entities::zoo_items::write(output_root, &target_package, &target_mod_id) {
                    Ok(0) => {}
                    Ok(_) => warnings.push("Mod-specific: OreSpawn Zoo Keeper and Zoo Cage items now do their original jobs.".to_owned()),
                    Err(error) => warnings.push(format!("Could not add zoo items: {error:#}")),
                }
                match crate::mods::orespawn::entities::worms::write(output_root, &target_package, &target_mod_id) {
                    Ok(0) => {}
                    Ok(done) => warnings.push(format!("Mod-specific: OreSpawn worm burrowing, armour stealing and brood added to {done} worm mob(s).")),
                    Err(error) => warnings.push(format!("Could not add worm behaviour: {error:#}")),
                }
                match crate::mods::orespawn::entities::caterkiller::write(output_root, &target_package, &target_mod_id) {
                    Ok(0) => {}
                    Ok(_) => warnings.push("Mod-specific: OreSpawn CaterKiller hunting, webs, foliage eating and pupation added.".to_owned()),
                    Err(error) => warnings.push(format!("Could not add CaterKiller behaviour: {error:#}")),
                }
                match crate::mods::orespawn::entities::robots::write(output_root, &target_package, &target_mod_id) {
                    Ok(0) => {}
                    Ok(done) => warnings.push(format!("Mod-specific: OreSpawn robot laser fire added to {done} robot mob(s).")),
                    Err(error) => warnings.push(format!("Could not add robot shooting: {error:#}")),
                }
                match crate::mods::orespawn::projectiles::laserball::write(output_root, &target_package, &target_mod_id) {
                    Ok(0) => {}
                    Ok(_) => warnings.push("Mod-specific: OreSpawn LaserBall projectile rewritten (damage, explosion, own item, robot immunity).".to_owned()),
                    Err(error) => warnings.push(format!("Could not rewrite LaserBall: {error:#}")),
                }
                match crate::mods::orespawn::entities::fireflies::write(output_root, &target_package, &target_mod_id) {
                    Ok(0) => {}
                    Ok(_) => warnings.push("Mod-specific: OreSpawn fireflies now glow.".to_owned()),
                    Err(error) => warnings.push(format!("Could not add firefly glow: {error:#}")),
                }
                match crate::mods::orespawn::items::bows::write(output_root, &target_package, &target_mod_id) {
                    Ok(0) => {}
                    Ok(_) => warnings.push("Mod-specific: OreSpawn Ultimate Bow and Skate Bow are real draw-and-release bows again.".to_owned()),
                    Err(error) => warnings.push(format!("Could not add bows: {error:#}")),
                }
                match crate::mods::orespawn::items::melee_reach::write(output_root, &target_package, &target_mod_id) {
                    Ok(0) => {}
                    Ok(done) => warnings.push(format!("Mod-specific: OreSpawn {done} swing-projectile sword(s) turned into extra-reach melee.")),
                    Err(error) => warnings.push(format!("Could not patch swing swords: {error:#}")),
                }
                match crate::mods::orespawn::items::armor_glide::write(output_root, &target_package, &target_mod_id) {
                    Ok(0) => {}
                    Ok(_) => warnings.push("Mod-specific: OreSpawn glide boots (Royal, Peacock Feather, Queen) now slow falls.".to_owned()),
                    Err(error) => warnings.push(format!("Could not add glide boots: {error:#}")),
                }
                match crate::mods::orespawn::miners_dream::write_royal_drop_blacklist(output_root, &target_package, &target_mod_id) {
                    Ok(0) => {}
                    Ok(_) => warnings.push("Mod-specific: OreSpawn /royaldrops blacklist command to keep chosen items out of the King's random drops.".to_owned()),
                    Err(error) => warnings.push(format!("Could not add King drop blacklist: {error:#}")),
                }
            }
crate::timing::lap("w_drops");
            match crate::source::forge::common::entities::drops::write_compiled(
                output_root, &target_package, &target_mod_id, &graph.class_files, &graph.field_registry
            ) {
                Ok((0, 0)) => {}
                Ok((written, skipped)) => warnings.push(format!(
                    "Compiled mob drops: {written} straight-line vanilla drop reward table(s) recovered; {skipped} branching, random, dynamic, or unresolved compiled table(s) remain partial."
                )),
                Err(error) => warnings.push(format!("Could not recover compiled mob drops: {error:#}")),
            }
            if orespawn_adapter_active {
crate::timing::lap("w_crystal");
match crate::mods::orespawn::worldgen::crystal_dungeon::write(output_root, &output_root.join("src/main/resources"), &target_package, &target_mod_id, &graph.java_files) {
                Ok(Some(files)) => {
                    generated_java_files.extend(files);
                    warnings.push("Crystal dimension underground: the 4x4 bedrock maze at y=25 and its scattered chests and spawners are regenerated for every new Crystal chunk.".to_owned());
                }
                Ok(None) => {}
                Err(error) => warnings.push(format!("Could not emit the crystal dungeon: {error:#}")),
            }
            }
            if orespawn_adapter_active {
if let Some(tables) = crate::mods::orespawn::entities::cages::scan(&graph.java_files, &target_mod_id) {
                match crate::mods::orespawn::entities::cages::write_cages(output_root, &target_package, &target_mod_id, &tables,
                    &native_entities.iter().map(|e| (e.class_name.clone(), normalized_id(&e.registry_name))).collect::<Vec<_>>()) {
                    Ok(files) => {
                        generated_java_files.extend(files);
                        warnings.push("Critter cages: thrown empty cages capture mobs and caged items release them, replayed from the decompiled EntityCage/CritterCage tables.".to_owned());
                    }
                    Err(error) => warnings.push(format!("Could not emit critter cages: {error:#}")),
                }
            }
            }
            let config_entries = crate::source::forge::common::config::scan_config_entries(roots);
crate::timing::lap("w_config");
            match crate::source::forge::common::config::write_legacy_config(output_root, &target_package, &target_mod_id, &config_entries) {
                Ok(files) => {
                    if !files.is_empty() {
                        generated_java_files.extend(files);
                        warnings.push(format!("Recovered {} legacy configuration entries into a NeoForge common config; <Mob>Enable switches gate natural spawns.", config_entries.len()));
                    }
                }
                Err(error) => warnings.push(format!("Could not emit the legacy config: {error:#}")),
            }
            match crate::source::forge::v1_7_10::items::enchant_on_create::write_enchant_on_create(output_root, &target_package, &target_mod_id, &index) {
                Ok(files) => {
                    if !files.is_empty() {
                        generated_java_files.extend(files);
                        warnings.push("Items that enchanted themselves in the legacy onCreated hook now apply those enchantments when crafted.".to_owned());
                    }
                }
                Err(error) => warnings.push(format!("Could not emit craft-time enchantments: {error:#}")),
            }
            if orespawn_adapter_active {
if crate::mods::orespawn::worldgen::skylands::has_island_generator(&index) {
                if let Some(d) = dimensions.iter().find(|d| d.slug == "islands" && !d.void_terrain) {
                    let biome = crate::source::forge::common::dimensions::compiled::dimension_biome_id(&target_mod_id, &d.slug);
crate::timing::lap("w_skylands");
                    match crate::mods::orespawn::worldgen::skylands::write_skylands(output_root, &resources_root, &target_package, &target_mod_id, &biome) {
                        Ok(files) => {
                            for file in files {
                                if file.ends_with(".java") { generated_java_files.push(file); } else { generated_resource_files.push(file); }
                            }
                            warnings.push("Floating islands were generated for the Islands dimension from the legacy Island entity's shape; they are static (the original drifted them).".to_owned());
                        }
                        Err(error) => warnings.push(format!("Could not emit skyland islands: {error:#}")),
                    }
                }
            }
            }

crate::timing::lap("w_dimension_write");
            match crate::source::forge::common::dimensions::providers::write_legacy_dimensions_with_worldgen_plans(
                &resources_root, &target_mod_id, &dimensions, &active_grid_plans,
                &active_noise_plans, &active_cartographer_plans, &active_random_template_plans
            ) {
                Ok(files) => generated_resource_files.extend(files),
                Err(error) => warnings.push(format!("Could not write legacy dimensions: {error:#}")),
            }
            match crate::source::forge::common::dimensions::mirror::write_mirror_dimension_types(
                &resources_root, &target_mod_id, &dimensions, &active_mirror_plans
            ) {
                Ok(files) => generated_resource_files.extend(files),
                Err(error) => warnings.push(format!("Could not apply legacy mirrored-dimension height settings: {error:#}")),
            }
            {
                let flats = crate::source::forge::common::dimensions::compiled::scan_flat_dimensions(&index, &dimensions, &target_mod_id);
                if !flats.is_empty() {
                    match crate::source::forge::common::dimensions::compiled::write_flat_dimensions(&resources_root, &target_mod_id, &flats) {
                        Ok(files) => {
                            warnings.push(format!(
                                "{} dimension(s) use a flat layer table recovered from the compiled chunk provider constructor.",
                                flats.len()
                            ));
                            let _ = files;
                            match crate::source::forge::common::dimensions::compiled::write_dimension_content(&resources_root, &target_mod_id, &index, &dimensions, &provider_trees,
                                &{
                                    let mut listed = crate::source::forge::common::dimensions::compiled::scan_dimension_spawns(&index, &dimensions).iter()
                                        .flat_map(|r| r.biome_fields.iter().filter_map(|f| f.strip_prefix("DIM.")).map(str::to_owned).collect::<Vec<_>>())
                                        .collect::<std::collections::BTreeSet<String>>();
                                    let rest = crate::source::forge::common::dimensions::compiled::scan_biome_class_spawns(&index, &dimensions, &listed);
                                    listed.extend(rest.iter().flat_map(|r| r.biome_fields.iter().filter_map(|f| f.strip_prefix("DIM.")).map(str::to_owned).collect::<Vec<_>>()));
                                    listed
                                }) {
                                Ok(files) => {
                                    if files.iter().any(|f| f.contains("/legacy_dry_dimensions/")) {
                                        match crate::source::forge::common::dimensions::dry::write(output_root, &target_package) {
                                            Ok(java) => generated_java_files.extend(java),
                                            Err(error) => warnings.push(format!("Could not write the dry-dimension drain: {error:#}")),
                                        }
                                    }
                                    if files.iter().any(|f| f.contains("/legacy_flat_trees/")) {
                                        match crate::source::forge::common::dimensions::flat_trees::write(output_root, &target_package, &target_mod_id) {
                                            Ok(java) => generated_java_files.extend(java),
                                            Err(error) => warnings.push(format!("Could not write the flat-dimension tree placer: {error:#}")),
                                        }
                                    }
                                    generated_resource_files.extend(files)
                                }
                                Err(error) => warnings.push(format!("Could not write dimension trees and flowers: {error:#}")),
                            }
                        }
                        Err(error) => warnings.push(format!("Could not write flat legacy dimensions: {error:#}")),
                    }
                }
            }
            if orespawn_adapter_active {
crate::timing::lap("w_chaos");
match crate::mods::orespawn::worldgen::chaos_dimension::write(output_root, &target_package, &target_mod_id, &graph.java_files) {
                Ok(0) => {}
                Ok(_) => warnings.push("Chaos dimension: terrain now uses a port of the original Nether-style noise generator.".to_owned()),
                Err(error) => warnings.push(format!("Could not port the Chaos terrain: {error:#}")),
            }
            }
            if orespawn_adapter_active {
crate::timing::lap("w_ore_generation");
match crate::mods::orespawn::worldgen::ore_generation::write(output_root, &target_package, &target_mod_id, &graph.java_files) {
                Ok((0, 0)) => {}
                Ok((written, _)) => warnings.push(format!("Ore generation: {written} OreSpawn ore veins rebuilt as overworld, nether and custom-dimension features.")),
                Err(error) => warnings.push(format!("Could not convert ore generation: {error:#}")),
            }
            }
            for dim in &dimensions {
                if let Some(plan) = active_mirror_plans.iter().find(|plan| plan.dimension_slug == dim.slug) {
                    warnings.push(format!(
                        "Dimension '{}' recovered a chunk-load mirror handler from {}. New chunks copy the matching Overworld terrain and remap its blocks, including the original deep ore bands.",
                        dim.slug, plan.handler_class
                    ));
                } else if let Some(plan) = active_cartographer_plans.iter().find(|plan| {
                    dim.chunk_generator.as_deref().is_some_and(|class_name| {
                        class_name.eq_ignore_ascii_case(&plan.generator_class)
                    })
                }) {
                    warnings.push(format!(
                        "Dimension '{}' recovered Cartographer Realm's per-chunk room algorithm from {}: {} connector, {} cross, {} game, {} portal, and {} gate/teleport variants; {} paired stair and {} paired two-level room rules. Dynamic top/bottom template placement and chunk-boundary clipping were emitted.",
                        dim.slug, plan.generator_class, plan.connector_rooms.len(),
                        plan.cross_rooms.len(), plan.game_rooms.len(), plan.portal_rooms.len(),
                        plan.gate_rooms.len() + plan.tele_rooms.len(), plan.stairs.len(), plan.two_level.len()
                    ));
                } else if let Some(plan) = active_random_template_plans.iter().find(|plan| {
                    dim.chunk_generator.as_deref().is_some_and(|class_name| {
                        class_name.eq_ignore_ascii_case(&plan.generator_class)
                    })
                }) {
                    let redlight = plan.placements.iter().filter(|placement| {
                        placement.templates.first().is_some_and(|template| template.contains("redlight"))
                    }).count();
                    let hunters = plan.placements.iter().filter(|placement| {
                        placement.templates.first().is_some_and(|template| template.contains("hunters"))
                    }).count();
                    warnings.push(format!(
                        "Dimension '{}' recovered {} seed-selected Redlight and {} seed-selected Hunters arena placements from {}. Original template pools, map anchors, and rotations were emitted.",
                        dim.slug, redlight, hunters, plan.generator_class
                    ));
                } else if let Some(plan) = active_grid_plans.iter().find(|plan| {
                    dim.chunk_generator.as_deref().is_some_and(|class_name| {
                        class_name.eq_ignore_ascii_case(&plan.generator_class)
                    })
                }) {
                    warnings.push(format!(
                        "Dimension '{}' recovered a void grid generator from {}: {} piece-code mappings, CSV '{}', {} paired/random placement alternatives. Native template placement and empty terrain were generated.",
                        dim.slug, plan.generator_class, plan.pieces.len(),
                        plan.grid_resource,
                        plan.pieces.values().map(|piece| piece.alternatives.len()).sum::<usize>(),
                    ));
                } else if let Some(plan) = active_noise_plans.iter().find(|plan| {
                    dim.chunk_generator.as_deref().is_some_and(|class_name| {
                        class_name.eq_ignore_ascii_case(&plan.generator_class)
                    })
                }) {
                    let boundary = if plan.threshold_block_x == i32::MAX {
                        "none".to_owned()
                    } else {
                        format!("block X={}", plan.threshold_block_x)
                    };
                    warnings.push(format!(
                        "Dimension '{}' recovered a source-backed octave-noise terrain profile from {}: base Y {}, height amplitude +/-{}, noise scale {}, biome boundary {}. Native seed-based terrain, biome selection, and recovered biome decoration were emitted; source-backed custom cave carving was emitted where the companion MapGenCaves override could be recovered.",
                        dim.slug, plan.generator_class, plan.base_height, plan.height_amplitude,
                        plan.noise_scale, boundary
                    ));
                } else if dim.void_terrain && !dim.fixed_placements.is_empty() {
                    warnings.push(format!(
                        "Dimension '{}' recovered {} fixed legacy template placements from {}. The custom void chunk generator and chunk-clipped structure placement codec were emitted.",
                        dim.slug, dim.fixed_placements.len(),
                        dim.chunk_generator.as_deref().unwrap_or("unknown generator")
                    ));
                } else if dim.void_terrain {
                    warnings.push(format!(
                        "Dimension '{}' recovered an empty/void terrain generator from {} with biome provider {}. No fixed structure placements were declared by its population method.",
                        dim.slug, dim.chunk_generator.as_deref().unwrap_or("unknown generator"),
                        dim.biome_provider.as_deref().unwrap_or("unknown provider")
                    ));
                } else {
                    warnings.push(format!(
                        "Dimension '{}' (from {}) was emitted as data-driven JSON using a vanilla noise generator; its {} terrain generator and {} biome provider were not translated. No supported source-backed or bytecode-backed custom generator profile was recovered.",
                        dim.slug, dim.provider_class,
                        dim.chunk_generator.as_deref().unwrap_or("custom"),
                        dim.biome_provider.as_deref().unwrap_or("custom"),
                    ));
                }
            }
        }
    }
    Err(error) => warnings.push(format!("Could not scan compiled dimensions: {error:#}")),
}
}
