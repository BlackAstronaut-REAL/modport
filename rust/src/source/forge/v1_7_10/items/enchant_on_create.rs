//! Items that enchant themselves when crafted.
//!
//! 1.7.10 items override `onCreated(ItemStack, World, EntityPlayer)` and call
//! `stack.addEnchantment(Enchantment.x, level)`. NeoForge 1.21 has no such hook and enchantments are
//! registry-backed, so the calls are read from the bytecode and replayed from the item-crafted event.

use std::{collections::BTreeMap, fs, path::Path};

use anyhow::{Context, Result};

use crate::{bytecode::decode_instructions, discovery::compiled_registry::CompiledRegistryIndex};

fn simple(name: &str) -> &str { name.rsplit(['/', '.']).next().unwrap_or(name) }

/// 1.7.10 `Enchantment` static fields (SRG) to 1.21 enchantment ids.
fn enchantment_id(field: &str) -> Option<&'static str> {
    Some(match field {
        "field_77356_a" => "protection", "field_77329_d" => "fire_protection", "field_77328_g" => "feather_falling",
        "field_77327_f" => "blast_protection", "field_77330_e" => "projectile_protection", "field_77341_i" => "respiration",
        "field_77340_h" => "aqua_affinity", "field_92091_k" => "thorns", "field_77338_j" => "sharpness",
        "field_77339_k" => "smite", "field_77336_l" => "bane_of_arthropods", "field_77337_m" => "knockback",
        "field_77334_n" => "fire_aspect", "field_77335_o" => "looting", "field_77349_p" => "efficiency",
        "field_77348_q" => "silk_touch", "field_77347_r" => "unbreaking", "field_77346_s" => "fortune",
        "field_77345_t" => "power", "field_77344_u" => "punch", "field_77343_v" => "flame", "field_77342_w" => "infinity",
        "field_151370_z" => "luck_of_the_sea", "field_151369_A" => "lure",
        _ => return None,
    })
}

