//! Target-specific content discovery and source recovery stage.
//!
//! This stage combines normalized item/tool/block/armor records with associated
//! GUI, block-entity, machine-recipe, and health-overlay plans. Java generation
//! remains in the dedicated target emitter modules.

use super::*;

fn merge_compiled_block_properties(
    block: &mut BlockRecord,
    compiled: &Map<String, Value>,
    source_mod_id: &str,
    target_mod_id: &str,
) {
    // Source-derived values remain authoritative. Fill only missing fields from
    // bytecode so constructor/setter recovery survives into the native block
    // tags, properties and loot table writers.
    for key in [
        "hardness",
        "resistance",
        "light_level",
        "light_opacity",
        "friction",
        "shape_box",
        "destroy_tool",
        "harvest_level",
        "requires_correct_tool",
        "random_ticks",
        "step_sound",
        "unbreakable",
        "drop_amount",
    ] {
        if !block.properties.contains_key(key) {
            if let Some(value) = compiled.get(key) {
                block.properties.insert(key.to_owned(), value.clone());
            }
        }
    }

    if !block.properties.contains_key("custom_drop_resource")
        && !block.properties.get("custom_drop_empty").and_then(Value::as_bool).unwrap_or(false)
    {
        if let Some(drop) = compiled.get("custom_drop").and_then(Value::as_str) {
            let resource = if let Some((namespace, path)) = drop.split_once(':') {
                let namespace = if namespace.eq_ignore_ascii_case(source_mod_id) {
                    target_mod_id
                } else {
                    namespace
                };
                format!("{namespace}:{path}")
            } else {
                format!("{target_mod_id}:{}", drop.rsplit(':').next().unwrap_or(drop))
            };
            block.properties.insert("custom_drop_resource".to_owned(), json!(resource));
        }
    }
}

fn append_compiled_harvest_properties(source: &mut BlockSource, fragment: &str) {
    let has_literal_harvest = crate::parsing::regex_cache::cached_regex(
        r#"(?is)\bsetHarvestLevel\s*\(\s*["'](?:pickaxe|axe|shovel|hoe)["']\s*,\s*\d+|\.harvestLevel\s*\(\s*\d+"#
    ).expect("static compiled harvest literal regex").is_match(&source.source_text);
    let has_correct_tool = source.source_text.contains("requiresCorrectToolForDrops")
        || source.source_text.contains("setHarvestLevel")
        || source.source_text.contains("needs_stone_tool")
        || source.source_text.contains("needs_iron_tool")
        || source.source_text.contains("needs_diamond_tool")
        || source.source_text.contains("MINEABLE_WITH_");
    let mut recovered = Vec::new();
    for line in fragment.lines() {
        let line = line.trim();
        if (line.contains("setHarvestLevel(") || line.contains(".harvestLevel("))
            && !has_literal_harvest
        {
            recovered.push(line);
        } else if line.contains(".requiresCorrectToolForDrops()") && !has_correct_tool {
            recovered.push(line);
        }
    }
    if !recovered.is_empty() {
        source.source_text.push_str("\n/* Recovered mining requirements from compiled block registration. */\n");
        source.source_text.push_str(&recovered.join("\n"));
        source.source_text.push('\n');
    }
}

pub(super) struct PortContentStage {
    pub(super) tool_records: Vec<ToolRecord>,
    pub(super) item_records: Vec<ItemRecord>,
    pub(super) block_records: Vec<BlockRecord>,
    pub(super) native_guis: Vec<NativeGuiPlan>,
    pub(super) native_block_entities: Vec<NativeBlockEntityPlan>,
    pub(super) native_machine_recipes: Vec<NativeMachineRecipePlan>,
    pub(super) native_armors: Vec<ArmorSetRecord>,
    pub(super) native_armor_models: Vec<NativeArmorModelSource>,
    pub(super) native_health_overlay: Option<NativeHealthOverlayPlan>,
    pub(super) health_overlay_texture: Option<String>,
    pub(super) native_fluids: Vec<NativeFluidSource>,
    pub(super) resource_files_copied: usize,
}

