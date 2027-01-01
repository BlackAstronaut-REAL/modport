//! NeoForge 1.21.1 item, tool, lore, and armor Java emitters.
//!
//! Item/armor discovery and normalized records are supplied by the parent
//! conversion pipeline. This module owns target Java generation and registration.

use super::*;
use crate::conversion::items::stack_size::{recover_stack_limit_override, StackLimitOverride};

pub(super) fn generate_armor_models_event_java(package: &str, models: &[NativeArmorModelSource]) -> String {
    // Armor model classes live in the sibling client.model package. Import each
    // generated class explicitly so the registration method can resolve its
    // layer location and method reference from the client package.
    let model_imports = models.iter()
        .map(|model| format!("import {package}.client.model.{};", model.generated_class))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>()
        .join("\n");
    let mut body = format!(r#"package {package}.client;

{model_imports}
import {package}.NeoForgeMod;
import net.neoforged.api.distmarker.Dist;
import net.neoforged.bus.api.SubscribeEvent;
import net.neoforged.fml.common.EventBusSubscriber;
import net.neoforged.neoforge.client.event.EntityRenderersEvent;

@EventBusSubscriber(modid = NeoForgeMod.MOD_ID, bus = EventBusSubscriber.Bus.MOD, value = Dist.CLIENT)
public final class ModArmorModels {{
    private ModArmorModels() {{}}

    @SubscribeEvent
    public static void registerLayerDefinitions(EntityRenderersEvent.RegisterLayerDefinitions event) {{
"#);
    for model in models {
        body.push_str(&format!(
            "        event.registerLayerDefinition({}.LAYER_LOCATION, {}::createBodyLayer);\n",
            model.generated_class, model.generated_class
        ));
    }
    body.push_str("    }\n}\n");
    body
}


pub(super) fn lore_class_name(registry_id: &str) -> String {
    format!("Lore{}", java_type_identifier(registry_id))
}


pub(super) fn stack_limit_item_class_name(registry_id: &str) -> String {
    format!("StackLimit{}", java_type_identifier(registry_id))
}

fn stack_size_helper_java(name: &str) -> Option<&'static str> {
    Some(match name {
        "legacyStackSetCount" => "    private static int legacyStackSetCount(ItemStack stack, int value) { stack.setCount(value); return value; }\n",
        "legacyStackAddCount" => "    private static int legacyStackAddCount(ItemStack stack, int value) { return legacyStackSetCount(stack, stack.getCount() + value); }\n",
        "legacyStackSubtractCount" => "    private static int legacyStackSubtractCount(ItemStack stack, int value) { return legacyStackSetCount(stack, stack.getCount() - value); }\n",
        "legacyStackMultiplyCount" => "    private static int legacyStackMultiplyCount(ItemStack stack, int value) { return legacyStackSetCount(stack, stack.getCount() * value); }\n",
        "legacyStackDivideCount" => "    private static int legacyStackDivideCount(ItemStack stack, int value) { return legacyStackSetCount(stack, stack.getCount() / value); }\n",
        "legacyStackRemainderCount" => "    private static int legacyStackRemainderCount(ItemStack stack, int value) { return legacyStackSetCount(stack, stack.getCount() % value); }\n",
        "legacyStackAndCount" => "    private static int legacyStackAndCount(ItemStack stack, int value) { return legacyStackSetCount(stack, stack.getCount() & value); }\n",
        "legacyStackOrCount" => "    private static int legacyStackOrCount(ItemStack stack, int value) { return legacyStackSetCount(stack, stack.getCount() | value); }\n",
        "legacyStackXorCount" => "    private static int legacyStackXorCount(ItemStack stack, int value) { return legacyStackSetCount(stack, stack.getCount() ^ value); }\n",
        "legacyStackShiftLeft" => "    private static int legacyStackShiftLeft(ItemStack stack, int value) { return legacyStackSetCount(stack, stack.getCount() << value); }\n",
        "legacyStackShiftRight" => "    private static int legacyStackShiftRight(ItemStack stack, int value) { return legacyStackSetCount(stack, stack.getCount() >> value); }\n",
        "legacyStackUnsignedShiftRight" => "    private static int legacyStackUnsignedShiftRight(ItemStack stack, int value) { return legacyStackSetCount(stack, stack.getCount() >>> value); }\n",
        "legacyStackPreIncrement" => "    private static int legacyStackPreIncrement(ItemStack stack) { return legacyStackSetCount(stack, stack.getCount() + 1); }\n",
        "legacyStackPreDecrement" => "    private static int legacyStackPreDecrement(ItemStack stack) { return legacyStackSetCount(stack, stack.getCount() - 1); }\n",
        "legacyStackPostIncrement" => "    private static int legacyStackPostIncrement(ItemStack stack) { int old = stack.getCount(); stack.setCount(old + 1); return old; }\n",
        "legacyStackPostDecrement" => "    private static int legacyStackPostDecrement(ItemStack stack) { int old = stack.getCount(); stack.setCount(old - 1); return old; }\n",
        "legacyStackSetItemDamage" => "    private static void legacyStackSetItemDamage(ItemStack stack, int damage) { stack.getItem().setDamage(stack, damage); }\n",
        "legacyGetTagCompound" => "    private static net.minecraft.nbt.CompoundTag legacyGetTagCompound(ItemStack stack) { net.minecraft.world.item.component.CustomData customData = stack.get(net.minecraft.core.component.DataComponents.CUSTOM_DATA); return customData == null ? null : customData.copyTag(); }\n",
        _ => return None,
    })
}

pub(super) fn generate_stack_limit_item_java(
    package: &str,
    class_name: &str,
    parent_class: &str,
    constructor_parameters: &str,
    super_call: &str,
    stack_limit: &StackLimitOverride,
) -> String {
    let mut helper_names = stack_limit.helper_methods.clone();
    if !helper_names.is_empty() {
        helper_names.insert("legacyStackSetCount");
    }
    let helpers = helper_names.iter()
        .filter_map(|name| stack_size_helper_java(name))
        .collect::<String>();
    let body = stack_limit.body.trim().lines()
        .map(|line| format!("        {}\n", line.trim_start()))
        .collect::<String>();
    let tier_import = if constructor_parameters.contains("Tier") {
        "import net.minecraft.world.item.Tier;\n"
    } else {
        ""
    };
    let parent_import = if matches!(
        parent_class,
        "SwordItem" | "AxeItem" | "PickaxeItem" | "ShovelItem" | "HoeItem"
            | "BowItem" | "CrossbowItem" | "FishingRodItem" | "ShearsItem"
    ) {
        format!("import net.minecraft.world.item.{parent_class};\n")
    } else {
        String::new()
    };
    let parent = parent_class;
    format!(r#"package {package}.item;

import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
{tier_import}{parent_import}
public final class {class_name} extends {parent} {{
    public {class_name}({constructor_parameters}) {{
        {super_call}
    }}

{helpers}    @Override
    public int getMaxStackSize(ItemStack {stack_parameter}) {{
{body}    }}
}}
"#,
        tier_import=tier_import,
        parent_import=parent_import,
        parent=parent,
        helpers=helpers,
        stack_parameter=stack_limit.parameter_name,
        body=body
    )
}

pub(super) fn generate_lore_item_java(
    package: &str,
    class_name: &str,
    parent_class: &str,
    extra_imports: &[&str],
    constructor_parameters: &str,
    super_call: &str,
    lore: &[String],
) -> String {
    let mut source = format!(r#"package {package}.item;

import java.util.List;
import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
"#);
    for import in extra_imports {
        source.push_str(&format!("import {import};\n"));
    }
    source.push_str(&format!(r#"
public class {class_name} extends {parent_class} {{
    private static final List<Component> LEGACY_LORE = List.of(
"#));
    let components: Vec<String> = lore.iter()
        .flat_map(|line| lore_component_expressions(line))
        .collect();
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
    public void appendHoverText(
        ItemStack stack,
        Item.TooltipContext context,
        List<Component> tooltipComponents,
        TooltipFlag tooltipFlag
    ) {{
        super.appendHoverText(stack, context, tooltipComponents, tooltipFlag);
        tooltipComponents.addAll(LEGACY_LORE);
    }}
}}
"#));
    source
}

pub(super) fn generate_tool_tiers_java(package: &str, tools: &[ToolRecord]) -> String {
    let mut body = format!(r#"package {package}.registry;

import net.minecraft.tags.BlockTags;
import net.minecraft.world.item.Tier;
import net.minecraft.world.item.Items;
import net.minecraft.world.item.crafting.Ingredient;
import net.neoforged.neoforge.common.SimpleTier;

public final class ModToolTiers {{
"#);
    let mut seen = BTreeSet::new();
    for tool in tools {
        if !matches!(tool.kind.as_str(), "Sword" | "Axe" | "Pickaxe" | "Shovel" | "Hoe") {
            continue;
        }
        if !seen.insert(tool.tier_field.clone()) { continue; }
        let block_tag = format!("INCORRECT_FOR_{}_TOOL", tool.tag);
        body.push_str(&format!(
            r#"    public static final Tier {field} = new SimpleTier(
        BlockTags.{block_tag},
        {uses},
        {efficiency}F,
        {damage_bonus}F,
        {enchantability},
        () -> {repair}
    );
"#,
            repair = if tool.no_repair { "Ingredient.EMPTY" } else { "Ingredient.of(Items.IRON_INGOT)" },
            field = tool.tier_field,
            uses = tool.uses,
            efficiency = tool.efficiency,
            damage_bonus = tool.damage_bonus,
            enchantability = tool.enchantability
        ));
    }
    body.push_str(r#"
    private ModToolTiers() {}
}
"#);
    body
}

pub(super) fn generated_tool_item_type(tool: &ToolRecord) -> &'static str {
    match tool.kind.as_str() {
        "Sword" => "SwordItem",
        "Axe" => "AxeItem",
        "Pickaxe" => "PickaxeItem",
        "Shovel" => "ShovelItem",
        "Hoe" => "HoeItem",
        "Bow" if tool.class_name.to_ascii_lowercase().contains("crossbow") => "CrossbowItem",
        "Bow" => "BowItem",
        "Fishing Rod" => "FishingRodItem",
        "Shears" => "ShearsItem",
        _ => "Item",
    }
}

pub(super) fn max_health_attack_item_class_name(registry_id: &str) -> String {
    format!("MaxHealthAttack{}", java_type_identifier(registry_id))
}

pub(super) fn generate_max_health_post_hit_effect_java(
    mod_id: &str,
    effects: &[crate::conversion::combat::plan::NativeMaxHealthAttackPostEffect],
) -> String {
    effects.iter().enumerate().map(|(index, effect)| {
        let id = effect.effect_registry_name.replace('"', "").replace('\\', "");
        let current = if effect.increment_existing {
            format!("currentEffect{index} == null ? 0 : currentEffect{index}.getAmplifier() + 1")
        } else {
            "0".to_owned()
        };
        let cap = effect.maximum_amplifier.map(|maximum| {
            format!("            amplifier{index} = Math.min({maximum}, amplifier{index});\n")
        }).unwrap_or_default();
        format!(
            r#"        var effectHolder{index} = BuiltInRegistries.MOB_EFFECT.getHolder(
            ResourceLocation.fromNamespaceAndPath("{mod_id}", "{id}")
        );
        if (effectHolder{index}.isPresent()) {{
            var currentEffect{index} = target.getEffect(effectHolder{index}.get());
            int amplifier{index} = {current};
{cap}            target.addEffect(new MobEffectInstance(effectHolder{index}.get(), {duration}, amplifier{index}));
        }}
"#,
            duration=effect.duration_ticks
        )
    }).collect::<Vec<_>>().join("")
}

pub(super) fn java_health_fraction(value: f32) -> String {
    let mut rendered = format!("{value:.6}");
    while rendered.contains('.') && rendered.ends_with('0') { rendered.pop(); }
    if rendered.ends_with('.') { rendered.push('0'); }
    format!("{rendered}F")
}

pub(super) fn max_health_attack_condition_java(
    conditions: &crate::conversion::combat::plan::NativeMaxHealthAttackHealthConditions,
) -> Option<String> {
    let mut predicates = Vec::new();
    if let Some(value) = conditions.attacker_health_min_fraction {
        predicates.push(format!("attacker.getHealth() >= attacker.getMaxHealth() * {}", java_health_fraction(value)));
    }
    if let Some(value) = conditions.attacker_health_max_fraction {
        predicates.push(format!("attacker.getHealth() <= attacker.getMaxHealth() * {}", java_health_fraction(value)));
    }
    if let Some(value) = conditions.target_health_min_fraction {
        predicates.push(format!("target.getHealth() >= target.getMaxHealth() * {}", java_health_fraction(value)));
    }
    if let Some(value) = conditions.target_health_max_fraction {
        predicates.push(format!("target.getHealth() <= target.getMaxHealth() * {}", java_health_fraction(value)));
    }
    (!predicates.is_empty()).then(|| predicates.join(" && "))
}

pub(super) fn hit_return_value_value_for_fallback(value: &str) -> String {
    match value {
        "true" | "false" => value.to_owned(),
        _ => "false".to_owned(),
    }
}

pub(super) fn generate_max_health_attack_item_java(
    package: &str,
    mod_id: &str,
    class_name: &str,
    parent_class: &str,
    divisor: u32,
    multiplier: f32,
    hit_return_value: Option<bool>,
    post_hit_effects: &[crate::conversion::combat::plan::NativeMaxHealthAttackPostEffect],
    health_conditions: &crate::conversion::combat::plan::NativeMaxHealthAttackHealthConditions,
    health_exchange: bool,
    health_exchange_target_players_only: bool,
    target_effect_count_multiplier: bool,
    required_stack_boolean_tag: Option<&str>,
) -> String {
    let effect_code = generate_max_health_post_hit_effect_java(mod_id, post_hit_effects);
    let multiplier = if multiplier.fract() == 0.0 {
        format!("{multiplier:.1}F")
    } else {
        format!("{multiplier}F")
    };
    let hit_return_value = hit_return_value.map(|value| value.to_string())
        .unwrap_or_else(|| "result.didSuccessfulHit()".to_owned());
    let condition = max_health_attack_condition_java(health_conditions);
    let fallback_return = hit_return_value_value_for_fallback(hit_return_value.as_str());
    let multiplier_expression = if target_effect_count_multiplier {
        "effectCount".to_owned()
    } else {
        multiplier.clone()
    };
    let effect_count_prelude = if target_effect_count_multiplier {
        format!("        int effectCount = target.getActiveEffects().size();\n        if (effectCount <= 0) return {fallback_return};\n")
    } else {
        String::new()
    };
    let mode_tag = required_stack_boolean_tag
        .map(|tag| tag.replace('"', "").replace('\\', ""))
        .unwrap_or_default();
    let mode_prelude = if mode_tag.is_empty() {
        String::new()
    } else {
        format!("        CompoundTag stackData = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();\n        if (!stackData.getBoolean(\"{mode_tag}\")) return {fallback_return};\n")
    };
    let method_body = if health_exchange {
        let player_guard = if health_exchange_target_players_only { "target instanceof Player" } else { "true" };
        format!(
            "        if ({player_guard} && !attacker.level().isClientSide()) {{\n            float targetFraction = Math.round(target.getHealth() / target.getMaxHealth() * 100.0F) / 100.0F;\n            float attackerFraction = Math.round(attacker.getHealth() / attacker.getMaxHealth() * 100.0F) / 100.0F;\n            target.setHealth(target.getMaxHealth() * attackerFraction);\n            attacker.setHealth(attacker.getMaxHealth() * targetFraction);\n        }}\n        return {hit_return_value};"
        )
    } else if let Some(condition) = condition {
        format!(
            "{mode_prelude}{effect_count_prelude}        if ({condition}) {{\n            var result = CombatDamage.dealMaxHealthDamage(attacker, target, {divisor}, {multiplier_expression});\n            if (result.didSuccessfulHit()) {{\n{effect_code}            }}\n            return {hit_return_value};\n        }}\n        return {fallback_return};"
        )
    } else {
        format!(
            "{mode_prelude}{effect_count_prelude}        var result = CombatDamage.dealMaxHealthDamage(attacker, target, {divisor}, {multiplier_expression});\n        if (result.didSuccessfulHit()) {{\n{effect_code}        }}\n        return {hit_return_value};"
        )
    };
    format!(r#"package {package}.item;

import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.effect.MobEffectInstance;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.core.component.DataComponents;
import net.minecraft.world.item.component.CustomData;
import {package}.combat.CombatDamage;

public class {class_name} extends {parent_class} {{
    public {class_name}(Item.Properties properties) {{
        super(properties);
    }}

    @Override
    public boolean hurtEnemy(ItemStack stack, LivingEntity target, LivingEntity attacker) {{
{method_body}
    }}
}}
"#)
}

pub(super) fn generate_max_health_attack_tool_java(
    package: &str,
    mod_id: &str,
    class_name: &str,
    parent_class: &str,
    parameters: &str,
    super_call: &str,
    divisor: u32,
    multiplier: f32,
    hit_return_value: Option<bool>,
    post_hit_effects: &[crate::conversion::combat::plan::NativeMaxHealthAttackPostEffect],
    health_conditions: &crate::conversion::combat::plan::NativeMaxHealthAttackHealthConditions,
    health_exchange: bool,
    health_exchange_target_players_only: bool,
    target_effect_count_multiplier: bool,
    required_stack_boolean_tag: Option<&str>,
) -> String {
    let effect_code = generate_max_health_post_hit_effect_java(mod_id, post_hit_effects);
    let multiplier = if multiplier.fract() == 0.0 {
        format!("{multiplier:.1}F")
    } else {
        format!("{multiplier}F")
    };
    let hit_return_value = hit_return_value.map(|value| value.to_string())
        .unwrap_or_else(|| "result.didSuccessfulHit()".to_owned());
    let condition = max_health_attack_condition_java(health_conditions);
    let fallback_return = hit_return_value_value_for_fallback(hit_return_value.as_str());
    let multiplier_expression = if target_effect_count_multiplier {
        "effectCount".to_owned()
    } else {
        multiplier.clone()
    };
    let effect_count_prelude = if target_effect_count_multiplier {
        format!("        int effectCount = target.getActiveEffects().size();\n        if (effectCount <= 0) return {fallback_return};\n")
    } else {
        String::new()
    };
    let mode_tag = required_stack_boolean_tag
        .map(|tag| tag.replace('"', "").replace('\\', ""))
        .unwrap_or_default();
    let mode_prelude = if mode_tag.is_empty() {
        String::new()
    } else {
        format!("        CompoundTag stackData = stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).copyTag();\n        if (!stackData.getBoolean(\"{mode_tag}\")) return {fallback_return};\n")
    };
    let method_body = if health_exchange {
        let player_guard = if health_exchange_target_players_only { "target instanceof Player" } else { "true" };
        format!(
            "        if ({player_guard} && !attacker.level().isClientSide()) {{\n            float targetFraction = Math.round(target.getHealth() / target.getMaxHealth() * 100.0F) / 100.0F;\n            float attackerFraction = Math.round(attacker.getHealth() / attacker.getMaxHealth() * 100.0F) / 100.0F;\n            target.setHealth(target.getMaxHealth() * attackerFraction);\n            attacker.setHealth(attacker.getMaxHealth() * targetFraction);\n        }}\n        return {hit_return_value};"
        )
    } else if let Some(condition) = condition {
        format!(
            "{mode_prelude}{effect_count_prelude}        if ({condition}) {{\n            var result = CombatDamage.dealMaxHealthDamage(attacker, target, {divisor}, {multiplier_expression});\n            if (result.didSuccessfulHit()) {{\n{effect_code}            }}\n            return {hit_return_value};\n        }}\n        return {fallback_return};"
        )
    } else {
        format!(
            "{mode_prelude}{effect_count_prelude}        var result = CombatDamage.dealMaxHealthDamage(attacker, target, {divisor}, {multiplier_expression});\n        if (result.didSuccessfulHit()) {{\n{effect_code}        }}\n        return {hit_return_value};"
        )
    };
    format!(r#"package {package}.item;

import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.effect.MobEffectInstance;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.Tier;
import net.minecraft.world.item.Item;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.core.component.DataComponents;
import net.minecraft.world.item.component.CustomData;
import {package}.combat.CombatDamage;

public class {class_name} extends {parent_class} {{
    public {class_name}({parameters}) {{
        {super_call}
    }}

    @Override
    public boolean hurtEnemy(ItemStack stack, LivingEntity target, LivingEntity attacker) {{
{method_body}
    }}
}}
"#)
}

const UNBREAKABLE_COMPONENT: &str = ".component(net.minecraft.core.component.DataComponents.UNBREAKABLE, new net.minecraft.world.item.component.Unbreakable(false))";

pub(super) fn generate_tool_registration(
    tool: &ToolRecord,
    package: &str,
    item_actions: &[LegacyItemActionPlan],
    max_health_attack_items: &[crate::conversion::combat::plan::NativeMaxHealthAttackItemRule],
    projectiles: &[ProjectileRecord],
) -> String {
    let registration = generate_tool_registration_inner(tool, package, item_actions, max_health_attack_items, projectiles);
    if tool.unbreakable {
        registration.replacen("new Item.Properties()", &format!("new Item.Properties(){UNBREAKABLE_COMPONENT}"), 1)
    } else {
        registration
    }
}

fn generate_tool_registration_inner(
    tool: &ToolRecord,
    package: &str,
    item_actions: &[LegacyItemActionPlan],
    max_health_attack_items: &[crate::conversion::combat::plan::NativeMaxHealthAttackItemRule],
    projectiles: &[ProjectileRecord],
) -> String {
    let field = java_field_name(&tool.id, "ITEM");
    let has_max_health_attack = max_health_attack_items.iter()
        .any(|rule| rule.registry_name == tool.id);
    let dynamic_stack_limit = recover_stack_limit_override(&tool.source_text).is_some();
    let item_type = if dynamic_stack_limit {
        format!("{package}.item.{}", stack_limit_item_class_name(&tool.id))
    } else if has_max_health_attack {
        format!("{package}.item.{}", max_health_attack_item_class_name(&tool.id))
    } else if item_actions.iter().any(|action| action.registry_name == tool.id && !action.use_routes.is_empty()) {
        format!("{package}.item.{}", legacy_action_item_class_name(&tool.id))
    } else if super::projectile_emit::projectile_for_launcher_item(&tool.id, projectiles).is_some() {
        format!("{package}.item.{}", projectile_launcher_class(&tool.id))
    } else if tool.lore.is_empty() {
        generated_tool_item_type(tool).to_owned()
    } else {
        format!("{package}.item.{}", lore_class_name(&tool.id))
    };
    match tool.kind.as_str() {
        "Sword" | "Axe" | "Pickaxe" | "Shovel" | "Hoe" => {
            let attribute_constructor = match tool.kind.as_str() {
                "Sword" => "SwordItem.createAttributes",
                "Axe" => "AxeItem.createAttributes",
                "Pickaxe" => "PickaxeItem.createAttributes",
                "Shovel" => "ShovelItem.createAttributes",
                _ => "HoeItem.createAttributes",
            };
            format!(
                "    public static final DeferredItem<{item_type}> {field} = ITEMS.register(\"{id}\", () -> new {item_type}(ModToolTiers.{tier}, new Item.Properties().attributes({attribute_constructor}(ModToolTiers.{tier}, {damage}F, {speed}F))));\n",
                id = tool.id,
                tier = tool.tier_field,
                damage = tool.attribute_damage,
                speed = tool.attribute_speed
            )
        }
        "Bow" => format!(
            "    public static final DeferredItem<{item_type}> {field} = ITEMS.register(\"{id}\", () -> new {item_type}(new Item.Properties().stacksTo(1).durability({durability})));\n",
            id = tool.id, durability = tool.durability
        ),
        "Fishing Rod" | "Shears" => format!(
            "    public static final DeferredItem<{item_type}> {field} = ITEMS.register(\"{id}\", () -> new {item_type}(new Item.Properties().stacksTo(1).durability({durability})));\n",
            id = tool.id, durability = tool.durability
        ),
        _ if has_max_health_attack => format!(
            "    public static final DeferredItem<{item_type}> {field} = ITEMS.register(\"{id}\", () -> new {item_type}(new Item.Properties().stacksTo(1)));\n",
            id = tool.id
        ),
        _ => format!(
            "    public static final DeferredItem<Item> {field} = ITEMS.registerSimpleItem(\"{id}\", new Item.Properties().stacksTo(1));\n",
            id = tool.id
        ),
    }
}


pub(super) fn custom_armor_item_class_name(registry_id: &str) -> String {
    format!("CustomArmor{}", java_type_identifier(registry_id))
}

pub(super) fn generate_custom_armor_item_java(
    package: &str,
    class_name: &str,
    model_class: &str,
    _material_id: &str,
    part: &str,
    _durability: u32,
    mod_id: &str,
    armor_texture_path: Option<&str>,
    lore: &[String],
) -> String {
    let components: Vec<String> = lore.iter()
        .flat_map(|line| lore_component_expressions(line))
        .collect();
    let formatting_import = if components.iter().any(|component| component.contains("ChatFormatting.")) {
        "import net.minecraft.ChatFormatting;\n"
    } else {
        ""
    };
    let armor_texture_method = armor_texture_path.map(|path| format!(
        "\n    @Override\n    public ResourceLocation getArmorTexture(ItemStack stack, Entity entity, EquipmentSlot slot, ArmorMaterial.Layer layer, boolean innerModel) {{\n        return ResourceLocation.fromNamespaceAndPath({}, {});\n    }}\n",
        serde_json::to_string(mod_id).unwrap_or_else(|_| "\"\"".to_owned()), serde_json::to_string(path).unwrap_or_else(|_| "\"\"".to_owned())
    )).unwrap_or_default();
    let is_helmet = part.eq_ignore_ascii_case("helmet");
    let hat_import = if is_helmet {
        "import net.neoforged.api.distmarker.Dist;\nimport net.neoforged.bus.api.SubscribeEvent;\nimport net.neoforged.fml.common.EventBusSubscriber;\nimport net.neoforged.neoforge.client.event.RenderLivingEvent;\n"
    } else { "" };
    let hat_annotation = if is_helmet {
        format!("@EventBusSubscriber(modid = {}, value = Dist.CLIENT)\n", serde_json::to_string(mod_id).unwrap_or_else(|_| "\"\"".to_owned()))
    } else { String::new() };
    let hat_methods = if is_helmet { format!(r#"
    private static Boolean coversPlayerHat;

    /** True when the legacy head geometry has an 8x8x8 box inflated to the skin's hat layer. */
    private static boolean coversPlayerHat() {{
        if (coversPlayerHat == null) {{
            boolean[] found = {{false}};
            try {{
                ModelPart root = Minecraft.getInstance().getEntityModels().bakeLayer({model_class}.LAYER_LOCATION);
                root.getChild("head").visit(new com.mojang.blaze3d.vertex.PoseStack(), (pose, path, index, cube) -> {{
                    if (cube.maxX - cube.minX >= 8.99F && cube.maxY - cube.minY >= 8.99F
                        && cube.maxZ - cube.minZ >= 8.99F && cube.minY <= -8.49F) found[0] = true;
                }});
            }} catch (RuntimeException ignored) {{
            }}
            coversPlayerHat = found[0];
        }}
        return coversPlayerHat;
    }}

    // The player's own hat layer shares the 0.5-inflated head box with legacy helmets, so it
    // z-fights through the armor; legacy rendering never relied on it being visible here.
    @SubscribeEvent
    public static void hidePlayerHatLayer(RenderLivingEvent.Pre<?, ?> event) {{
        if (!(event.getEntity() instanceof Player player)
            || !(player.getItemBySlot(EquipmentSlot.HEAD).getItem() instanceof {class_name})) return;
        if (event.getRenderer().getModel() instanceof net.minecraft.client.model.PlayerModel<?> model && coversPlayerHat()) {{
            model.hat.visible = false;
        }}
    }}
"#) } else { String::new() };
    let mut source = format!(r#"package {package}.item;

import java.util.List;
import java.util.function.Consumer;
import net.minecraft.core.Holder;
import net.minecraft.client.Minecraft;
import net.minecraft.client.model.HumanoidModel;
import net.minecraft.client.model.Model;
import net.minecraft.client.model.geom.ModelPart;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.ResourceLocation;
{formatting_import}import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.EquipmentSlot;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ArmorItem;
import net.minecraft.world.item.ArmorMaterial;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import {package}.client.model.{model_class};
import net.neoforged.neoforge.client.extensions.common.IClientItemExtensions;
{hat_import}
{hat_annotation}public final class {class_name} extends ArmorItem {{
    private static final List<Component> LEGACY_LORE = List.of(
"#);
    for (index, component) in components.iter().enumerate() {
        source.push_str(&format!(
            "        {component}{}\n",
            if index + 1 == components.len() { "" } else { "," }
        ));
    }
    source.push_str(&format!(r#"    );

    public {class_name}(Holder<ArmorMaterial> material, ArmorItem.Type type, Item.Properties properties) {{
        super(material, type, properties);
    }}

    @Override
    public void initializeClient(Consumer<IClientItemExtensions> consumer) {{
        consumer.accept(new IClientItemExtensions() {{
            private {model_class}<LivingEntity> animationModel;
            private HumanoidModel<LivingEntity> humanoidModel;

            @Override
            public HumanoidModel<?> getHumanoidArmorModel(
                LivingEntity livingEntity,
                ItemStack itemStack,
                EquipmentSlot equipmentSlot,
                HumanoidModel<?> original
            ) {{
                if (this.humanoidModel == null) {{
                    ModelPart root = Minecraft.getInstance().getEntityModels().bakeLayer({model_class}.LAYER_LOCATION);
                    this.animationModel = new {model_class}<>(root);
                    this.humanoidModel = new HumanoidModel<>(root);
                }}
                this.animationModel.setArmorSlot(equipmentSlot);
                this.applySlotVisibility(equipmentSlot);
                return this.humanoidModel;
            }}

            // Legacy armor models attach all of a set's geometry to the biped parts and the
            // 1.7/1.12 item decided per slot which parts to show. NeoForge's pose copy does not
            // carry visibility over, so every slot would otherwise draw the whole set.
            private void applySlotVisibility(EquipmentSlot slot) {{
                if (this.humanoidModel == null) {{
                    return;
                }}
                this.humanoidModel.head.visible = slot == EquipmentSlot.HEAD;
                // Legacy custom armor models hid bipedHeadwear (its default box samples
                // an unrelated region of the custom texture), so keep the hat off.
                this.humanoidModel.hat.visible = false;
                this.humanoidModel.body.visible = slot == EquipmentSlot.CHEST;
                this.humanoidModel.rightArm.visible = slot == EquipmentSlot.CHEST;
                this.humanoidModel.leftArm.visible = slot == EquipmentSlot.CHEST;
                this.humanoidModel.rightLeg.visible = slot == EquipmentSlot.LEGS || slot == EquipmentSlot.FEET;
                this.humanoidModel.leftLeg.visible = slot == EquipmentSlot.LEGS || slot == EquipmentSlot.FEET;
            }}

            @Override
            public void setupModelAnimations(
                LivingEntity livingEntity,
                ItemStack itemStack,
                EquipmentSlot equipmentSlot,
                Model model,
                float limbSwing,
                float limbSwingAmount,
                float partialTick,
                float ageInTicks,
                float netHeadYaw,
                float headPitch
            ) {{
                if (this.humanoidModel != null) {{
                    this.applySlotVisibility(equipmentSlot);
                    this.humanoidModel.setupAnim(livingEntity, limbSwing, limbSwingAmount, ageInTicks, netHeadYaw, headPitch);
                }}
                if (this.animationModel != null) {{
                    this.animationModel.setArmorSlot(equipmentSlot);
                    this.animationModel.setupAnim(livingEntity, limbSwing, limbSwingAmount, ageInTicks, netHeadYaw, headPitch);
                }}
            }}
        }});
    }}

    @Override
    public void appendHoverText(ItemStack stack, Item.TooltipContext context, List<Component> tooltipComponents, TooltipFlag tooltipFlag) {{
        super.appendHoverText(stack, context, tooltipComponents, tooltipFlag);
        tooltipComponents.addAll(LEGACY_LORE);
    }}

    {armor_texture_method}{hat_methods}
}}
"#));
    source
}

pub(super) fn generate_armor_materials_java(package: &str, armors: &[ArmorSetRecord]) -> String {
    let mut body = format!(r#"package {package}.registry;

import {package}.NeoForgeMod;
import java.util.Map;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.sounds.SoundEvents;
import net.minecraft.world.item.ArmorItem;
import net.minecraft.world.item.ArmorMaterial;
import net.minecraft.world.item.Items;
import net.minecraft.world.item.crafting.Ingredient;
import net.neoforged.bus.api.IEventBus;
import net.neoforged.neoforge.registries.DeferredHolder;
import net.neoforged.neoforge.registries.DeferredRegister;

public final class ModArmorMaterials {{
    public static final DeferredRegister<ArmorMaterial> ARMOR_MATERIALS =
        DeferredRegister.create(Registries.ARMOR_MATERIAL, NeoForgeMod.MOD_ID);
"#);
    for armor in armors {
        let field = java_field_name(&armor.material_id, "ARMOR_MATERIAL");
        let helmet = armor.defense.get("helmet").copied().unwrap_or(2);
        let chest = armor.defense.get("body").copied().unwrap_or(5);
        let leggings = armor.defense.get("leggings").copied().unwrap_or(6);
        let boots = armor.defense.get("boots").copied().unwrap_or(2);
        body.push_str(&format!(
            r#"    public static final DeferredHolder<ArmorMaterial, ArmorMaterial> {field} =
        ARMOR_MATERIALS.register("{id}", () -> new ArmorMaterial(
            Map.of(
                ArmorItem.Type.BOOTS, {boots},
                ArmorItem.Type.LEGGINGS, {leggings},
                ArmorItem.Type.CHESTPLATE, {chest},
                ArmorItem.Type.HELMET, {helmet}
            ),
            {enchantability},
            SoundEvents.ARMOR_EQUIP_GENERIC,
            () -> {repair},
            java.util.List.of(new ArmorMaterial.Layer(ResourceLocation.fromNamespaceAndPath(
                NeoForgeMod.MOD_ID, "{texture_asset}"
            ))),
            {toughness}F,
            {knockback}F
        ));
"#,
            id = armor.material_id,
            repair = if armor.unbreakable { "Ingredient.EMPTY" } else { "Ingredient.of(Items.IRON_INGOT)" },
            enchantability = armor.enchantability,
            texture_asset = armor.texture_asset,
            toughness = armor.toughness,
            knockback = armor.knockback_resistance
        ));
    }
    body.push_str(r#"
    private ModArmorMaterials() {}

    public static void register(IEventBus modEventBus) {
        ARMOR_MATERIALS.register(modEventBus);
    }
}
"#);
    body
}

pub(super) fn armor_item_type(part: &str) -> &'static str {
    match part {
        "helmet" => "HELMET",
        "body" => "CHESTPLATE",
        "leggings" => "LEGGINGS",
        "boots" => "BOOTS",
        _ => "HELMET",
    }
}



fn source_item_gui_callback_opens_gui(source: &str, method_name: &str) -> bool {
    let method = crate::parsing::regex_cache::cached_regex(&format!(
        r"(?is)\b{}\s*\([^)]*\)\s*\{{",
        regex::escape(method_name)
    )).expect("static item GUI callback declaration regex");
    let open_gui = crate::parsing::regex_cache::cached_regex(
        r"(?is)\bopenGui\s*\("
    ).expect("static item GUI openGui regex");
    let opens_gui = method.captures_iter(source).any(|capture| {
        let Some(full) = capture.get(0) else { return false };
        let Some(open) = full.end().checked_sub(1) else { return false };
        crate::source::java::extract_balanced(source, open, '{', '}')
            .is_ok_and(|(body, _)| open_gui.is_match(&body))
    });
    opens_gui
}

fn compiled_item_gui_callback(source_path: &str) -> Option<&'static str> {
    let bytes = super::asset_recovery::read_compiled_source_bytes(source_path)?;
    let class = crate::bytecode::ClassFile::parse(&bytes).ok()?;

    let invokes_open_gui = |method_name: &str| {
        class.methods.iter()
            .filter(|method| method.name == method_name)
            .any(|method| {
                let Some(code) = method.code.as_ref() else { return false };
                let Ok(instructions) = crate::bytecode::decode_instructions(&code.code) else {
                    return false;
                };
                // A direct, branch-free call is safe to relocate. Do not turn a
                // conditional legacy activation callback into an unconditional
                // NeoForge interaction override.
                if instructions.iter().any(|instruction| {
                    matches!(instruction.opcode, 0x99..=0xab | 0xc6 | 0xc7)
                }) {
                    return false;
                }
                instructions.iter().any(|instruction| {
                    if !matches!(instruction.opcode, 0xb6..=0xb9) || instruction.operands.len() < 2 {
                        return false;
                    }
                    let index = u16::from_be_bytes([instruction.operands[0], instruction.operands[1]]);
                    class.member_reference(index)
                        .is_some_and(|(_, name, _)| matches!(name.as_str(), "openGui" | "func_71030_a"))
                })
            })
    };

    let on_item_use_first = invokes_open_gui("onItemUseFirst");
    let on_item_use = invokes_open_gui("onItemUse");
    match (on_item_use_first, on_item_use) {
        (true, false) => Some("onItemUseFirst"),
        (false, true) => Some("onItemUse"),
        _ => None,
    }
}

fn item_gui_block_use_callback(item: &ItemRecord) -> Option<&'static str> {
    let source = crate::source::java::strip_java_comments(&item.source_text);
    let on_item_use_first = source_item_gui_callback_opens_gui(&source, "onItemUseFirst");
    let on_item_use = source_item_gui_callback_opens_gui(&source, "onItemUse");
    match (on_item_use_first, on_item_use) {
        (true, false) => Some("onItemUseFirst"),
        (false, true) => Some("onItemUse"),
        (true, true) => None,
        (false, false) => compiled_item_gui_callback(&item.source_path),
    }
}

pub(super) fn generate_items_java(
    package: &str,
    _mod_id: &str,
    items: &[ItemRecord],
    tools: &[ToolRecord],
    blocks: &[BlockRecord],
    armors: &[ArmorSetRecord],
    projectiles: &[ProjectileRecord],
    item_actions: &[LegacyItemActionPlan],
    raw_cube_pickups: &[NativeRawCubePickupPlan],
    max_health_attack_items: &[crate::conversion::combat::plan::NativeMaxHealthAttackItemRule],
    guis: &[NativeGuiPlan],
) -> String {
    let mut body = format!(r#"package {package}.registry;

import {package}.NeoForgeMod;
import net.minecraft.world.item.BlockItem;
import net.minecraft.world.item.Item;
import net.neoforged.bus.api.IEventBus;
import net.neoforged.neoforge.registries.DeferredItem;
import net.neoforged.neoforge.registries.DeferredRegister;
"#);
    if !raw_cube_pickups.is_empty() {
        body.push_str(&format!("import {package}.item.RawCubeItem;\n"));
        body.push_str("import java.util.List;\n");
        body.push_str("import net.minecraft.ChatFormatting;\n");
        body.push_str("import net.minecraft.network.chat.Component;\n");
    }
    if items.iter().any(|item| item.food.is_some()) {
        body.push_str("import net.minecraft.world.food.FoodProperties;\n");
    }
    if items.iter().any(|item| item.food.as_ref().is_some_and(|food| !food.effects.is_empty())) {
        body.push_str("import net.minecraft.world.effect.MobEffectInstance;\n");
        body.push_str("import net.minecraft.world.effect.MobEffects;\n");
    }
    if items.iter().any(|item| item.rarity.is_some()) {
        body.push_str("import net.minecraft.world.item.Rarity;\n");
    }
    if items.iter().any(|item| item.craft_remainder.is_some()) {
        body.push_str("import net.minecraft.world.item.Items;\n");
    }
    if !armors.is_empty() {
        body.push_str("import net.minecraft.world.item.ArmorItem;\n");
        body.push_str(&format!("import {package}.registry.ModArmorMaterials;\n"));
    }
    let tiered_tools = tools.iter().any(|tool| matches!(tool.kind.as_str(), "Sword" | "Axe" | "Pickaxe" | "Shovel" | "Hoe"));
    if tiered_tools {
        body.push_str("import net.minecraft.world.item.SwordItem;\n");
        body.push_str("import net.minecraft.world.item.AxeItem;\n");
        body.push_str("import net.minecraft.world.item.PickaxeItem;\n");
        body.push_str("import net.minecraft.world.item.ShovelItem;\n");
        body.push_str("import net.minecraft.world.item.HoeItem;\n");
    }
    if tools.iter().any(|tool| tool.kind == "Bow") {
        body.push_str("import net.minecraft.world.item.BowItem;\n");
        if tools.iter().any(|tool| tool.kind == "Bow" && tool.class_name.to_ascii_lowercase().contains("crossbow")) {
            body.push_str("import net.minecraft.world.item.CrossbowItem;\n");
        }
    }
    if tools.iter().any(|tool| tool.kind == "Fishing Rod") {
        body.push_str("import net.minecraft.world.item.FishingRodItem;\n");
    }
    if tools.iter().any(|tool| tool.kind == "Shears") {
        body.push_str("import net.minecraft.world.item.ShearsItem;\n");
    }
    let item_gui_plans = guis.iter().filter(|gui| !gui.associated_items.is_empty()).collect::<Vec<_>>();
    if !item_gui_plans.is_empty() {
        body.push_str("import net.minecraft.world.InteractionHand;\n");
        body.push_str("import net.minecraft.world.InteractionResultHolder;\n");
        body.push_str("import net.minecraft.world.InteractionResult;\n");
        body.push_str("import net.minecraft.world.item.context.UseOnContext;\n");
        body.push_str("import net.minecraft.world.entity.player.Player;\n");
        body.push_str("import net.minecraft.server.level.ServerPlayer;\n");
        body.push_str("import net.minecraft.world.item.ItemStack;\n");
        body.push_str("import net.minecraft.world.level.Level;\n");

        body.push_str("import net.minecraft.world.SimpleMenuProvider;\n");
        body.push_str("import net.minecraft.world.inventory.ContainerLevelAccess;\n");
        body.push_str("import net.minecraft.network.chat.Component;\n");
        if items.iter().any(|item| item_gui_plans.iter().any(|gui| gui.associated_items.contains(&item.id)) && !item.lore.is_empty()) {
            body.push_str("import java.util.List;\n");
        }
    }
    if tiered_tools {
        body.push_str(&format!("import {package}.registry.ModToolTiers;\n"));
    }
    body.push_str(r#"
public final class ModItems {
    public static final DeferredRegister.Items ITEMS = DeferredRegister.createItems(NeoForgeMod.MOD_ID);
"#);
    for item in items {
        let field = java_field_name(&item.id, "ITEM");
        let properties = item_properties_java(item);
        if let Some(block) = blocks.iter().find(|block| super::cake_block::placing_item_id(block) == Some(item.id.as_str())) {
            let block_field = java_field_name(&block.id, "BLOCK");
            body.push_str(&format!(
                "    public static final DeferredItem<Item> {field} = ITEMS.register(\"{id}\", () -> new BlockItem(ModBlocks.{block_field}.get(), {properties}));\n",
                id = item.id
            ));
            continue;
        }
        if raw_cube_pickups.iter().any(|pickup| pickup.item_ids.contains(&item.id)) {
            let components: Vec<String> = item.lore.iter()
                .flat_map(|line| lore_component_expressions(line))
                .collect();
            let lore_expression = if components.is_empty() {
                "List.of()".to_owned()
            } else {
                format!("List.of({})", components.join(", "))
            };
            body.push_str(&format!(
                "    public static final DeferredItem<RawCubeItem> {field} = ITEMS.register(\"{id}\", () -> new RawCubeItem({properties}, \"{id}\", {lore_expression}));\n",
                id = item.id
            ));
            continue;
        }

        if recover_stack_limit_override(&item.source_text).is_some() {
            let class_name = stack_limit_item_class_name(&item.id);
            body.push_str(&format!(
                "    public static final DeferredItem<{package}.item.{class_name}> {field} = ITEMS.register(\"{id}\", () -> new {package}.item.{class_name}({properties}));\n",
                id = item.id
            ));
            continue;
        }
        if let Some(rule) = max_health_attack_items.iter().find(|rule| rule.registry_name == item.id) {
            let class_name = max_health_attack_item_class_name(&item.id);
            body.push_str(&format!(
                "    public static final DeferredItem<{package}.item.{class_name}> {field} = ITEMS.register(\"{id}\", () -> new {package}.item.{class_name}({properties}));\n",
                id = item.id,
                properties = properties
            ));
            continue;
        }
        if item.projectile_entity.is_none()
            && item_actions.iter().any(|action| action.registry_name == item.id && !action.use_routes.is_empty()) {
            let class_name = legacy_action_item_class_name(&item.id);
            body.push_str(&format!(
                "    public static final DeferredItem<{package}.item.{class_name}> {field} = ITEMS.register(\"{id}\", () -> new {package}.item.{class_name}({properties}));\n",
                id = item.id
            ));
            continue;
        }
        if let Some(projectile_id) = item.projectile_entity.as_deref() {
            if projectiles.iter().any(|projectile| projectile.id == projectile_id) {
                let class_name = projectile_launcher_class(&item.id);
                body.push_str(&format!(
                    "    public static final DeferredItem<{package}.item.{class_name}> {field} = ITEMS.register(\"{id}\", () -> new {package}.item.{class_name}({properties}));\n",
                    id = item.id,
                    properties = properties
                ));
                continue;
            }
        }
        if let Some(gui) = item_gui_plans.iter().find(|gui| gui.associated_items.iter().any(|item_id| item_id == &item.id)) {
            let menu_class = super::gui_emit::generated_gui_menu_class(gui);
            let slot_count = super::gui_emit::generated_gui_slot_count(gui);
            let mut activation_guard = String::new();
            let backing = if let Some(potion_plan) = gui.item_potion_effects.as_ref() {
                activation_guard.push_str(&format!(
                    "        if (!player.getItemInHand(hand).is(ModItems.{field}.get())) return InteractionResultHolder.pass(stack);\n",
                    field = field
                ));
                format!(
                    "new ModMenus.ItemPotionEffectContainer(player.getItemInHand(hand), inventory, {}, {}, {}, {}, net.minecraft.resources.ResourceLocation.fromNamespaceAndPath({}, {}))",
                    serde_json::to_string(&potion_plan.effect_list_tag).unwrap(),
                    serde_json::to_string(&potion_plan.capacity_tag).unwrap(),
                    potion_plan.default_capacity,
                    potion_plan.upgraded_capacity,
                    serde_json::to_string(_mod_id).unwrap(),
                    serde_json::to_string(&potion_plan.capacity_upgrade_item_id).unwrap()
                )
            } else {
                format!(
                    "new ModMenus.ItemBackedContainer(stack, inventory, {slot_count}, level.registryAccess(), {data_key})",
                    slot_count = slot_count,
                    data_key = serde_json::to_string(&format!("modport_gui_{}", gui.key)).unwrap()
                )
            };
            if gui.requires_sneaking {
                activation_guard.push_str("        if (!player.isCrouching()) return InteractionResultHolder.pass(stack);\n");
            } else if gui.requires_not_sneaking {
                activation_guard.push_str("        if (player.isCrouching()) return InteractionResultHolder.pass(stack);\n");
            }
            let lore = item.lore.iter()
                .flat_map(|line| lore_component_expressions(line))
                .collect::<Vec<_>>();
            let block_use_override = if let Some(callback) = item_gui_block_use_callback(item) {
                let (callback_signature, stack_binding) = if callback == "onItemUseFirst" {
                    ("onItemUseFirst(ItemStack stack, UseOnContext context)", "")
                } else {
                    ("useOn(UseOnContext context)", "            ItemStack stack = context.getItemInHand();\n")
                };
                let guard = if gui.requires_sneaking {
                    "        if (!player.isCrouching()) return InteractionResult.PASS;\n"
                } else if gui.requires_not_sneaking {
                    "        if (player.isCrouching()) return InteractionResult.PASS;\n"
                } else {
                    ""
                };
                let backing = if let Some(potion_plan) = gui.item_potion_effects.as_ref() {
                    format!(
                        "new ModMenus.ItemPotionEffectContainer(stack, player.getInventory(), {}, {}, {}, {}, net.minecraft.resources.ResourceLocation.fromNamespaceAndPath({}, {}))",
                        serde_json::to_string(&potion_plan.effect_list_tag).unwrap(),
                        serde_json::to_string(&potion_plan.capacity_tag).unwrap(),
                        potion_plan.default_capacity,
                        potion_plan.upgraded_capacity,
                        serde_json::to_string(_mod_id).unwrap(),
                        serde_json::to_string(&potion_plan.capacity_upgrade_item_id).unwrap()
                    )
                } else {
                    format!(
                        "new ModMenus.ItemBackedContainer(stack, player.getInventory(), {slot_count}, level.registryAccess(), {data_key})",
                        slot_count = slot_count,
                        data_key = serde_json::to_string(&format!("modport_gui_{}", gui.key)).unwrap()
                    )
                };
                format!(
                    "\n        @Override\n        public InteractionResult {callback_signature} {{\n            Player player = context.getPlayer();\n            if (player == null) return InteractionResult.PASS;\n            Level level = context.getLevel();\n{stack_binding}{guard}            if (!level.isClientSide() && player instanceof ServerPlayer serverPlayer) {{\n                serverPlayer.openMenu(new SimpleMenuProvider((menuId, inventory, ignored) -> new ModMenus.{menu_class}(menuId, player.getInventory(), {backing}, ContainerLevelAccess.NULL), Component.translatable(\"container.{mod_id}.{key}\")));\n            }}\n            return InteractionResult.sidedSuccess(level.isClientSide());\n        }}\n",
                    callback_signature = callback_signature,
                    stack_binding = stack_binding,
                    guard = guard,
                    menu_class = menu_class,
                    backing = backing,
                    mod_id = _mod_id,
                    key = gui.key
                )
            } else {
                String::new()
            };
            let tooltip_override = if lore.is_empty() {
                String::new()
            } else {
                format!("\n    @Override\n    public void appendHoverText(ItemStack stack, Item.TooltipContext context, List<Component> tooltipComponents, net.minecraft.world.item.TooltipFlag tooltipFlag) {{\n        super.appendHoverText(stack, context, tooltipComponents, tooltipFlag);\n        tooltipComponents.addAll(List.of({}));\n    }}\n", lore.join(", "))
            };
            body.push_str(&format!(
                "    public static final DeferredItem<Item> {field} = ITEMS.register(\"{id}\", () -> new Item({properties}) {{\n        @Override\n        public InteractionResultHolder<ItemStack> use(Level level, Player player, InteractionHand hand) {{\n            ItemStack stack = player.getItemInHand(hand);\n{activation_guard}            if (!level.isClientSide() && player instanceof ServerPlayer serverPlayer) {{\n                serverPlayer.openMenu(new SimpleMenuProvider((menuId, inventory, ignored) -> new ModMenus.{menu_class}(menuId, inventory, {backing}, ContainerLevelAccess.NULL), Component.translatable(\"container.{mod_id}.{key}\")));\n            }}\n            return InteractionResultHolder.sidedSuccess(stack, level.isClientSide());\n        }}{block_use_override}{tooltip_override}    }});\n",
                field = field,
                id = item.id,
                properties = properties,
                activation_guard = activation_guard,
                menu_class = menu_class,
                backing = backing,
                mod_id = _mod_id,
                key = gui.key,
                block_use_override = block_use_override,
                tooltip_override = tooltip_override
            ));
            continue;
        }
        if item.lore.is_empty() {
            body.push_str(&format!(
                "    public static final DeferredItem<Item> {field} = ITEMS.registerSimpleItem(\"{id}\", {properties});\n",
                id = item.id,
                properties = properties
            ));
        } else {
            let class_name = lore_class_name(&item.id);
            body.push_str(&format!(
                "    public static final DeferredItem<{package}.item.{class_name}> {field} = ITEMS.register(\"{id}\", () -> new {package}.item.{class_name}({properties}));\n",
                id = item.id,
                properties = properties
            ));
        }
    }
    for tool in tools {
        body.push_str(&generate_tool_registration(tool, package, item_actions, max_health_attack_items, projectiles));
    }
    for block in blocks {
        if super::cake_block::placing_item_id(block).is_some() { continue; }
        let field = java_field_name(&block.id, "BLOCK_ITEM");
        let block_field = java_field_name(&block.id, "BLOCK");
        body.push_str(&format!(
            r#"    public static final DeferredItem<BlockItem> {field} = ITEMS.register("{id}", () -> new BlockItem(ModBlocks.{block_field}.get(), new Item.Properties()));
"#,
            id = block.id
        ));
    }
    let unbreakable_armor_suffix = |armor: &ArmorSetRecord| if armor.unbreakable { UNBREAKABLE_COMPONENT } else { "" };
    for armor in armors {
        let material_field = java_field_name(&armor.material_id, "ARMOR_MATERIAL");
        let unbreakable_component = unbreakable_armor_suffix(armor);
        for piece in &armor.pieces {
            let field = java_field_name(&piece.id, "ARMOR");
            let item_type = armor_item_type(&piece.part);
            if piece.generated_model_class.is_some() || !piece.lore.is_empty() {
                let class_name = if piece.generated_model_class.is_some() {
                    custom_armor_item_class_name(&piece.id)
                } else {
                    lore_class_name(&piece.id)
                };
                body.push_str(&format!(
                    "    public static final DeferredItem<{package}.item.{class_name}> {field} = ITEMS.register(\"{id}\", () -> new {package}.item.{class_name}(ModArmorMaterials.{material_field}, ArmorItem.Type.{item_type}, new Item.Properties().stacksTo(1).durability({durability}){unbreakable_component}));\n",
                    id = piece.id, durability = piece.durability
                ));
            } else {
                body.push_str(&format!(
                    r#"    public static final DeferredItem<ArmorItem> {field} = ITEMS.register("{id}", () -> new ArmorItem(
        ModArmorMaterials.{material_field},
        ArmorItem.Type.{item_type},
        new Item.Properties().stacksTo(1).durability({durability}){unbreakable_component}
    ));
"#,
                    id = piece.id,
                    durability = piece.durability
                ));
            }
        }
    }
    body.push_str(r#"
    private ModItems() {}

    public static void register(IEventBus modEventBus) {
        ITEMS.register(modEventBus);
    }
}
"#);
    body
}

pub(super) fn food_properties_java(food: &FoodRecord) -> String {
    let mut builder = format!(
        "new FoodProperties.Builder().nutrition({}).saturationModifier({}F)",
        food.nutrition, food.saturation
    );
    if food.always_edible { builder.push_str(".alwaysEdible()"); }
    if food.fast { builder.push_str(".fast()"); }
    for effect in &food.effects {
        builder.push_str(&format!(
            ".effect(() -> new MobEffectInstance(MobEffects.{}, {}, {}), {}F)",
            effect.effect, effect.duration_ticks, effect.amplifier, effect.probability
        ));
    }
    builder.push_str(".build()");
    builder
}

pub(super) fn item_properties_java(item: &ItemRecord) -> String {
    let mut properties = if let Some(durability) = item.durability {
        format!("new Item.Properties().durability({durability})")
    } else {
        format!("new Item.Properties().stacksTo({})", item.stack_size)
    };
    if let Some(food) = &item.food {
        properties.push_str(&format!(".food({})", food_properties_java(food)));
    }
    if let Some(rarity) = &item.rarity {
        properties.push_str(&format!(".rarity(Rarity.{rarity})"));
    }
    if item.fire_resistant {
        properties.push_str(".fireResistant()");
    }
    if let Some(remainder) = &item.craft_remainder {
        properties.push_str(&format!(".craftRemainder(Items.{remainder})"));
    }
    if item.no_repair {
        properties.push_str(".setNoRepair()");
    }
    properties
}

#[cfg(test)]
mod stack_size_helper_tests {
    use super::{generate_stack_limit_item_java, stack_size_helper_java};
    use crate::conversion::items::stack_size::StackLimitOverride;
    use std::collections::BTreeSet;

    #[test]
    fn emits_item_damage_setter_through_neoforge_item_extension() {
        let helper = stack_size_helper_java("legacyStackSetItemDamage")
            .expect("legacy damage setter helper");
        assert!(helper.contains("stack.getItem().setDamage(stack, damage)"));
        assert!(!helper.contains("stack.setDamageValue"));
    }

    #[test]
    fn emits_null_preserving_custom_tag_copy_helper() {
        let helper = stack_size_helper_java("legacyGetTagCompound")
            .expect("legacy nullable custom tag helper");
        assert!(helper.contains("customData == null ? null : customData.copyTag()"));
        assert!(!helper.contains("CustomData.EMPTY"));
    }

    #[test]
    fn includes_null_preserving_custom_tag_helper_in_generated_stack_limit_class() {
        let mut helper_methods = BTreeSet::new();
        helper_methods.insert("legacyGetTagCompound");
        let stack_limit = StackLimitOverride {
            parameter_name: "stack".to_owned(),
            body: "return legacyGetTagCompound(stack) == null ? 0 : 64;".to_owned(),
            helper_methods,
            rewritten_fields: 0,
            rewritten_methods: 1,
        };
        let generated = generate_stack_limit_item_java(
            "com.example",
            "StackLimitItem",
            "Item",
            "Item.Properties properties",
            "super(properties);",
            &stack_limit,
        );
        assert!(generated.contains("private static net.minecraft.nbt.CompoundTag legacyGetTagCompound"));
        assert!(generated.contains("customData == null ? null : customData.copyTag()"));
    }

    #[test]
    fn includes_item_damage_setter_helper_in_generated_stack_limit_class() {
        let mut helper_methods = BTreeSet::new();
        helper_methods.insert("legacyStackSetItemDamage");
        let stack_limit = StackLimitOverride {
            parameter_name: "stack".to_owned(),
            body: "return stack.getCount() > 0 ? 16 : 64;".to_owned(),
            helper_methods,
            rewritten_fields: 0,
            rewritten_methods: 1,
        };
        let generated = generate_stack_limit_item_java(
            "com.example",
            "StackLimitItem",
            "Item",
            "Item.Properties properties",
            "super(properties);",
            &stack_limit,
        );
        assert!(generated.contains("private static void legacyStackSetItemDamage"));
        assert!(generated.contains("stack.getItem().setDamage(stack, damage)"));
    }
}

