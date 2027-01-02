//! NeoForge target Java emitters for recovered legacy item and mob behaviors.
//!
//! Source scanners produce the route, interaction, and action plans. This
//! module translates those normalized plans into NeoForge runtime/event Java.

use super::*;

pub(super) fn legacy_action_item_class_name(registry_id: &str) -> String {
    format!("LegacyAction{}", java_type_identifier(registry_id))
}

pub(super) fn java_string_literal(value: &str) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "\"\"".to_owned())
}

pub(super) fn dimension_key_expression(dimension: &str) -> String {
    match dimension {
        "minecraft:overworld" => "Level.OVERWORLD".to_owned(),
        "minecraft:the_nether" => "Level.NETHER".to_owned(),
        "minecraft:the_end" => "Level.END".to_owned(),
        _ => {
            let (namespace, path) = dimension.split_once(':').unwrap_or(("minecraft", dimension));
            format!(
                "ResourceKey.create(Registries.DIMENSION, ResourceLocation.fromNamespaceAndPath({}, {}))",
                java_string_literal(namespace),
                java_string_literal(path)
            )
        }
    }
}

pub(super) fn legacy_route_body(route: &LegacyTeleportRoute) -> String {
    let mut body = String::new();
    if let (Some(dimension), Some(matches)) = (
        route.condition_dimension.as_deref(),
        route.condition_matches_dimension,
    ) {
        body.push_str(&format!(
            "            if (sourceDimension.equals({}) == {}) {{\n",
            java_string_literal(dimension),
            matches
        ));
    } else {
        // Own scope so several unconditional routes can each declare `destination`.
        body.push_str("            {\n");
    }
    let indent = "                ";
    if route.requires_not_sneaking {
        body.push_str("            if (serverPlayer.isCrouching()) return InteractionResultHolder.pass(stack);\n");
    }
    let key = dimension_key_expression(&route.destination_dimension);
    body.push_str(&format!(
        "{indent}ServerLevel destination = serverPlayer.serverLevel().getServer().getLevel({key});\n{indent}if (destination != null) {{\n"
    ));
    let inner = format!("{indent}    ");
    let (x, y, z) = if route.preserve_source_position {
        ("serverPlayer.getX()".to_owned(), "serverPlayer.getY()".to_owned(), "serverPlayer.getZ()".to_owned())
    } else if let Some([x, y, z]) = route.destination_position {
        (format!("{x}.0D"), format!("{y}.0D"), format!("{z}.0D"))
    } else if route.destination_dimension == "minecraft:overworld" {
        ("serverPlayer.getX()".to_owned(), "serverPlayer.getY()".to_owned(), "serverPlayer.getZ()".to_owned())
    } else {
        body.push_str(&format!(
            "{inner}BlockPos spawn = destination.getSharedSpawnPos();\n"
        ));
        ("spawn.getX() + 0.5D".to_owned(), "spawn.getY()".to_owned(), "spawn.getZ() + 0.5D".to_owned())
    };
    body.push_str(&format!(
        "{inner}serverPlayer.teleportTo(destination, {x}, {y}, {z}, Set.of(), serverPlayer.getYRot(), serverPlayer.getXRot());\n{inner}return InteractionResultHolder.sidedSuccess(stack, level.isClientSide());\n"
    ));
    body.push_str(&format!("{indent}}}\n"));
    body.push_str("            }\n");
    body
}