pub(super) fn discover_target_content(
    roots: &[PathBuf],
    prepared: &PreparedSources,
    graph: &crate::discovery::mod_graph::ModGraph,
    equipment: &[EquipmentSource],
    block_sources: &[BlockSource],
    armor_sources: &[ArmorSetSource],
    native_registry_fields: &BTreeMap<String, BTreeSet<String>>,
    source_mod_id: &str,
    target_mod_id: &str,
    target_package: &str,
    source_version: &SourceVersionDetection,
    output_root: &Path,
    resources_root: &Path,
    resource_fallbacks: Vec<BlockSource>,
    mut native_fluids: Vec<NativeFluidSource>,
    mut resource_files_copied: usize,
    mut warnings: &mut Vec<String>,
) -> Result<PortContentStage> {
        let compiled_registry = crate::discovery::compiled_registry::scan_compiled_registrations(roots);
        let language_lore = LegacyLanguageLoreIndex::load(roots, source_mod_id);
        let mut tool_materials = compiled_tool_materials(roots)?;
        tool_materials.extend(source_tool_materials(roots, source_mod_id));
        let mut tool_records = collect_native_tools(
            &equipment, &tool_materials, &language_lore, &mut warnings
        );
        for tool in &mut tool_records {
            tool.source_path = prepared.display_source_path(&tool.source_path);
        }
        let mut item_records = collect_items(
            &equipment, &armor_sources, &language_lore, &mut warnings, &source_version.api_release
        );
        let mut all_block_sources = block_sources.to_vec();
        let registered_block_ids: BTreeSet<String> = all_block_sources.iter()
            .map(|source| normalized_block_id(&source.registry_name))
            .collect();
        all_block_sources.extend(resource_fallbacks.into_iter().filter(|source| {
            !registered_block_ids.contains(&normalized_block_id(&source.registry_name))
        }));
        // Registration chains such as `new BlockX(id).setLightLevel(1.0F).setBlockName("x")` carry per-instance light the
        // block class itself never states; fold just that into the source text before properties are read.
        if let Ok(index) = &compiled_registry {
            let fragments = crate::source::forge::common::blocks::compiled_properties::scan_block_instance_fragments(&index);
            let unloc: BTreeMap<String, &String> = index.registry_unlocalized.iter()
                .map(|(registry, text)| (normalized_block_id(registry), text)).collect();
            for source in &mut all_block_sources {
                let id = normalized_block_id(&source.registry_name);
                let key = unloc.get(&id).map(|text| text.rsplit(':').next().unwrap_or(text).to_ascii_lowercase()).unwrap_or_else(|| id.clone());
                let Some(fragment) = fragments.get(&key) else { continue };

                // Mining requirements are per registered block instance in many
                // 1.12.2 mods. Preserve them even when the shared block class has
                // no literal setHarvestLevel call of its own.
                append_compiled_harvest_properties(source, fragment);

                if !source.source_text.contains("lightLevel")
                    && !source.source_text.contains("setLightLevel")
                    && !source.source_text.contains("func_149715_a")
                {
                    if let Some(light) = fragment.lines().find(|line| line.contains(".lightLevel(")) {
                        source.source_text.push_str(&format!("\n{light}\n"));
                    }
                }
            }
        }
        let mut block_records = collect_blocks(
            &all_block_sources,
            &mut warnings,
            &native_registry_fields,
            &source_mod_id,
            target_mod_id,
        );
        if let Ok(index) = &compiled_registry {
            for block in &mut block_records {
                let compiled = crate::source::forge::common::blocks::compiled_properties::extract_block_properties(
                    &index, &block.class_name
                );
                merge_compiled_block_properties(block, &compiled, &source_mod_id, target_mod_id);
            }
        }
        // Legacy icons are built as "<modid>:" + unlocalizedName, so the per-registration
        // unlocalized name identifies the sprite for blocks and items alike.
        if let Ok(index) = &compiled_registry {
            let unloc: BTreeMap<String, &String> = index.registry_unlocalized.iter()
                .map(|(registry, text)| (registry.to_ascii_lowercase(), text)).collect();
            let display: BTreeMap<String, &String> = index.registry_display_names.iter()
                .map(|(registry, text)| (registry.to_ascii_lowercase(), text)).collect();
            for block in &mut block_records {
                if let Some(text) = display.get(&block.id.to_ascii_lowercase()) {
                    block.source_text.push_str(&format!("\n// @name:{}\n", text.replace('\n', " ")));
                }
                if !block.source_text.contains("// @icon:") {
                    if let Some(text) = unloc.get(&block.id.to_ascii_lowercase()) {
                        block.source_text.push_str(&format!("\n// @icon:{text}\n"));
                    }
                }
            }
            for tool in &mut tool_records {
                if let Some(text) = display.get(&tool.id.to_ascii_lowercase()) {
                    tool.source_text.push_str(&format!("\n// @name:{}\n", text.replace('\n', " ")));
                }
                if !tool.source_text.contains("// @icon:") {
                    if let Some(text) = unloc.get(&tool.id.to_ascii_lowercase()) {
                        tool.source_text.push_str(&format!("\n// @icon:{text}\n"));
                    }
                }
            }
            for item in &mut item_records {
                if let Some(text) = display.get(&item.id.to_ascii_lowercase()) {
                    item.source_text.push_str(&format!("\n// @name:{}\n", text.replace('\n', " ")));
                }
                if !item.source_text.contains("// @icon:") {
                    if let Some(text) = unloc.get(&item.id.to_ascii_lowercase()) {
                        item.source_text.push_str(&format!("\n// @icon:{text}\n"));
                    }
                }
            }
        }
        for block in &mut block_records {
            if let Some(shape) = crate::targets::mcreator::blocks::model_bridge::source_blockstate_native_shape(
                roots, &source_mod_id, &block.id
            ) {
                if block.shape != shape {
                    block.warnings.push(format!(
                        "Recovered the '{}' native blockstate family from source blockstate/model JSON; generated the matching NeoForge block class.",
                        shape
                    ));
                    block.shape = shape.to_owned();
                }
            } else if let Some((property, minimum, maximum)) =
                crate::targets::mcreator::blocks::model_bridge::source_blockstate_integer_property(
                    roots, &source_mod_id, &block.id
                )
            {
                block.shape = "integer_property".to_owned();
                block.properties.insert("native_state_property".to_owned(), json!(property));
                block.properties.insert("native_state_min".to_owned(), json!(minimum));
                block.properties.insert("native_state_max".to_owned(), json!(maximum));
                block.warnings.push(format!(
                    "Recovered integer blockstate property '{}={minimum}..{maximum}' from source blockstate JSON; generated a matching IntegerProperty.",
                    property
                ));
            }
        }
        for item in &mut item_records {
            item.source_path = prepared.display_source_path(&item.source_path);
        }
        for block in &mut block_records {
            block.source_path = prepared.display_source_path(&block.source_path);
        }
        deduplicate_items(&mut item_records, &mut warnings);
        deduplicate_blocks(&mut block_records, &mut warnings);
        let converted_fluid_block_ids: BTreeSet<String> = native_fluids.iter()
            .map(|fluid| fluid.block_registry_name.clone()).collect();
        block_records.retain(|block| !converted_fluid_block_ids.contains(&block.id));
        for block in &mut block_records {
            if let Some(render_info) = crate::targets::mcreator::blocks::model_bridge::source_block_model_render_info(
                roots, &source_mod_id, &block.id
            ) {
                block.properties.insert("model_render_type".to_owned(), json!(render_info.render_type));
                if render_info.no_occlusion {
                    block.properties.insert("no_occlusion".to_owned(), json!(true));
                }
                if render_info.no_collision {
                    block.properties.insert("no_collision".to_owned(), json!(true));
                }
            }
        }
        // The legacy Java block layer controls the real chunk render pass;
        // it takes precedence over model-only heuristics (notably CUTOUT_MIPPED
        // versus TRANSLUCENT for full transparent blocks).
        for block in &mut block_records {
            if let Some(source) = all_block_sources.iter().find(|source| source.class_name == block.class_name) {
                if let Some((kind, no_occlusion)) = crate::source::forge::common::blocks::render_layer::source_render_type(&source.source_text) {
                    block.properties.insert("model_render_type".to_owned(), json!(kind));
                    block.properties.insert("legacy_render_type".to_owned(), json!(kind));
                    if no_occlusion { block.properties.insert("no_occlusion".to_owned(), json!(true)); }
                }
            }
        }
        for block in &mut block_records {
            if let Some(source) = all_block_sources.iter().find(|source| source.class_name == block.class_name) {
                if crate::source::forge::common::blocks::render_layer::source_culls_same_neighbor(&source.source_text) {
                    block.properties.insert("cull_same_neighbor".to_owned(), json!(true));
                }
            }
        }
        // The blockstate selects the model used in-world. Copy each source
        // blockstate and its model/parent chain into the actual NeoForge output.
        for block in &block_records {
            match crate::targets::mcreator::blocks::model_bridge::copy_source_block_model_resources(
                roots, &source_mod_id, &target_mod_id, &block.id, output_root
            ) {
                Ok(copied) => resource_files_copied += copied.len(),
                Err(error) => warnings.push(format!(
                    "Could not import placed-block model resources for '{}': {error:#}",
                    block.id
                )),
            }
        }
        // Modernize ore sprites only after source models/textures have been copied.
        // All import formats converge here, so compiled jars, decompiled trees, and
        // source projects receive identical generic treatment.
        let namespace_assets_root = resources_root.join("assets").join(target_mod_id);
        // Only ores that replace stone in the overworld are modernized and get a deepslate counterpart. Where the mod's
        // world generation is known, ores that only appear elsewhere (the Nether, say) are skipped.
        let overworld_ores = crate::mods::orespawn::worldgen::ore_generation::overworld_ore_block_ids(&graph.java_files, target_mod_id);
        let texture_index = TextureIndex::build(&namespace_assets_root.join("textures"));
        let resolve_base_texture = |block: &BlockRecord| -> Option<String> {
            find_block_texture_from_blockstate(
                &texture_index, target_mod_id, &namespace_assets_root, &block.id
            ).or_else(|| {
                find_icon_hint_preferring(
                    &texture_index, target_mod_id, &block.source_text, "block/"
                )
            }).or_else(|| {
                find_item_sprite_reference_for_source_indexed(
                    &texture_index, target_mod_id, &block.source_path, &block.source_text, true
                )
            }).or_else(|| {
                find_texture_reference_for_source_indexed(
                    &texture_index,
                    target_mod_id,
                    &block.source_path,
                    &block.source_text,
                    true,
                )
            }).or_else(|| {
                find_texture_reference_indexed(
                    &texture_index, target_mod_id, &block.id, &block.class_name
                )
            })
        };
        let replaces_stone = |block: &BlockRecord| -> bool {
            overworld_ores.as_ref().map_or(true, |set| set.contains(&block.id.to_ascii_lowercase()))
        };
        let mut skip_stems = BTreeSet::<String>::new();
        for block in block_records.iter().filter(|block| block.shape == "cube" && !replaces_stone(block)) {
            if let Some(texture) = resolve_base_texture(block) {
                if let Some(stem) = Path::new(texture.as_str()).file_stem().and_then(|name| name.to_str()) {
                    skip_stems.insert(stem.to_ascii_lowercase());
                }
            }
        }
        let ore_texture_report =
            crate::conversion::ore_modernization::modernize_texture_tree_skipping(&namespace_assets_root, &skip_stems)?;
        resource_files_copied += ore_texture_report.modernized.len()
            + ore_texture_report.deepslate_variants.len();
        warnings.extend(ore_texture_report.warnings.iter().cloned());
        if !ore_texture_report.modernized.is_empty() {
            warnings.push(format!(
                "Modernized {} legacy ore texture(s) using ModPort's bundled host-rock textures.",
                ore_texture_report.modernized.len()
            ));
        }

        // Every stone-hosted cube ore with a matching bundled deepslate sprite
        // receives a registered counterpart. Nether and End ores do not.
        let mut occupied_block_ids: BTreeSet<String> =
            block_records.iter().map(|block| block.id.to_ascii_lowercase()).collect();
        let mut deepslate_blocks = Vec::<BlockRecord>::new();
        let mut recognized_ore_block_ids = BTreeSet::<String>::new();
        let mut deepslate_ore_block_ids = BTreeSet::<String>::new();
        let mut generated_deepslate_resources = 0usize;
        for block in &block_records {
            if block.shape != "cube" {
                continue;
            }
            let Some(base_texture) = resolve_base_texture(block) else {
                continue;
            };
            let texture_path = base_texture.split_once(':').map(|(_, path)| path)
                .unwrap_or(base_texture.as_str()).trim_start_matches("textures/");
            let lower_texture_path = texture_path.to_ascii_lowercase();
            if !(lower_texture_path.starts_with("block/")
                || lower_texture_path.starts_with("blocks/")) {
                continue;
            }
            let texture_name = Path::new(texture_path)
                .file_stem()
                .and_then(|name| name.to_str())
                .unwrap_or("");
            if crate::conversion::ore_modernization::classify_ore_texture_name(texture_name).is_some() {
                recognized_ore_block_ids.insert(block.id.clone());
            }
            if !replaces_stone(block) {
                continue;
            }
            let Some(deepslate_texture) =
                crate::conversion::ore_modernization::find_deepslate_texture_for_reference(
                    &namespace_assets_root, &base_texture
                )
            else {
                continue;
            };
            deepslate_ore_block_ids.insert(block.id.clone());
            let deepslate_id = format!("{}_deepslate", block.id);
            if !occupied_block_ids.insert(deepslate_id.to_ascii_lowercase()) {
                continue;
            }
            let resources = crate::conversion::ore_modernization::write_deepslate_block_resources(
                &namespace_assets_root, target_mod_id, &deepslate_id, &deepslate_texture
            )?;
            generated_deepslate_resources += resources.len();
            let mut deepslate_properties = block.properties.clone();
            deepslate_properties.insert("legacy_ore_texture".to_owned(), json!(true));
            deepslate_properties.insert("generated_deepslate_ore".to_owned(), json!(true));
            deepslate_blocks.push(BlockRecord {
                id: deepslate_id,
                class_name: format!("{}Deepslate", block.class_name),
                source_path: block.source_path.clone(),
                properties: deepslate_properties,
                plant_like: false,
                shape: "cube".to_owned(),
                source_text: block.source_text.clone(),
                warnings: vec![format!(
                    "Generated a deepslate counterpart for '{}'; it reuses the original ore's drops and block properties.",
                    block.id
                )],
            });
        }
        for block in &mut block_records {
            if recognized_ore_block_ids.contains(&block.id) {
                block.properties.insert("legacy_ore_texture".to_owned(), json!(true));
            }
            if deepslate_ore_block_ids.contains(&block.id) {
                block.properties.insert("has_deepslate_ore_variant".to_owned(), json!(true));
            }
        }
        if !deepslate_blocks.is_empty() {
            warnings.push(format!(
                "Generated {} deepslate ore block counterpart(s) with copied drop/protection properties.",
                deepslate_blocks.len()
            ));
            resource_files_copied += generated_deepslate_resources;
            block_records.extend(deepslate_blocks);
        }
        let block_entity_bindings: Vec<(String, String)> = block_records.iter()
            .map(|block| (block.id.clone(), block.class_name.clone())).collect();
        let mut native_guis = discover_block_guis(roots, &block_entity_bindings)?;
        let item_gui_bindings: Vec<(String, String)> = item_records.iter()
            .map(|item| (item.id.clone(), item.class_name.clone())).collect();
        native_guis.extend(crate::conversion::blocks::gui::discover_item_guis(roots, &item_gui_bindings)?);
        if let Ok(index) = &compiled_registry {
            for block in &mut block_records {
                // Blocks recovered only from a blockstate carry no class; the bytecode registrations still name it.
                let class = index.registries.iter()
                    .find(|(_, names)| names.iter().any(|name| name.rsplit(':').next() == Some(block.id.rsplit(':').next().unwrap_or(&block.id))))
                    .map(|(class, _)| class.as_str())
                    .filter(|_| block.class_name == "ResourceBlockstateFallback")
                    .unwrap_or(block.class_name.as_str());
                if crate::source::forge::common::blocks::render_layer::compiled_culls_same_neighbor(&index, class) {
                    block.properties.insert("cull_same_neighbor".to_owned(), json!(true));
                }
            }
            for block in &mut block_records {
                if block.properties.contains_key("model_render_type") { continue; }
                if let Some((kind, no_occlusion)) = crate::source::forge::common::blocks::render_layer::render_type(&index, &block.class_name) {
                    block.properties.insert("model_render_type".to_owned(), json!(kind));
                    block.properties.insert("legacy_render_type".to_owned(), json!(kind));
                    if no_occlusion { block.properties.insert("no_occlusion".to_owned(), json!(true)); }
                }
            }
        }
        if let Ok(index) = &compiled_registry {
            let compiled_guis = crate::conversion::blocks::gui::discover_compiled_block_guis(&index, &block_entity_bindings);
            let compiled_item_guis = crate::conversion::blocks::gui::discover_compiled_item_guis(&index, &item_gui_bindings);
            for gui in compiled_guis.into_iter().chain(compiled_item_guis) {
                if !native_guis.iter().any(|existing| existing.key == gui.key) {
                    native_guis.push(gui);
                }
            }
        }
        native_guis.sort_by(|left, right| {
            left.associated_blocks.cmp(&right.associated_blocks)
                .then(left.associated_items.cmp(&right.associated_items))
                .then(left.source_gui_id.cmp(&right.source_gui_id))
                .then(left.key.cmp(&right.key))
        });
        warnings.extend(native_guis.iter().flat_map(|gui| gui.warnings.iter().cloned()));
        let block_entity_sources = discover_block_entities(roots, &block_entity_bindings)?;
        warnings.extend(block_entity_sources.iter().flat_map(|record| record.warnings.iter().cloned()));
        let mut native_block_entities: Vec<NativeBlockEntityPlan> = block_entity_sources.iter()
            .map(|record| NativeBlockEntityPlan {
                registry_name: record.registry_name.clone(),
                source_class: record.source_class.clone(),
                source_path: prepared.display_source_path(&record.source_path),
                associated_blocks: record.associated_blocks.clone(),
                state_fields: record.state_fields.clone(),
                integer_grid_sync: None,
                generated_class: generated_block_entity_class(&record.source_class),
                generated_as: if record.associated_blocks.is_empty() {
                    "inventoried only; no matching block registration".to_owned()
                } else {
                    "native BlockEntity + EntityBlock + BlockEntityType registration placeholder".to_owned()
                },
                gui: None,
                warnings: record.warnings.clone(),
            }).collect();
    
        for gui in &native_guis {
            for block_id in &gui.associated_blocks {
                if let Some(block_entity) = native_block_entities.iter_mut()
                    .find(|entity| entity.associated_blocks.iter().any(|id| id == block_id)) {
                    if block_entity.gui.is_none() {
                        block_entity.gui = Some(gui.clone());
                        block_entity.generated_as = "native MenuProvider block entity with recovered GUI texture/slot layout".to_owned();
                    } else {
                        warnings.push(format!("Block '{}' has more than one GUI binding; only the first is attached to its generated block entity.", block_id));
                    }
                } else {
                    native_block_entities.push(NativeBlockEntityPlan {
                        registry_name: format!("{block_id}_container"),
                        source_class: "GeneratedGuiBlockEntity".to_owned(),
                        source_path: gui.source_path.clone(),
                        associated_blocks: vec![block_id.clone()],
                        state_fields: Vec::new(),
                        integer_grid_sync: None,
                        generated_class: generated_gui_block_entity_class(block_id),
                        generated_as: "synthetic MenuProvider block entity backing a recovered legacy GUI".to_owned(),
                        gui: Some(gui.clone()),
                        warnings: vec![
                            "A synthetic inventory was created to make the recovered GUI openable. Original machine fields, recipes, NBT and ticking behavior remain unported.".to_owned()
                        ],
                    });
                }
            }
        }
    
        let item_registry_ids: Vec<String> = item_records.iter().map(|item| item.id.clone()).collect();
        for entity in &mut native_block_entities {
            if let Some(gui) = entity.gui.as_ref() {
                entity.integer_grid_sync = crate::conversion::blocks::gui::discover_gui_integer_grid_sync(
                    roots, &entity.source_class, &gui.source_screen_class, &gui.source_menu_class,
                    &item_registry_ids,
                );
                if let Some(sync) = entity.integer_grid_sync.as_ref() {
                    entity.warnings.push(format!(
                        "Recovered {}x{} integer-grid GUI state with {} synchronized fields; menu clicks now route through the standard serverbound menu action and data-slot sync.",
                        sync.board_rows, sync.board_columns, sync.data_count
                    ));
                }
            }
        }

        let machine_entity_bindings: Vec<(String, Vec<String>)> = native_block_entities.iter()
            .map(|entity| (entity.source_class.clone(), entity.associated_blocks.clone())).collect();
        let mut native_machine_recipes = discover_native_machine_recipes(
            roots, &source_mod_id, &target_mod_id, &machine_entity_bindings, &native_guis
        )?;
        match &compiled_registry {
            Ok(compiled_index) => {
                let compiled_recipes = discover_compiled_native_machine_recipes(
                    compiled_index, &target_mod_id, &machine_entity_bindings, &native_guis
                );
                let mut seen: std::collections::BTreeSet<(String, String, String)> =
                    native_machine_recipes.iter().map(|recipe| (
                        recipe.source_recipe_class.clone(), recipe.machine_id.clone(), recipe.recipe_id.clone()
                    )).collect();
                let mut added = 0usize;
                for recipe in compiled_recipes {
                    let key = (
                        recipe.source_recipe_class.clone(), recipe.machine_id.clone(), recipe.recipe_id.clone()
                    );
                    if seen.insert(key) {
                        native_machine_recipes.push(recipe);
                        added += 1;
                    }
                }
                if added > 0 {
                    warnings.push(format!(
                        "Recovered {added} compiled-only legacy machine recipe declaration(s) from bytecode."
                    ));
                }
            }
            Err(error) => warnings.push(format!(
                "Compiled machine recipe discovery could not index class files: {error:#}"
            )),
        }
        native_machine_recipes.sort_by(|left, right| {
            (&left.machine_id, &left.recipe_id).cmp(&(&right.machine_id, &right.recipe_id))
        });
        for recipe in &native_machine_recipes {
            warnings.extend(recipe.warnings.iter().cloned());
        }
        if !native_machine_recipes.is_empty() {
            let runtime_count = native_machine_recipes.iter().filter(|recipe| recipe.runtime_supported).count();
            warnings.push(format!(
                "Recovered {} legacy custom-machine recipe declaration(s); {} are wired to the generated machine inventory processor, while the rest need source-specific GUI or processing adapters.",
                native_machine_recipes.len(), runtime_count
            ));
        }
    
        let mut armor_stats = compiled_armor_stats(roots)?;
        armor_stats.extend(source_armor_stats(roots));
        let native_armors = collect_native_armors(
            &armor_sources,
            &equipment,
            &language_lore,
            &armor_stats,
            &item_records,
            &resources_root,
            &target_mod_id,
        )?;
        let mut occupied_item_ids: BTreeSet<String> = item_records.iter().map(|item| item.id.clone()).collect();
        occupied_item_ids.extend(tool_records.iter().map(|tool| tool.id.clone()));
        occupied_item_ids.extend(native_armors.iter().flat_map(|armor| armor.pieces.iter().map(|piece| piece.id.clone())));
        for fluid in &mut native_fluids {
            let base = format!("{}_bucket", fluid.registry_name);
            let mut candidate = base.clone();
            let mut suffix = 2usize;
            while occupied_item_ids.contains(&candidate) {
                candidate = format!("{base}_{suffix}");
                suffix += 1;
            }
            fluid.bucket_registry_name = candidate.clone();
            occupied_item_ids.insert(candidate);
        }
        let native_armor_models = collect_native_armor_models(
            &native_armors, &target_mod_id, target_package, &mut warnings
        );
        let mut native_health_overlay = crate::conversion::combat::health_overlay::discover_health_overlay(roots)
            .or_else(|| crate::conversion::combat::health_overlay::discover_compiled_health_overlay(&graph.class_files, roots))
            .map(|mut plan| {
                plan.source_path = prepared.display_source_path(&plan.source_path);
                plan
            });
        let mut health_overlay_texture = None;
        if let Some(overlay) = native_health_overlay.as_mut() {
            match crate::targets::neoforge::v1_21_1::runtime::health_overlay::copy_health_overlay_texture(roots, &resources_root, &target_mod_id, overlay) {
                Ok(Some(path)) => health_overlay_texture = Some(path),
                Ok(None) => {
                    overlay.texture_path = None;
                    overlay.digit_start_u = None;
                    overlay.decimal_u = None;
                    overlay.separator_u = None;
                    overlay.compact_suffix_u = None;
                    warnings.push(format!(
                        "Recovered the current/max-health HUD from '{}', but its atlas texture could not be located; emitted the readable font-based counter fallback.",
                        overlay.source_class
                    ));
                }
                Err(error) => {
                    overlay.texture_path = None;
                    overlay.digit_start_u = None;
                    overlay.decimal_u = None;
                    overlay.separator_u = None;
                    overlay.compact_suffix_u = None;
                    warnings.push(format!("Could not copy the health HUD atlas: {error:#}; emitted the readable font-based counter fallback."));
                }
            }
            warnings.push(format!(
                "Recovered a generic current/max-health HUD from '{}'; it will be emitted as a native NeoForge GUI layer.",
                overlay.source_class
            ));
        }

    for block in block_records.iter_mut() {
        if let Some(source) = block_sources.iter().find(|source| source.class_name == block.class_name) {
            if source.superclass.rsplit(['.', '/']).next() == Some("BlockLeaves") {
                block.properties.insert("leaves".to_owned(), serde_json::Value::Bool(true));
            }
            if let Some(tint) = super::tint_block::classify(&source.source_text, &source.superclass) {
                block.properties.insert("legacy_tint".to_owned(), serde_json::Value::String(tint));
                // BlockGrass subclasses colour only the top; the sides and bottom keep their own texture.
                if source.superclass.rsplit(['.', '/']).next() == Some("BlockGrass") {
                    block.properties.insert("legacy_tint_top_only".to_owned(), serde_json::Value::Bool(true));
                }
            }
        }
    }
    super::cake_block::link_cake_blocks(&mut block_records, &item_records);

    Ok(PortContentStage {
        tool_records,
        item_records,
        block_records,
        native_guis,
        native_block_entities,
        native_machine_recipes,
        native_armors,
        native_armor_models,
        native_health_overlay,
        health_overlay_texture,
        native_fluids,
        resource_files_copied,
    })
}