/// Item registry name -> `(enchantment id, level)` replayed when it is crafted.
pub fn scan(index: &CompiledRegistryIndex) -> BTreeMap<String, Vec<(&'static str, i32)>> {
    let mut by_class: BTreeMap<String, Vec<(&'static str, i32)>> = BTreeMap::new();
    for class in index.parsed_classes.values() {
        let Some(name) = class.this_name() else { continue };
        for method in class.methods.iter().filter(|m| m.name == "func_77622_d") {
            let Some(code) = &method.code else { continue };
            let Ok(ins) = decode_instructions(&code.code) else { continue };
            for (n, call) in ins.iter().enumerate() {
                if call.opcode != 0xb6 || n < 2 { continue; }
                let Some((_, callee, _)) = class.member_reference(u16::from_be_bytes([call.operands[0], call.operands[1]])) else { continue };
                if callee != "func_77966_a" { continue; }
                let (f, l) = (&ins[n - 2], &ins[n - 1]);
                if f.opcode != 0xb2 { continue; }
                let level = match l.opcode {
                    0x02..=0x08 => l.opcode as i32 - 3,
                    0x10 => l.operands.first().map(|b| *b as i8 as i32).unwrap_or(1),
                    _ => continue,
                };
                let Some((_, field, _)) = class.member_reference(u16::from_be_bytes([f.operands[0], f.operands[1]])) else { continue };
                if let Some(id) = enchantment_id(&field) {
                    let list = by_class.entry(simple(name).to_owned()).or_default();
                    if !list.iter().any(|(e, _)| *e == id) { list.push((id, level)); }
                }
            }
        }
    }
    let mut out = BTreeMap::new();
    for (class, list) in by_class {
        for registry in index.registries.get(&class).into_iter().flatten() {
            out.insert(registry.clone(), list.clone());
        }
    }
    out
}

pub fn write_enchant_on_create(output_root: &Path, package: &str, mod_id: &str, index: &CompiledRegistryIndex) -> Result<Vec<String>> {
    let entries = scan(index);
    if entries.is_empty() { return Ok(Vec::new()); }
    let mut table = String::new();
    for (registry, list) in &entries {
        let items: Vec<String> = list.iter().map(|(e, l)| format!("new Entry(Enchantments.{}, {l})", e.to_ascii_uppercase())).collect();
        table.push_str(&format!("        ENCHANTS.put(\"{registry}\", java.util.List.of({}));\n", items.join(", ")));
    }
    let java = format!(r#"package {package}.registry;

import java.util.HashMap;
import java.util.Map;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.ResourceKey;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.enchantment.Enchantment;
import net.minecraft.world.item.enchantment.Enchantments;
import net.neoforged.neoforge.common.NeoForge;
import net.minecraft.core.component.DataComponents;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.component.CustomData;
import net.neoforged.neoforge.event.entity.player.PlayerEvent;
import net.neoforged.neoforge.event.tick.PlayerTickEvent;

/**
 * Enchantments the legacy items gave themselves in `onCreated`, applied when the item is crafted and,
 * once per stack, whenever a player holds one that never got them (loot, creative, commands, other recipes).
 */
public final class LegacyCraftEnchants {{
    private record Entry(ResourceKey<Enchantment> key, int level) {{}}

    private static final Map<String, java.util.List<Entry>> ENCHANTS = new HashMap<>();

    static {{
{table}    }}

    private LegacyCraftEnchants() {{}}

    public static void register() {{
        NeoForge.EVENT_BUS.addListener(LegacyCraftEnchants::onCrafted);
        NeoForge.EVENT_BUS.addListener(LegacyCraftEnchants::onPlayerTick);
    }}

    private static void onCrafted(PlayerEvent.ItemCraftedEvent event) {{
        apply(event.getEntity(), event.getCrafting());
    }}

    private static void onPlayerTick(PlayerTickEvent.Post event) {{
        Player player = event.getEntity();
        if (player.level().isClientSide || player.tickCount % 10 != 0) return;
        var inventory = player.getInventory();
        for (int slot = 0; slot < inventory.getContainerSize(); slot++) {{
            apply(player, inventory.getItem(slot));
        }}
    }}

    private static void apply(Player player, ItemStack stack) {{
        if (stack.isEmpty()) return;
        var id = BuiltInRegistries.ITEM.getKey(stack.getItem());
        if (!"{mod_id}".equals(id.getNamespace())) return;
        var entries = ENCHANTS.get(id.getPath());
        if (entries == null) return;
        if (stack.getOrDefault(DataComponents.CUSTOM_DATA, CustomData.EMPTY).contains("modport_enchanted")) return;
        var lookup = player.level().registryAccess().lookupOrThrow(Registries.ENCHANTMENT);
        for (Entry entry : entries) {{
            lookup.get(entry.key()).ifPresent(holder -> stack.enchant(holder, entry.level()));
        }}
        CustomData.update(DataComponents.CUSTOM_DATA, stack, tag -> tag.putBoolean("modport_enchanted", true));
    }}
}}
"#);
    let root = output_root.join("src/main/java").join(package.replace('.', "/"));
    fs::write(root.join("registry/LegacyCraftEnchants.java"), java).context("writing LegacyCraftEnchants.java")?;
    let entry_path = root.join("NeoForgeMod.java");
    let mut entry = fs::read_to_string(&entry_path)?;
    // The constructor may already have been widened to take the ModContainer, so match any parameter list.
    if !entry.contains("LegacyCraftEnchants.register();") {
        if let Some(found) = crate::parsing::regex_cache::cached_regex(r"public NeoForgeMod\([^)]*\) \{")?.find(&entry) {
            let end = found.end();
            entry.insert_str(end, &format!("\n        {package}.registry.LegacyCraftEnchants.register();"));
            fs::write(&entry_path, entry)?;
        }
    }
    let rel = package.replace('.', "/");
    Ok(vec![format!("src/main/java/{rel}/registry/LegacyCraftEnchants.java"), format!("src/main/java/{rel}/NeoForgeMod.java")])
}