pub(super) fn generate_legacy_action_item_java(
    package: &str,
    class_name: &str,
    parent_class: &str,
    constructor_parameters: &str,
    super_call: &str,
    lore: &[String],
    routes: &[LegacyTeleportRoute],
    gui: Option<&NativeGuiPlan>,
    mod_id: &str,
) -> String {
    let components: Vec<String> = lore.iter()
        .flat_map(|line| lore_component_expressions(line))
        .collect();
    let mut source = format!(r#"package {package}.item;

import java.util.List;
import java.util.Set;
import net.minecraft.ChatFormatting;
import net.minecraft.core.BlockPos;
import net.minecraft.core.registries.Registries;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.ResourceKey;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.InteractionResultHolder;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.level.Level;
"#);
    if constructor_parameters.contains("Tier") {
        source.push_str("import net.minecraft.world.item.Tier;\n");
    }
    if gui.is_some() {
        source.push_str(&format!("import {package}.registry.ModMenus;\n"));
        source.push_str("import net.minecraft.world.SimpleContainer;\n");
        source.push_str("import net.minecraft.world.SimpleMenuProvider;\n");
        source.push_str("import net.minecraft.world.inventory.ContainerLevelAccess;\n");
    }
    source.push_str(&format!(r#"
public class {class_name} extends {parent_class} {{
    private static final List<Component> LEGACY_LORE = List.of(
"#));
    for (index, component) in components.iter().enumerate() {
        source.push_str(&format!(
            "        {component}{}\n",
            if index + 1 == components.len() { "" } else { "," }
        ));
    }
    source.push_str(&format!(r#"    );

    public {class_name}({constructor_parameters}) {{
        {super_call}
    }}

    @Override
    public InteractionResultHolder<ItemStack> use(Level level, Player player, InteractionHand hand) {{
        ItemStack stack = player.getItemInHand(hand);
"#));
    if let Some(gui) = gui {
        if gui.requires_sneaking {
            source.push_str("        if (!player.isCrouching()) return InteractionResultHolder.pass(stack);\n");
        } else if gui.requires_not_sneaking {
            source.push_str("        if (player.isCrouching()) return InteractionResultHolder.pass(stack);\n");
        }
    }
    source.push_str(r#"        if (!level.isClientSide() && player instanceof ServerPlayer serverPlayer) {
            String sourceDimension = serverPlayer.level().dimension().location().toString();
"#);
    for route in routes {
        source.push_str(&legacy_route_body(route));
    }
    if let Some(gui) = gui {
        source.push_str(&format!(
            "            serverPlayer.openMenu(new SimpleMenuProvider((menuId, inventory, ignored) -> new ModMenus.{}(menuId, inventory, new SimpleContainer({}), ContainerLevelAccess.NULL), Component.translatable(\"container.{}.{}\")));\n",
            super::gui_emit::generated_gui_menu_class(gui),
            super::gui_emit::generated_gui_slot_count(gui),
            mod_id,
            gui.key
        ));
    }
    source.push_str(r#"        }
        return InteractionResultHolder.sidedSuccess(stack, level.isClientSide());
    }

    @Override
    public void appendHoverText(
        ItemStack stack,
        Item.TooltipContext context,
        List<Component> tooltipComponents,
        TooltipFlag tooltipFlag
    ) {
        super.appendHoverText(stack, context, tooltipComponents, tooltipFlag);
        tooltipComponents.addAll(LEGACY_LORE);
    }
}
"#);
    source
}


pub(super) fn legacy_mob_entity_type_expression(
    class_name: &str,
    entities: &[EntityMetadata],
) -> Option<String> {
    if let Some(entity) = entities.iter().find(|entity| entity.class_name == class_name) {
        return Some(format!(
            "ModEntities.{}.get()",
            java_field_name(&entity.registry_name, "ENTITY")
        ));
    }
    crate::conversion::entities::legacy_interactions::vanilla_entity_type_field(class_name)
        .map(|field| format!("EntityType.{field}"))
}

pub(super) fn legacy_mob_spawn_expression(
    class_name: &str,
    entities: &[EntityMetadata],
) -> Option<String> {
    legacy_mob_entity_type_expression(class_name, entities)
        .map(|entity_type| format!("{entity_type}.create(level)"))
}

pub(super) fn generate_legacy_mob_interaction_methods_java(
    package: &str,
    interactions: &LegacyMobInteractionReport,
    entities: &[EntityMetadata],
    multi_life: Option<&crate::conversion::entities::multilife::NativeMultiLifePlan>,
) -> String {
    let mut body = String::new();
    let mut mutation_classes = interactions.deviant_entity_classes.clone();
    for action in &interactions.deviator_items {
        mutation_classes.extend(action.supported_deviants.iter().cloned());
    }
    for analyzer in interactions.analyzers.iter().filter(|analyzer| analyzer.requires_max_mutation) {
        mutation_classes.extend(analyzer.required_entity_classes.iter().cloned());
    }
    if let Some(plan) = multi_life {
        for entry in &plan.entities {
            if let Some(progression) = &entry.mutation_progression {
                if !mutation_classes.contains(&progression.entity_class) {
                    mutation_classes.push(progression.entity_class.clone());
                }
            }
        }
    }
    mutation_classes.sort();
    mutation_classes.dedup();
    if !mutation_classes.is_empty() {
        body.push_str("    private static void setLegacyMutation(LivingEntity entity, int mutation) {\n");
        body.push_str("        int value = Math.max(0, mutation);\n");
        let mut first_class = true;
        for source_class in &mutation_classes {
            if let Some(metadata) = entities.iter().find(|candidate| candidate.class_name == *source_class) {
                let converted = generated_entity_class(metadata);
                let maximum_stage = multi_life
                    .and_then(|plan| plan.entities.iter().find_map(|entry| {
                        let progression = entry.mutation_progression.as_ref()?;
                        (progression.entity_class == *source_class).then_some(progression.maximum_stage)
                    }))
                    .unwrap_or(3)
                    .max(1);
                let branch = if first_class { "if" } else { "else if" };
                body.push_str(&format!(
                    "        {branch} (entity instanceof {converted} deviant) {{\n            value = Math.min(value, {maximum_stage});\n            deviant.setLegacyMutation(value);\n        }}\n"
                ));
                first_class = false;
            }
        }
        body.push_str("        entity.getPersistentData().putInt(\"modport_legacy_mutation\", value);\n    }\n\n");

        body.push_str("    private static int getLegacyMutationMaximum(LivingEntity entity) {\n");
        let mut first_class = true;
        for source_class in &mutation_classes {
            if let Some(metadata) = entities.iter().find(|candidate| candidate.class_name == *source_class) {
                let converted = generated_entity_class(metadata);
                let maximum_stage = multi_life
                    .and_then(|plan| plan.entities.iter().find_map(|entry| {
                        let progression = entry.mutation_progression.as_ref()?;
                        (progression.entity_class == *source_class).then_some(progression.maximum_stage)
                    }))
                    .unwrap_or(3)
                    .max(1);
                let branch = if first_class { "if" } else { "else if" };
                body.push_str(&format!(
                    "        {branch} (entity instanceof {converted}) return {maximum_stage};\n"
                ));
                first_class = false;
            }
        }
        body.push_str("        return 3;\n    }\n\n");
    }
    if !interactions.deviator_items.is_empty() {
        body.push_str(r#"
    private static void onDeviatorRodAttack(AttackEntityEvent event) {
        if (!(event.getEntity() instanceof ServerPlayer player)) return;
        if (!(event.getTarget() instanceof LivingEntity target)) return;
        ItemStack held = player.getMainHandItem();
        ServerLevel level = player.serverLevel();
"#);
        for action in &interactions.deviator_items {
            let item_field = java_field_name(&action.registry_name, "ITEM");
            body.push_str(&format!(
                "        if (held.is(ModItems.{}.get())) {{\n            event.setCanceled(true);\n",
                item_field
            ));
            if action.deviates {
                for transform in &action.transforms {
                    let Some(source_type) = legacy_mob_entity_type_expression(&transform.source_entity_class, entities) else { continue };
                    let Some(replacement) = entities.iter().find(|entity| entity.class_name == transform.replacement_entity_class) else { continue };
                    let replacement_field = java_field_name(&replacement.registry_name, "ENTITY");
                    body.push_str(&format!(
                        "            if (target.getType() == {source_type}) {{\n                Entity replacement = ModEntities.{replacement_field}.get().create(level);\n                if (replacement != null) {{\n                    replacement.moveTo(target.getX(), target.getY(), target.getZ(), target.getYRot(), target.getXRot());\n                    target.discard();\n                    level.addFreshEntity(replacement);\n                }}\n                return;\n            }}\n"
                    ));
                }
            }
            if action.supermutates {
                for class_name in &action.supported_deviants {
                    let Some(entity_type) = legacy_mob_entity_type_expression(class_name, entities) else { continue };
                    let simple_class = class_name.rsplit(['.', '/', '$']).next().unwrap_or(class_name);
                    let (maximum_stage, increment) = multi_life
                        .and_then(|plan| plan.entities.iter().find_map(|entry| {
                            let progression = entry.mutation_progression.as_ref()?;
                            (progression.entity_class == simple_class)
                                .then_some((progression.maximum_stage, progression.increment))
                        }))
                        .unwrap_or((3, 1));
                    let maximum_stage = maximum_stage.max(1);
                    let increment = increment.max(1);
                    body.push_str(&format!(
                        "            if (target.getType() == {entity_type}) {{\n                int currentMutation = Math.max(0, target.getPersistentData().getInt(\"modport_legacy_mutation\"));\n                if (currentMutation < {maximum_stage}) {{\n                    int nextMutation = Math.min({maximum_stage}, currentMutation + {increment});\n                    setLegacyMutation(target, nextMutation);\n                    level.sendParticles(net.minecraft.core.particles.ParticleTypes.LAVA, target.getX(), target.getY() + target.getBbHeight() * 0.5D, target.getZ(), 12, target.getBbWidth() * 0.5D, target.getBbHeight() * 0.5D, target.getBbWidth() * 0.5D, 0.1D);\n                }} else {{\n                    player.sendSystemMessage(net.minecraft.network.chat.Component.literal(\"The deviant has reached its maximum mutation.\"));\n                }}\n                return;\n            }}\n"
                    ));
                }
                for class_name in &action.prime_deviants {
                    let Some(entity_type) = legacy_mob_entity_type_expression(class_name, entities) else { continue };
                    body.push_str(&format!(
                        "            if (target.getType() == {entity_type}) {{\n                player.sendSystemMessage(net.minecraft.network.chat.Component.literal(\"The deviant resists the power from the supermutation rod.\"));\n                return;\n            }}\n"
                    ));
                }
            }
            body.push_str("            return;\n        }\n");
        }
        body.push_str("    }\n\n");
    }

    if !interactions.deviant_relocator_items.is_empty() {
        // The original relocator captures EntityDeviantMob / EntityFloatingDeviant,
        // not EntityDeviantPrime. Floating deviants inherit the former base.
        let mut deviant_classes = interactions.deviant_entity_classes.clone();
        deviant_classes.sort();
        deviant_classes.dedup();
        body.push_str(r#"
    private static boolean isLegacyDeviantType(EntityType<?> type) {
"#);
        let checks = deviant_classes.iter()
            .filter_map(|class_name| legacy_mob_entity_type_expression(class_name, entities))
            .map(|entity_type| format!("type == {entity_type}"))
            .collect::<Vec<_>>();
        if checks.is_empty() {
            body.push_str("        return false;\n");
        } else {
            body.push_str(&format!("        return {};\n", checks.join(" || ")));
        }
        body.push_str(r#"    }

    private static void spawnStoredDeviants(ServerPlayer owner, Entity destination, ItemStack stack, boolean supermutate) {
        CompoundTag data = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();
        net.minecraft.nbt.ListTag stored = data.getList("modport_relocator_deviants", Tag.TAG_STRING);
        if (stored.isEmpty()) {
            owner.sendSystemMessage(net.minecraft.network.chat.Component.literal("No deviants are stored in this relocator."));
            return;
        }
        ServerLevel level = owner.serverLevel();
        for (int i = 0; i < stored.size(); i++) {
            ResourceLocation id = ResourceLocation.tryParse(stored.getString(i));
            if (id == null) continue;
            EntityType<?> type = net.minecraft.core.registries.BuiltInRegistries.ENTITY_TYPE.getOptional(id).orElse(null);
            if (type == null) continue;
            Entity spawned = type.create(level);
            if (!(spawned instanceof LivingEntity living)) continue;
            double x = destination.getX() + (level.getRandom().nextDouble() - 0.5D) * 4.0D;
            double z = destination.getZ() + (level.getRandom().nextDouble() - 0.5D) * 4.0D;
            living.moveTo(x, destination.getY(), z, destination.getYRot(), destination.getXRot());
            if (supermutate) setLegacyMutation(living, getLegacyMutationMaximum(living));
            level.addFreshEntity(living);
        }
        data.remove("modport_relocator_deviants");
        stack.set(DataComponents.CUSTOM_DATA, CustomData.of(data));
    }

    private static void onDeviantRelocatorUse(PlayerInteractEvent.RightClickItem event) {
        if (!(event.getEntity() instanceof ServerPlayer player)) return;
        ItemStack held = player.getItemInHand(event.getHand());
        ServerLevel level = player.serverLevel();
"#);
        for item in &interactions.deviant_relocator_items {
            let item_field = java_field_name(&item.registry_name, "ITEM");
            body.push_str(&format!(
                "        if (held.is(ModItems.{item_field}.get())) {{\n            if (player.isCrouching()) {{\n                spawnStoredDeviants(player, player, held, false);\n            }} else {{\n                CompoundTag data = held.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();\n                net.minecraft.nbt.ListTag stored = new net.minecraft.nbt.ListTag();\n                for (LivingEntity candidate : level.getEntitiesOfClass(LivingEntity.class, player.getBoundingBox().inflate(20.0D))) {{\n                    if (candidate != player && isLegacyDeviantType(candidate.getType())) {{\n                        ResourceLocation id = net.minecraft.core.registries.BuiltInRegistries.ENTITY_TYPE.getKey(candidate.getType());\n                        stored.add(net.minecraft.nbt.StringTag.valueOf(id.toString()));\n                        candidate.discard();\n                    }}\n                }}\n                data.put(\"modport_relocator_deviants\", stored);\n                held.set(DataComponents.CUSTOM_DATA, CustomData.of(data));\n                player.sendSystemMessage(net.minecraft.network.chat.Component.literal(\"Stored \" + stored.size() + \" deviant(s).\"));\n            }}\n            event.setCancellationResult(InteractionResult.SUCCESS);\n            event.setCanceled(true);\n            return;\n        }}\n"
            ));
        }
        body.push_str("    }\n\n");
        body.push_str(r#"
    private static void onDeviantRelocatorEntityUse(PlayerInteractEvent.EntityInteract event) {
        if (!(event.getEntity() instanceof ServerPlayer player) || !player.isCrouching()) return;
        Entity target = event.getTarget();
        ItemStack held = player.getItemInHand(event.getHand());
"#);
        for item in &interactions.deviant_relocator_items {
            let item_field = java_field_name(&item.registry_name, "ITEM");
            body.push_str(&format!(
                "        if (held.is(ModItems.{item_field}.get())) {{\n            spawnStoredDeviants(player, target, held, target instanceof ServerPlayer);\n            event.setCancellationResult(InteractionResult.SUCCESS);\n            event.setCanceled(true);\n            return;\n        }}\n"
            ));
        }
        body.push_str("    }\n\n");
    }

    if !interactions.analyzers.is_empty() {
        body.push_str(r#"
    private static void onMobAnalyzerUse(PlayerInteractEvent.RightClickItem event) {
        if (!(event.getEntity() instanceof ServerPlayer player)) return;
        ServerLevel level = player.serverLevel();
        ItemStack held = player.getItemInHand(event.getHand());
"#);
        for analyzer in &interactions.analyzers {
            let charged_field = java_field_name(&analyzer.charged_item, "ITEM");
            let analyzer_item_field = java_field_name(&analyzer.registry_name, "ITEM");
            let required_types = analyzer.required_entity_classes.iter()
                .filter_map(|class_name| {
                    legacy_mob_entity_type_expression(class_name, entities)
                        .map(|expression| (class_name.clone(), expression))
                })
                .collect::<Vec<_>>();
            if required_types.len() != analyzer.required_entity_classes.len() || required_types.is_empty() {
                continue;
            }
            let index_prefix = java_field_name(&analyzer.registry_name, "ANALYZER").to_ascii_lowercase();
            body.push_str(&format!(
                "        if (held.is(ModItems.{analyzer_item_field}.get())) {{\n            java.util.List<LivingEntity> nearby = level.getEntitiesOfClass(LivingEntity.class, player.getBoundingBox().inflate({:.2}D));\n",
                analyzer.scan_radius
            ));
            for (index, _) in required_types.iter().enumerate() {
                body.push_str(&format!("            boolean {index_prefix}_found_{index} = false;\n"));
            }
            body.push_str("            for (LivingEntity candidate : nearby) {\n");
            for (index, (_, entity_type)) in required_types.iter().enumerate() {
                body.push_str(&format!(
                    "                if (candidate.getType() == {entity_type}) {{\n"
                ));
                if analyzer.requires_max_mutation {
                    body.push_str("                    if (candidate.getPersistentData().getInt(\"modport_legacy_mutation\") < getLegacyMutationMaximum(candidate)) continue;\n");
                }
                body.push_str(&format!("                    {index_prefix}_found_{index} = true;\n                }}\n"));
            }
            let all_found = (0..required_types.len())
                .map(|index| format!("{index_prefix}_found_{index}"))
                .collect::<Vec<_>>()
                .join(" && ");
            body.push_str(&format!(
                "            }}\n            if ({all_found}) {{\n                player.setItemInHand(event.getHand(), new ItemStack(ModItems.{charged_field}.get()));\n                event.setCanceled(true);\n"
            ));
            if analyzer.consumes_required_entities {
                let remove_condition = required_types.iter()
                    .map(|(_, entity_type)| format!("candidate.getType() == {entity_type}"))
                    .collect::<Vec<_>>()
                    .join(" || ");
                body.push_str(&format!(
                    "                for (LivingEntity candidate : nearby) {{\n                    if ({remove_condition}) {{\n"
                ));
                if let Some(replacement_class) = analyzer.replace_each_required_entity_with.as_deref() {
                    if let Some(replacement_expr) = legacy_mob_spawn_expression(replacement_class, entities) {
                        body.push_str(&format!(
                            "                        Entity replacement = {replacement_expr};\n                        if (replacement != null) {{\n                            replacement.moveTo(candidate.getX(), candidate.getY(), candidate.getZ(), candidate.getYRot(), candidate.getXRot());\n                            level.addFreshEntity(replacement);\n                        }}\n"
                        ));
                    }
                }
                body.push_str("                        candidate.discard();\n                    }\n                }\n");
            }
            if let Some(spawn_class) = analyzer.spawn_entity.as_deref() {
                if let Some(spawn_expression) = legacy_mob_spawn_expression(spawn_class, entities) {
                    body.push_str(&format!(
                        "                Entity spawned = {spawn_expression};\n                if (spawned != null) {{\n                    spawned.moveTo(player.getX(), player.getY() + {:.2}D, player.getZ(), player.getYRot(), player.getXRot());\n                    level.addFreshEntity(spawned);\n                }}\n",
                        analyzer.spawn_y_offset
                    ));
                }
            }
            body.push_str("                return;\n            }\n            return;\n        }\n");
        }
        body.push_str("    }\n\n");
    }


    let movement_ai = interactions.supermutation_ai.iter()
        .filter_map(|behavior| {
            Some((
                behavior.entity_class.as_str(),
                behavior.movement_speed_base?,
                behavior.movement_speed_per_mutation?,
            ))
        })
        .collect::<Vec<_>>();
    if !movement_ai.is_empty() {
        body.push_str(r#"
    private static void onSupermutationTick(net.neoforged.neoforge.event.tick.EntityTickEvent.Post event) {
        if (!(event.getEntity() instanceof LivingEntity entity)) return;
        if (entity.level().isClientSide()) return;
"#);
        for (class_name, base, per_mutation) in movement_ai {
            let Some(entity_type) = legacy_mob_entity_type_expression(class_name, entities) else { continue };
            let synchronized_entity = entities.iter()
                .find(|entity| entity.class_name == class_name)
                .map(|entity| format!(
                    "            if (entity instanceof {} deviant) deviant.setLegacyMutation(mutation);\n",
                    generated_entity_class(entity)
                ))
                .unwrap_or_default();
            body.push_str(&format!(
                "        if (entity.getType() == {entity_type}) {{\n            int mutation = Math.max(0, entity.getPersistentData().getInt(\"modport_legacy_mutation\"));\n{synchronized_entity}            var movementSpeed = entity.getAttribute(net.minecraft.world.entity.ai.attributes.Attributes.MOVEMENT_SPEED);\n            if (movementSpeed != null) movementSpeed.setBaseValue({}D + {}D * mutation);\n            return;\n        }}\n",
                base, per_mutation
            ));
        }
        body.push_str("    }\n\n");
    }

    if !interactions.block_interactions.is_empty() {
        body.push_str(r#"
    private static void onSpecificBlockItemUse(PlayerInteractEvent.RightClickBlock event) {
        if (event.getLevel().isClientSide()) return;
        if (!(event.getEntity() instanceof ServerPlayer player)) return;
        ServerLevel level = player.serverLevel();
        BlockPos pos = event.getPos();
        net.minecraft.world.level.block.state.BlockState state = level.getBlockState(pos);
        ItemStack held = player.getItemInHand(event.getHand());
"#);
        for (index, interaction) in interactions.block_interactions.iter().enumerate() {
            let block_field = java_field_name(&interaction.registry_name, "BLOCK");
            body.push_str(&format!(
                "        if (state.is(ModBlocks.{block_field}.get())) {{\n"
            ));
            if interaction.requires_not_sneaking {
                body.push_str("            if (player.isCrouching()) return;\n");
            }
            if let Some(item) = interaction.required_item.as_deref() {
                let item_field = java_field_name(item, "ITEM");
                body.push_str(&format!(
                    "            if (!held.is(ModItems.{item_field}.get())) return;\n"
                ));
            }
            if interaction.consumes_item {
                body.push_str("            held.shrink(1);\n");
            }
            let rewards = if interaction.output_items.is_empty() {
                interaction.output_item.as_deref().map(|item| vec![(
                    item.to_owned(), interaction.output_count
                )]).unwrap_or_default()
            } else {
                interaction.output_items.iter().map(|reward| (reward.item.clone(), reward.count)).collect()
            };
            for (reward_index, (item, count)) in rewards.iter().enumerate() {
                let item_field = java_field_name(item, "ITEM");
                let reward_stack = if *count > 1 {
                    format!("new ItemStack(ModItems.{item_field}.get(), {count})")
                } else {
                    format!("new ItemStack(ModItems.{item_field}.get())")
                };
                body.push_str(&format!(
                    "            ItemStack reward_{index}_{reward_index} = {reward_stack};\n            if (!player.getInventory().add(reward_{index}_{reward_index})) {{\n                level.addFreshEntity(new net.minecraft.world.entity.item.ItemEntity(level, pos.getX() + 0.5D, pos.getY() + 1.0D, pos.getZ() + 0.5D, reward_{index}_{reward_index}));\n            }}\n"
                ));
            }
            if let Some(block) = interaction.replacement_block.as_deref() {
                let replacement_field = java_field_name(block, "BLOCK");
                body.push_str(&format!(
                    "            level.setBlockAndUpdate(pos, ModBlocks.{replacement_field}.get().defaultBlockState());\n"
                ));
            } else if interaction.removes_block {
                body.push_str("            level.removeBlock(pos, false);\n");
            }
            body.push_str("            event.setCancellationResult(InteractionResult.SUCCESS);\n            event.setCanceled(true);\n            return;\n        }\n");
        }
        body.push_str("    }\n\n");
    }

    let _ = package;
    body
}

pub(super) fn legacy_vanilla_block_constant(block: &str) -> String {
    let path = block.rsplit(':').next().unwrap_or(block).to_ascii_lowercase();
    match path.as_str() {
        // Minecraft renamed the legacy 1.12 block registry entry "magma" to "magma_block".
        "magma" => "MAGMA_BLOCK".to_owned(),
        _ => path.to_ascii_uppercase(),
    }
}

pub(super) fn generate_legacy_item_events_java(
    package: &str,
    mod_id: &str,
    actions: &[LegacyItemActionPlan],
    block_actions: &[LegacyBlockActionPlan],
    mob_interactions: &LegacyMobInteractionReport,
    entities: &[EntityMetadata],
    multi_life: Option<&crate::conversion::entities::multilife::NativeMultiLifePlan>,
) -> String {
    let tiered_gate_imports = if block_actions.iter().any(|action| action.security_gate.is_some()) {
        format!("import {package}.registry.ModEffects;\nimport net.minecraft.world.effect.MobEffectInstance;")
    } else {
        String::new()
    };
    let mob_imports = if mob_interactions.needs_mob_event_handlers() {
        let mod_entities = if entities.is_empty() {
            String::new()
        } else {
            format!("import {package}.registry.ModEntities;\n")
        };
        let entity_classes = if entities.is_empty() {
            String::new()
        } else {
            format!("import {package}.entity.*;\n")
        };
        format!("{mod_entities}{entity_classes}import net.minecraft.world.entity.Entity;\nimport net.minecraft.world.entity.EntityType;\nimport net.minecraft.world.entity.LivingEntity;\nimport net.neoforged.neoforge.event.entity.player.AttackEntityEvent;")
    } else {
        String::new()
    };
    let projectile_block_drop_imports = if mob_interactions.projectile_block_drops.is_empty() {
        String::new()
    } else {
        format!("import {package}.registry.ModEntities;\nimport net.minecraft.world.entity.item.ItemEntity;\nimport net.minecraft.world.phys.BlockHitResult;\nimport net.neoforged.neoforge.event.entity.ProjectileImpactEvent;")
    };
    let mut projectile_block_drop_groups = BTreeMap::<
        (String, String),
        Vec<&crate::conversion::entities::legacy_interactions::LegacyProjectileBlockDrop>,
    >::new();
    for rule in &mob_interactions.projectile_block_drops {
        projectile_block_drop_groups.entry((
            rule.projectile_registry_name.clone(),
            rule.required_block_registry_name.clone(),
        )).or_default().push(rule);
    }
    let mut body = format!(r#"package {package}.event;

import java.util.Set;
import {package}.registry.ModItems;
import {package}.registry.ModBlocks;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.InteractionResult;
import net.minecraft.core.component.DataComponents;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.nbt.Tag;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.component.CustomData;
import net.neoforged.neoforge.event.entity.player.PlayerInteractEvent;
import net.neoforged.neoforge.event.entity.living.LivingEvent;
import net.minecraft.core.BlockPos;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.ResourceKey;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.block.Blocks;
import net.neoforged.neoforge.common.NeoForge;
import net.neoforged.neoforge.event.level.BlockEvent;
{tiered_gate_imports}
{mob_imports}
{projectile_block_drop_imports}

public final class LegacyItemEvents {{
    private LegacyItemEvents() {{}}

    public static void register() {{
"#);
    let break_actions = actions.iter().filter_map(|action| action.block_break.as_ref().map(|rule| (action, rule))).collect::<Vec<_>>();
    let lava_actions = actions.iter().flat_map(|action| {
        action.fluid_contact_routes.iter().map(move |route| (action, route))
    }).collect::<Vec<_>>();
    for index in 0..break_actions.len() {
        body.push_str(&format!(
            "        NeoForge.EVENT_BUS.addListener(LegacyItemEvents::onBlockBreak{index});\n"
        ));
    }
    for index in 0..lava_actions.len() {
        body.push_str(&format!(
            "        NeoForge.EVENT_BUS.addListener(LegacyItemEvents::onLavaContact{index});\n"
        ));
    }
    for (index, action) in block_actions.iter().enumerate() {
        if !action.use_routes.is_empty()
            || action.same_dimension_teleport.is_some()
            || action.random_dimension_grid.is_some()
            || action.random_same_dimension_grid.is_some()
            || action.dimensionalizer_puzzle.is_some()
        {
            body.push_str(&format!(
                "        NeoForge.EVENT_BUS.addListener(LegacyItemEvents::onRightClickPortal{index});\n"
            ));
        }
        if action.security_gate.is_some() {
            body.push_str(&format!(
                "        NeoForge.EVENT_BUS.addListener(LegacyItemEvents::onRightClickSecurityGate{index});\n"
            ));
        }
        if !action.jump_routes.is_empty() {
            body.push_str(&format!(
                "        NeoForge.EVENT_BUS.addListener(LegacyItemEvents::onPlayerJump{index});\n"
            ));
        }
    }
    if !mob_interactions.deviator_items.is_empty() {
        body.push_str("        NeoForge.EVENT_BUS.addListener(LegacyItemEvents::onDeviatorRodAttack);\n");
    }
    if !mob_interactions.deviant_relocator_items.is_empty() {
        body.push_str("        NeoForge.EVENT_BUS.addListener(LegacyItemEvents::onDeviantRelocatorUse);\n");
        body.push_str("        NeoForge.EVENT_BUS.addListener(LegacyItemEvents::onDeviantRelocatorEntityUse);\n");
    }
    if mob_interactions.supermutation_ai.iter().any(|behavior| behavior.movement_speed_base.is_some()) {
        body.push_str("        NeoForge.EVENT_BUS.addListener(LegacyItemEvents::onSupermutationTick);\n");
    }
    if !mob_interactions.analyzers.is_empty() {
        body.push_str("        NeoForge.EVENT_BUS.addListener(LegacyItemEvents::onMobAnalyzerUse);\n");
    }
    if !mob_interactions.mob_item_interactions.is_empty() {
        body.push_str("        NeoForge.EVENT_BUS.addListener(LegacyItemEvents::onSpecificMobItemUse);\n");
    }
    if !mob_interactions.block_interactions.is_empty() {
        body.push_str("        NeoForge.EVENT_BUS.addListener(LegacyItemEvents::onSpecificBlockItemUse);\n");
    }
    if mob_interactions.special_harvests.iter().any(|harvest| harvest.runtime_supported) {
        body.push_str("        NeoForge.EVENT_BUS.addListener(LegacyItemEvents::onSpecialHarvest);\n");
    }
    for index in 0..projectile_block_drop_groups.len() {
        body.push_str(&format!(
            "        NeoForge.EVENT_BUS.addListener(LegacyItemEvents::onSpecialProjectileBlockDrop{index});\n"
        ));
    }
    body.push_str("    }\n\n");
    for (index, (action, rule)) in break_actions.iter().enumerate() {
        body.push_str(&format!(
            "    private static void onBlockBreak{index}(BlockEvent.BreakEvent event) {{\n        if (!(event.getPlayer() instanceof ServerPlayer player)) return;\n"
        ));
        if let Some(dimension) = rule.source_dimension.as_deref() {
            body.push_str(&format!(
                "        if (!player.level().dimension().location().toString().equals({})) return;\n",
                java_string_literal(dimension)
            ));
        }
        if let Some(block) = rule.required_block.as_deref() {
            let constant = legacy_vanilla_block_constant(block);
            body.push_str(&format!(
                "        if (!event.getState().is(Blocks.{constant})) return;\n"
            ));
        }
        let item_field = java_field_name(&action.registry_name, "ITEM");
        body.push_str(&format!(
            "        if (!player.getMainHandItem().is(ModItems.{item_field}.get())) return;\n"
        ));
        let key = dimension_key_expression(&rule.destination_dimension);
        body.push_str(&format!(
            "        ServerLevel destination = player.serverLevel().getServer().getLevel({key});\n        if (destination == null) return;\n"
        ));
        if let Some([x, y, z]) = rule.destination_position {
            body.push_str(&format!(
                "        player.teleportTo(destination, {x}.0D, {y}.0D, {z}.0D, Set.of(), player.getYRot(), player.getXRot());\n"
            ));
        } else if rule.destination_dimension == "minecraft:overworld" {
            body.push_str(
                "        player.teleportTo(destination, player.getX(), player.getY(), player.getZ(), Set.of(), player.getYRot(), player.getXRot());\n"
            );
        } else {
            body.push_str(
                "        BlockPos spawn = destination.getSharedSpawnPos();\n        player.teleportTo(destination, spawn.getX() + 0.5D, spawn.getY(), spawn.getZ() + 0.5D, Set.of(), player.getYRot(), player.getXRot());\n"
            );
        }
        if rule.cancel_event {
            body.push_str("        event.setCanceled(true);\n");
        }
        body.push_str("    }\n\n");
    }
    for (index, (action, route)) in lava_actions.iter().enumerate() {
        body.push_str(&format!(
            "    private static void onLavaContact{index}(net.neoforged.neoforge.event.tick.EntityTickEvent.Post event) {{\n        if (!(event.getEntity() instanceof ServerPlayer player)) return;\n        if (player.level().isClientSide() || !player.isInLava()) return;\n        BlockPos lavaFeet = player.blockPosition();\n        for (int lavaDepth = 0; lavaDepth < 3; lavaDepth++) {{\n            if (!player.level().getFluidState(lavaFeet.below(lavaDepth)).is(net.minecraft.tags.FluidTags.LAVA)) return;\n        }}\n"
        ));
        if let Some(dimension) = route.source_dimension.as_deref() {
            body.push_str(&format!(
                "        if (!player.level().dimension().location().toString().equals({})) return;\n",
                java_string_literal(dimension)
            ));
        }
        let item_field = java_field_name(&action.registry_name, "ITEM");
        body.push_str(&format!(
            "        if (!player.getMainHandItem().is(ModItems.{item_field}.get())) return;\n"
        ));
        let key = dimension_key_expression(&route.destination_dimension);
        body.push_str(&format!(
            "        ServerLevel destination = player.serverLevel().getServer().getLevel({key});\n        if (destination == null || player.serverLevel() == destination) return;\n"
        ));
        if let Some([x, y, z]) = route.destination_position {
            body.push_str(&format!(
                "        player.teleportTo(destination, {x}.0D, {y}.0D, {z}.0D, Set.of(), player.getYRot(), player.getXRot());\n"
            ));
        } else {
            body.push_str(
                "        BlockPos spawn = destination.getSharedSpawnPos();\n        player.teleportTo(destination, spawn.getX() + 0.5D, spawn.getY(), spawn.getZ() + 0.5D, Set.of(), player.getYRot(), player.getXRot());\n"
            );
        }
        body.push_str("    }\n\n");
    }
    for (index, action) in block_actions.iter().enumerate() {
        if action.use_routes.is_empty()
            && action.same_dimension_teleport.is_none()
            && action.random_dimension_grid.is_none()
            && action.random_same_dimension_grid.is_none()
            && action.dimensionalizer_puzzle.is_none()
        { continue; }
        let field = java_field_name(&action.registry_name, "BLOCK");
        let hand_guard = if action.dimensionalizer_puzzle.is_some() {
            "event.getLevel().isClientSide()"
        } else {
            "event.getHand() != InteractionHand.MAIN_HAND || event.getLevel().isClientSide()"
        };
        body.push_str(&format!(
            "    private static void onRightClickPortal{index}(PlayerInteractEvent.RightClickBlock event) {{\n        if ({hand_guard}) return;\n        if (!(event.getEntity() instanceof ServerPlayer player)) return;\n        if (!event.getLevel().getBlockState(event.getPos()).is(ModBlocks.{field}.get())) return;\n        String sourceDimension = player.level().dimension().location().toString();\n"
        ));
        if action.use_routes.iter().any(|route| route.requires_not_sneaking)
            || action.random_same_dimension_grid.as_ref().is_some_and(|grid| grid.requires_not_sneaking)
        {
            body.push_str("        if (player.isCrouching()) return;\n");
        }
        if let Some(grid) = &action.random_same_dimension_grid {
            body.push_str(&legacy_random_same_dimension_grid_body(grid));
        }
        if let Some(grid) = &action.random_dimension_grid {
            body.push_str(&legacy_random_dimension_grid_body(grid));
        }
        if let Some(puzzle) = &action.dimensionalizer_puzzle {
            body.push_str(&legacy_dimensionalizer_puzzle_body(puzzle));
        }
        if let Some(route) = &action.same_dimension_teleport {
            body.push_str(&legacy_same_dimension_teleport_body(route));
        }
        for route in &action.use_routes {
            body.push_str(&legacy_block_route_body(route));
        }
        body.push_str("    }\n\n");
    }
    for (index, action) in block_actions.iter().enumerate() {
        let Some(gate) = action.security_gate.as_ref() else { continue; };
        let block_field = java_field_name(&action.registry_name, "BLOCK");
        let effect_field = crate::targets::neoforge::v1_21_1::runtime::potion_effects::legacy_effect_java_field_name(
            &gate.effect_field_name, &gate.effect_registry_name
        );
        let pass_conditions = gate.qualifying_pass_items.iter()
            .map(|item| format!("player.getMainHandItem().is(ModItems.{}.get())", java_field_name(item, "ITEM")))
            .collect::<Vec<_>>()
            .join(" || ");
        body.push_str(&format!(
            "    private static void onRightClickSecurityGate{index}(PlayerInteractEvent.RightClickBlock event) {{\n        if (event.getHand() != InteractionHand.MAIN_HAND || event.getLevel().isClientSide()) return;\n        if (!(event.getEntity() instanceof ServerPlayer player)) return;\n        if (!event.getLevel().getBlockState(event.getPos()).is(ModBlocks.{block_field}.get())) return;\n        if (!({pass_conditions})) return;\n        player.addEffect(new MobEffectInstance(ModEffects.{effect_field}, {}, {}));\n    }}\n\n",
            gate.effect_duration, gate.effect_amplifier
        ));
    }
    for (index, action) in block_actions.iter().enumerate() {
        if action.jump_routes.is_empty() { continue; }
        let field = java_field_name(&action.registry_name, "BLOCK");
        body.push_str(&format!(
            "    private static void onPlayerJump{index}(LivingEvent.LivingJumpEvent event) {{\n        if (!(event.getEntity() instanceof ServerPlayer player) || player.level().isClientSide()) return;\n        String sourceDimension = player.level().dimension().location().toString();\n"
        ));
        for route in &action.jump_routes {
            let distance = route.block_below_distance;
            let trigger = if distance > 1 {
                format!(
                    "(player.level().getBlockState(player.blockPosition().below(1)).is(ModBlocks.{field}.get()) || player.level().getBlockState(player.blockPosition().below({distance})).is(ModBlocks.{field}.get()))"
                )
            } else {
                format!(
                    "player.level().getBlockState(player.blockPosition().below(1)).is(ModBlocks.{field}.get())"
                )
            };
            body.push_str(&format!("        if ({trigger}) {{\\n"));
            body.push_str(&legacy_jump_route_body(&route.route));
            body.push_str("        }\\n");
        }
        body.push_str("    }\n\n");
    }
    let harvest_rules = mob_interactions.special_harvests.iter()
        .filter(|harvest| harvest.runtime_supported)
        .collect::<Vec<_>>();
    if !harvest_rules.is_empty() {
        body.push_str("    private static void onSpecialHarvest(BlockEvent.BreakEvent event) {\n        if (!(event.getPlayer() instanceof ServerPlayer player) || event.getLevel().isClientSide()) return;\n        Level level = player.level();\n        BlockPos pos = event.getPos();\n        var state = level.getBlockState(pos);\n");
        for harvest in harvest_rules {
            let block_field = java_field_name(&harvest.registry_name, "BLOCK");
            let tool_field = java_field_name(harvest.required_item.as_deref().unwrap(), "ITEM");
            let drop_field = java_field_name(harvest.output_item.as_deref().unwrap(), "ITEM");
            let (tool_expression, tool_slot) = if harvest.required_item_offhand {
                ("player.getOffhandItem()", "OFFHAND")
            } else {
                ("player.getMainHandItem()", "MAINHAND")
            };
            let count_expression = if harvest.output_min_count == harvest.output_max_count {
                harvest.output_min_count.to_string()
            } else {
                format!(
                    "net.minecraft.util.Mth.nextInt(level.getRandom(), {}, {})",
                    harvest.output_min_count, harvest.output_max_count
                )
            };
            body.push_str(&format!(
                "        if (state.is(ModBlocks.{block_field}.get())) {{\n"
            ));
            if let (Some(property), Some(value)) = (
                harvest.required_state_property.as_deref(),
                harvest.required_state_value,
            ) {
                body.push_str(&format!(
                    "            if (!state.getValues().entrySet().stream().anyMatch(entry -> entry.getKey().getName().equals({}) && Boolean.valueOf({}).equals(entry.getValue()))) {{ event.setCanceled(true); return; }}\n",
                    java_string_literal(property), value
                ));
            }
            body.push_str(&format!(
                "            if (!{tool_expression}.is(ModItems.{tool_field}.get())) {{ event.setCanceled(true); return; }}\n            event.setCanceled(true);\n            if (!player.getAbilities().instabuild) {tool_expression}.hurtAndBreak(1, player, net.minecraft.world.entity.EquipmentSlot.{tool_slot});\n"
            ));
            if let Some(replacement) = harvest.replacement_block.as_deref() {
                let replacement_field = java_field_name(replacement, "BLOCK");
                if harvest.replacement_chance_denominator > 1 {
                    body.push_str(&format!(
                        "            if (level.getRandom().nextInt({}) < {}) level.setBlock(pos, ModBlocks.{replacement_field}.get().defaultBlockState(), 3);\n",
                        harvest.replacement_chance_denominator, harvest.replacement_chance_numerator
                    ));
                } else {
                    body.push_str(&format!(
                        "            level.setBlock(pos, ModBlocks.{replacement_field}.get().defaultBlockState(), 3);\n"
                    ));
                }
            } else {
                body.push_str("            level.setBlock(pos, Blocks.AIR.defaultBlockState(), 3);\n");
            }
            body.push_str(&format!(
                "            net.minecraft.world.level.block.Block.popResource(level, pos, new ItemStack(ModItems.{drop_field}.get(), {count_expression}));\n            return;\n        }}\n"
            ));
        }
        body.push_str("    }\n\n");
    }
    for (index, ((_projectile, _block), rules)) in projectile_block_drop_groups.iter().enumerate() {
        let Some(rule) = rules.first() else { continue; };
        let entity_field = java_field_name(&rule.projectile_registry_name, "ENTITY");
        let block_check = if rule.required_block_registry_name.starts_with("minecraft:") {
            let block_constant = legacy_vanilla_block_constant(&rule.required_block_registry_name);
            format!("Blocks.{block_constant}")
        } else {
            let block_path = rule.required_block_registry_name.rsplit_once(':')
                .map(|(_, path)| path).unwrap_or(&rule.required_block_registry_name);
            let block_field = java_field_name(&format!("{mod_id}_{block_path}"), "BLOCK");
            format!("ModBlocks.{block_field}.get()")
        };
        let mut drop_code = String::new();
        for (drop_index, drop_rule) in rules.iter().enumerate() {
            let item_field = java_field_name(&drop_rule.drop_item_registry_name, "ITEM");
            let stack = if drop_rule.drop_count > 1 {
                format!("new ItemStack(ModItems.{item_field}.get(), {})", drop_rule.drop_count)
            } else {
                format!("new ItemStack(ModItems.{item_field}.get())")
            };
            drop_code.push_str(&format!(
                "        ItemEntity reward_{drop_index} = new ItemEntity(level, pos.getX(), pos.getY(), pos.getZ(), {stack});\n        level.addFreshEntity(reward_{drop_index});\n"
            ));
        }
        let remove_block = if rules.iter().any(|drop_rule| drop_rule.removes_block) {
            "        level.removeBlock(pos, false);\n"
        } else {
            ""
        };
        body.push_str(&format!(
            "    private static void onSpecialProjectileBlockDrop{index}(ProjectileImpactEvent event) {{\n        if (event.getProjectile().getType() != ModEntities.{entity_field}.get()) return;\n        if (event.getProjectile().level().isClientSide) return;\n        if (!(event.getRayTraceResult() instanceof BlockHitResult hit)) return;\n        Level level = event.getProjectile().level();\n        BlockPos pos = hit.getBlockPos();\n        if (!level.getBlockState(pos).is({block_check})) return;\n{drop_code}{remove_block}    }}\n\n"
        ));
    }
    if !mob_interactions.mob_item_interactions.is_empty() {
        body.push_str(r#"
    private static void onSpecificMobItemUse(PlayerInteractEvent.EntityInteract event) {
        if (!(event.getEntity() instanceof ServerPlayer player)) return;
        Entity target = event.getTarget();
        ItemStack held = player.getItemInHand(event.getHand());
"#);
        for interaction in &mob_interactions.mob_item_interactions {
            let Some(entity_type) = legacy_mob_entity_type_expression(&interaction.entity_class, entities) else { continue; };
            let item_field = java_field_name(&interaction.required_item, "ITEM");
            body.push_str(&format!(
                "        if (target.getType() == {entity_type} && held.is(ModItems.{item_field}.get())) {{\n"
            ));
            if interaction.consumes_item {
                body.push_str(&format!(
                    "            if (!player.getAbilities().instabuild) held.shrink({});\n",
                    interaction.consume_count.max(1)
                ));
            }
            for (reward_index, reward) in interaction.output_items.iter().enumerate() {
                let output_field = java_field_name(&reward.item, "ITEM");
                let stack = if reward.count > 1 {
                    format!("new ItemStack(ModItems.{output_field}.get(), {})", reward.count)
                } else {
                    format!("new ItemStack(ModItems.{output_field}.get())")
                };
                if interaction.rewards_to_inventory {
                    body.push_str(&format!(
                        "            ItemStack mob_reward_{reward_index} = {stack};\n            if (!player.getInventory().add(mob_reward_{reward_index})) target.spawnAtLocation(mob_reward_{reward_index});\n"
                    ));
                } else {
                    body.push_str(&format!(
                        "            target.spawnAtLocation({stack});\n"
                    ));
                }
            }
            body.push_str("            event.setCancellationResult(InteractionResult.SUCCESS);\n            event.setCanceled(true);\n            return;\n        }\n");
        }
        body.push_str("    }\n\n");
    }

    body.push_str(&generate_legacy_mob_interaction_methods_java(package, mob_interactions, entities, multi_life));
    body.push_str("}\n");
    body
}



pub(super) fn legacy_dimensionalizer_puzzle_body(
    puzzle: &crate::source::forge::common::items::actions::LegacyDimensionalizerPuzzle,
) -> String {
    let mut body = String::new();
    if puzzle.requires_not_sneaking {
        body.push_str("        if (player.isCrouching()) return;\n");
    }
    body.push_str("        ItemStack mapStack = player.getItemInHand(event.getHand());\n        boolean validMap = false;\n");
    for item in &puzzle.map_items {
        let field = java_field_name(item, "ITEM");
        body.push_str(&format!("        validMap |= mapStack.is(ModItems.{field}.get());\n"));
    }
    body.push_str("        if (!validMap) return;\n        CustomData customData = mapStack.get(DataComponents.CUSTOM_DATA);\n        if (customData == null) return;\n        CompoundTag mapData = customData.copyTag();\n");
    body.push_str(&format!(
        "        if (!mapData.contains({}, Tag.TAG_INT) || mapData.getInt({}) != {}) return;\n",
        java_string_literal(&puzzle.map_progress_tag),
        java_string_literal(&puzzle.map_progress_tag),
        puzzle.map_progress_value
    ));
    body.push_str("        int[] requiredGoals = new int[] {");
    for (index, tag) in puzzle.goal_tags.iter().enumerate() {
        if index > 0 { body.push_str(", "); }
        body.push_str(&format!("mapData.getInt({})", java_string_literal(tag)));
    }
    body.push_str("};\n        for (int row = 0; row < 4; row++) {\n            int total = 0;\n            for (int column = 0; column < ");
    body.push_str(&puzzle.row_length.to_string());
    body.push_str("; column++) {\n                BlockPos checkPos = switch (row) {\n");
    body.push_str(&format!(
        "                    case 0 -> event.getPos().offset(-{} + column, 0, {});\n                    case 1 -> event.getPos().offset(-{} + column, 0, -{});\n                    case 2 -> event.getPos().offset({}, 0, -{} + column);\n                    default -> event.getPos().offset(-{}, 0, -{} + column);\n                }};\n",
        puzzle.row_half_span, puzzle.row_distance, puzzle.row_half_span, puzzle.row_distance,
        puzzle.row_distance, puzzle.row_half_span, puzzle.row_distance, puzzle.row_half_span
    ));
    body.push_str("                var coordinatorState = player.level().getBlockState(checkPos);\n                int contribution = Integer.MIN_VALUE;\n");
    for coordinator in &puzzle.coordinators {
        let field = java_field_name(&coordinator.registry_name, "BLOCK");
        body.push_str(&format!(
            "                if (coordinatorState.is(ModBlocks.{field}.get())) contribution = {};\n",
            coordinator.color * coordinator.shape
        ));
    }
    body.push_str("                if (contribution == Integer.MIN_VALUE) return;\n                total += contribution;\n            }\n            if (total != requiredGoals[row]) return;\n        }\n");
    let key = dimension_key_expression(&puzzle.destination_dimension);
    let token = java_field_name(&puzzle.token_item, "ITEM");
    let [x,y,z] = puzzle.destination_position;
    body.push_str(&format!(
        "        ServerLevel destination = player.serverLevel().getServer().getLevel({key});\n        if (destination == null) return;\n        mapStack.shrink(1);\n        player.setItemInHand(event.getHand(), new ItemStack(ModItems.{token}.get()));\n        player.teleportTo(destination, {x}.0D, {y}.0D, {z}.0D, Set.of(), player.getYRot(), player.getXRot());\n        event.setCancellationResult(InteractionResult.SUCCESS);\n        event.setCanceled(true);\n        return;\n"
    ));
    body
}

pub(super) fn legacy_same_dimension_teleport_body(
    route: &crate::source::forge::common::items::actions::LegacySameDimensionTeleport,
) -> String {
    format!(
        "        if (sourceDimension.equals({})) {{\n            player.teleportTo(player.serverLevel(), {}.0D, {}.0D, {}.0D, Set.of(), player.getYRot(), player.getXRot());\n            event.setCancellationResult(InteractionResult.SUCCESS);\n            event.setCanceled(true);\n            return;\n        }}\n",
        java_string_literal(&route.condition_dimension),
        route.destination_position[0], route.destination_position[1], route.destination_position[2]
    )
}

pub(super) fn legacy_random_same_dimension_grid_body(
    route: &crate::source::forge::common::items::actions::LegacyRandomSameDimensionGrid,
) -> String {
    format!(
        "        int roomRandX = player.level().getRandom().nextInt({});\n        int roomRandZ = player.level().getRandom().nextInt({});\n        double destinationY = roomRandX == roomRandZ ? {}.0D : {}.0D;\n        player.teleportTo(player.serverLevel(), {}.0D + {}.0D * roomRandX, destinationY, {}.0D + {}.0D * roomRandZ, Set.of(), player.getYRot(), player.getXRot());\n        event.setCancellationResult(InteractionResult.SUCCESS);\n        event.setCanceled(true);\n        return;\n",
        route.random_bound_x, route.random_bound_z,
        route.equal_y, route.unequal_y,
        route.coordinate_base_x, route.coordinate_spacing_x,
        route.coordinate_base_z, route.coordinate_spacing_z
    )
}

pub(super) fn legacy_random_dimension_grid_body(
    route: &crate::source::forge::common::items::actions::LegacyRandomDimensionGrid,
) -> String {
    format!(
        "        int roomRandX = player.level().getRandom().nextInt({}) - {} / 2;\n        int roomRandZ = player.level().getRandom().nextInt({}) - {} / 2;\n        double destinationY = roomRandX == roomRandZ ? {}.0D : {}.0D;\n        String destinationId = {} == 0 ? {} : {};\n        ResourceKey<Level> destinationKey = ResourceKey.create(Registries.DIMENSION, ResourceLocation.parse(destinationId));\n        ServerLevel destination = player.serverLevel().getServer().getLevel(destinationKey);\n        if (destination != null) {{\n            player.teleportTo(destination, {}.0D + {}.0D * roomRandX, destinationY, {}.0D + {}.0D * roomRandZ, Set.of(), player.getYRot(), player.getXRot());\n            event.setCancellationResult(InteractionResult.SUCCESS);\n            event.setCanceled(true);\n            return;\n        }}\n",
        route.random_bound, route.random_bound, route.random_bound, route.random_bound,
        route.equal_y, route.unequal_y, route.portal_location,
        java_string_literal(&route.mid_dimension), java_string_literal(&route.bottom_dimension),
        route.coordinate_base, route.coordinate_spacing, route.coordinate_base, route.coordinate_spacing
    )
}

pub(super) fn legacy_jump_route_body(route: &LegacyTeleportRoute) -> String {
    let mut body = String::new();
    if let (Some(dimension), Some(matches)) = (
        route.condition_dimension.as_deref(), route.condition_matches_dimension,
    ) {
        body.push_str(&format!(
            "            if (sourceDimension.equals({}) == {}) {{\n",
            java_string_literal(dimension), matches
        ));
    } else {
        body.push_str("            {\n");
    }
    let key = dimension_key_expression(&route.destination_dimension);
    body.push_str(&format!(
        "                ServerLevel destination = player.serverLevel().getServer().getLevel({key});\n                if (destination != null) {{\n"
    ));
    let (x, y, z) = if route.preserve_source_position {
        ("player.getX()".to_owned(), "player.getY()".to_owned(), "player.getZ()".to_owned())
    } else if let Some([x, y, z]) = route.destination_position {
        (format!("{x}.0D"), format!("{y}.0D"), format!("{z}.0D"))
    } else if route.destination_dimension == "minecraft:overworld" {
        ("player.getX()".to_owned(), "player.getY()".to_owned(), "player.getZ()".to_owned())
    } else {
        body.push_str("                    BlockPos spawn = destination.getSharedSpawnPos();\n");
        ("spawn.getX() + 0.5D".to_owned(), "spawn.getY()".to_owned(), "spawn.getZ() + 0.5D".to_owned())
    };
    body.push_str(&format!(
        "                    player.teleportTo(destination, {x}, {y}, {z}, Set.of(), player.getYRot(), player.getXRot());\n                    return;\n                }}\n            }}\n"
    ));
    body
}

pub(super) fn legacy_block_route_body(route: &LegacyTeleportRoute) -> String {
    let mut body = String::new();
    if let (Some(dimension), Some(matches)) = (
        route.condition_dimension.as_deref(),
        route.condition_matches_dimension,
    ) {
        body.push_str(&format!(
            "        if (sourceDimension.equals({}) == {}) {{\n",
            java_string_literal(dimension), matches
        ));
    } else {
        body.push_str("        {\n");
    }
    if route.requires_not_sneaking {
        body.push_str("        if (player.isCrouching()) return;\n");
    }
    let indent = "            ";
    let key = dimension_key_expression(&route.destination_dimension);
    body.push_str(&format!(
        "{indent}ServerLevel destination = player.serverLevel().getServer().getLevel({key});\n{indent}if (destination != null) {{\n"
    ));
    let inner = format!("{indent}    ");
    let (x, y, z) = if route.preserve_source_position {
        ("player.getX()".to_owned(), "player.getY()".to_owned(), "player.getZ()".to_owned())
    } else if let Some([x, y, z]) = route.destination_position {
        (format!("{x}.0D"), format!("{y}.0D"), format!("{z}.0D"))
    } else if route.destination_dimension == "minecraft:overworld" {
        ("player.getX()".to_owned(), "player.getY()".to_owned(), "player.getZ()".to_owned())
    } else {
        body.push_str(&format!("{inner}BlockPos spawn = destination.getSharedSpawnPos();\n"));
        ("spawn.getX() + 0.5D".to_owned(), "spawn.getY()".to_owned(), "spawn.getZ() + 0.5D".to_owned())
    };
    body.push_str(&format!(
        "{inner}player.teleportTo(destination, {x}, {y}, {z}, Set.of(), player.getYRot(), player.getXRot());\n{inner}event.setCancellationResult(InteractionResult.SUCCESS);\n{inner}event.setCanceled(true);\n{inner}return;\n"
    ));
    body.push_str(&format!("{indent}}}\n"));
    body.push_str("        }\n");
    body
}