#[cfg(test)]
mod compiled_harvest_property_tests {
    use super::*;
    use crate::targets::mcreator::elements::block::source_block_properties_with_registry_map;
    use std::collections::BTreeMap;

    #[test]
    fn compiled_registration_restores_pickaxe_tier_when_shared_class_has_dynamic_harvest() {
        let mut source = BlockSource {
            class_name: "BlockStarforgeOre".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "lostinfinity:emberium_ore".to_owned(),
            source_path: "BlockStarforgeOre.class".to_owned(),
            source_text: r#"
                public BlockStarforgeOre() {
                    setHarvestLevel(toolType, harvestLevel);
                }
            "#.to_owned(),
        };
        let fragment = r#"
            setHarvestLevel("pickaxe", 3);
            .requiresCorrectToolForDrops();
        "#;

        append_compiled_harvest_properties(&mut source, fragment);
        let properties = source_block_properties_with_registry_map(&source, &BTreeMap::new());

        assert_eq!(properties["destroy_tool"], "Pickaxe");
        assert_eq!(properties["harvest_level"], 3);
        assert_eq!(properties["requires_correct_tool"], true);
    }

    #[test]
    fn inherited_compiled_self_drop_quantity_survives_without_custom_drop_override() {
        let mut block = BlockRecord {
            id: "ruby_ore".to_owned(),
            class_name: "BlockRubyOre".to_owned(),
            source_path: "BlockRubyOre.class".to_owned(),
            properties: Map::new(),
            plant_like: false,
            shape: "cube".to_owned(),
            source_text: String::new(),
            warnings: Vec::new(),
        };
        let compiled = Map::from_iter([
            ("drop_amount".to_owned(), json!(3)),
        ]);

        merge_compiled_block_properties(&mut block, &compiled, "lostinfinity", "lostinfinity");

        assert_eq!(block.properties["drop_amount"], 3);
        assert!(!block.properties.contains_key("custom_drop_resource"));
    }

    #[test]
    fn compiled_block_harvest_and_physical_properties_are_merged_when_source_is_dynamic() {
        let mut block = BlockRecord {
            id: "emberium_ore".to_owned(),
            class_name: "BlockEmberiumOre".to_owned(),
            source_path: "BlockEmberiumOre.class".to_owned(),
            properties: Map::new(),
            plant_like: false,
            shape: "cube".to_owned(),
            source_text: "setHarvestLevel(toolType, harvestLevel);".to_owned(),
            warnings: Vec::new(),
        };
        let compiled = Map::from_iter([
            ("destroy_tool".to_owned(), json!("Pickaxe")),
            ("harvest_level".to_owned(), json!(3)),
            ("requires_correct_tool".to_owned(), json!(true)),
            ("hardness".to_owned(), json!(5.0)),
            ("resistance".to_owned(), json!(12.0)),
            ("light_level".to_owned(), json!(4)),
            ("light_opacity".to_owned(), json!(0)),
            ("friction".to_owned(), json!(0.6)),
            ("drop_amount".to_owned(), json!(2)),
            ("custom_drop".to_owned(), json!("emberium_gem")),
        ]);

        merge_compiled_block_properties(&mut block, &compiled, "lostinfinity", "lostinfinity");

        assert_eq!(block.properties["destroy_tool"], "Pickaxe");
        assert_eq!(block.properties["harvest_level"], 3);
        assert_eq!(block.properties["requires_correct_tool"], true);
        assert_eq!(block.properties["hardness"], 5.0);
        assert_eq!(block.properties["resistance"], 12.0);
        assert_eq!(block.properties["light_level"], 4);
        assert_eq!(block.properties["drop_amount"], 2);
        assert_eq!(block.properties["custom_drop_resource"], "lostinfinity:emberium_gem");
    }

    #[test]
    fn explicit_source_block_properties_take_precedence_over_compiled_fallbacks() {
        let mut block = BlockRecord {
            id: "ruby_ore".to_owned(),
            class_name: "BlockRubyOre".to_owned(),
            source_path: "BlockRubyOre.java".to_owned(),
            properties: Map::from_iter([
                ("destroy_tool".to_owned(), json!("Axe")),
                ("harvest_level".to_owned(), json!(2)),
                ("requires_correct_tool".to_owned(), json!(false)),
                ("hardness".to_owned(), json!(2.0)),
                ("drop_amount".to_owned(), json!(1)),
                ("custom_drop_resource".to_owned(), json!("lostinfinity:ruby_gem")),
            ]),
            plant_like: false,
            shape: "cube".to_owned(),
            source_text: String::new(),
            warnings: Vec::new(),
        };
        let compiled = Map::from_iter([
            ("destroy_tool".to_owned(), json!("Pickaxe")),
            ("harvest_level".to_owned(), json!(3)),
            ("requires_correct_tool".to_owned(), json!(true)),
            ("hardness".to_owned(), json!(5.0)),
            ("drop_amount".to_owned(), json!(3)),
            ("custom_drop".to_owned(), json!("other:gem")),
        ]);

        merge_compiled_block_properties(&mut block, &compiled, "lostinfinity", "lostinfinity");

        assert_eq!(block.properties["destroy_tool"], "Axe");
        assert_eq!(block.properties["harvest_level"], 2);
        assert_eq!(block.properties["requires_correct_tool"], false);
        assert_eq!(block.properties["hardness"], 2.0);
        assert_eq!(block.properties["drop_amount"], 1);
        assert_eq!(block.properties["custom_drop_resource"], "lostinfinity:ruby_gem");
    }

    #[test]
    fn compiled_drop_quantity_does_not_override_explicit_source_quantity() {
        let mut block = BlockRecord {
            id: "ruby_ore".to_owned(),
            class_name: "BlockRubyOre".to_owned(),
            source_path: "BlockRubyOre.java".to_owned(),
            properties: Map::from_iter([
                ("drop_amount".to_owned(), json!(2)),
                ("custom_drop_resource".to_owned(), json!("lostinfinity:ruby_gem")),
            ]),
            plant_like: false,
            shape: "cube".to_owned(),
            source_text: String::new(),
            warnings: Vec::new(),
        };
        let compiled = Map::from_iter([
            ("drop_amount".to_owned(), json!(3)),
            ("custom_drop".to_owned(), json!("other:gem")),
        ]);

        merge_compiled_block_properties(&mut block, &compiled, "lostinfinity", "lostinfinity");

        assert_eq!(block.properties["drop_amount"], 2);
        assert_eq!(block.properties["custom_drop_resource"], "lostinfinity:ruby_gem");
    }

    #[test]
    fn compiled_harvest_does_not_override_a_resolved_source_tier() {
        let mut source = BlockSource {
            class_name: "BlockRubyOre".to_owned(),
            superclass: "Block".to_owned(),
            registry_name: "demo:ruby_ore".to_owned(),
            source_path: "BlockRubyOre.java".to_owned(),
            source_text: r#"
                public BlockRubyOre() {
                    setHarvestLevel("pickaxe", 2);
                }
            "#.to_owned(),
        };
        append_compiled_harvest_properties(
            &mut source,
            "setHarvestLevel(\"pickaxe\", 3);\n.requiresCorrectToolForDrops();"
        );
        let properties = source_block_properties_with_registry_map(&source, &BTreeMap::new());

        assert_eq!(properties["destroy_tool"], "Pickaxe");
        assert_eq!(properties["harvest_level"], 2);
    }
}
