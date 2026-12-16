//! Mob death drops from decompiled 1.7.10 `dropFewItems` (`func_70628_a`) bodies.
//!
//! Loops, `nextInt` chances, `switch` tables and random enchantments are all plain Java, so the body is carried over
//! as Java: item expressions become registry-id lookups through a generated `LegacyDrops` helper and the random source
//! becomes the mob's own. Bodies that use anything else (other entity state, helpers) are skipped, not guessed.

use std::{collections::BTreeMap, fs, path::{Path, PathBuf}};

use anyhow::Result;
use regex::Regex;

use crate::legacy_recipes::{build_resolver, registration_texts, Resolver};

const ENCHANTMENTS: &[(&str, &str)] = &[
    ("field_77332_c", "protection"), ("field_77329_d", "fire_protection"), ("field_77330_e", "feather_falling"),
    ("field_77327_f", "blast_protection"), ("field_77328_g", "projectile_protection"), ("field_77340_h", "respiration"),
    ("field_77341_i", "aqua_affinity"), ("field_77338_j", "sharpness"), ("field_77339_k", "smite"),
    ("field_77336_l", "bane_of_arthropods"), ("field_77337_m", "knockback"), ("field_77334_n", "fire_aspect"),
    ("field_77335_o", "looting"), ("field_77349_p", "efficiency"), ("field_77348_q", "silk_touch"),
    ("field_77347_r", "unbreaking"), ("field_77346_s", "fortune"), ("field_77345_t", "power"),
    ("field_77344_u", "punch"), ("field_77343_v", "flame"), ("field_77342_w", "infinity"),
];

fn matching_close(text: &str, open: usize, open_ch: char, close_ch: char) -> Option<usize> {
    let mut depth = 0i32;
    for (i, c) in text[open..].char_indices() {
        if c == open_ch { depth += 1; } else if c == close_ch { depth -= 1; if depth == 0 { return Some(open + i); } }
    }
    None
}

fn split_args(args: &str) -> Vec<String> {
    let (mut out, mut depth, mut start) = (Vec::new(), 0i32, 0usize);
    for (i, c) in args.char_indices() {
        match c { '(' | '{' | '[' => depth += 1, ')' | '}' | ']' => depth -= 1,
            ',' if depth == 0 => { out.push(args[start..i].trim().to_owned()); start = i + 1; } _ => {} }
    }
    out.push(args[start..].trim().to_owned());
    out
}

fn convert(body: &str, resolver: &Resolver, tameable: bool, class_source: &str) -> Option<String> {
    let mut text = body.replace("this.field_70170_p.field_73012_v", "this.getRandom()").replace("this.field_70146_Z", "this.getRandom()")
        .replace("this.func_70631_g_()", "this.isBaby()");
    if tameable { text = text.replace("this.func_70909_n()", "this.isTame()"); }
    text = text.replace("OreSpawnMain.OreSpawnRand", "this.getRandom()");
    // BandP: its stolen-item inventory is not ported; the default variant (getWhat() == 0) is assumed.
    while let Some(pos) = text.find("this.MymainInventory.length") {
        let for_start = text[..pos].rfind("for(")?;
        let open = text[pos..].find('{').map(|i| pos + i)?;
        let close = matching_close(&text, open, '{', '}')?;
        text.replace_range(for_start..=close, "");
    }
    text = text.replace("this.getWhat() == 0", "true");
    // Particle effects have no drop meaning.
    while let Some(pos) = text.find("this.field_70170_p.func_72869_a(") {
        let open = pos + "this.field_70170_p.func_72869_a".len();
        let close = matching_close(&text, open, '(', ')')?;
        let end = text[close..].find(';').map(|i| close + i + 1)?;
        text.replace_range(pos..end, "");
    }
    text = text.replace("spawnCreature(this.field_70170_p, ", "LegacyDrops.spawn(this, ")
        .replace("this.field_70165_t", "this.getX()").replace("this.field_70163_u", "this.getY()").replace("this.field_70161_v", "this.getZ()");
    text = Regex::new(r"this\.get\w+Scale\(\)").ok()?.replace_all(&text, "1.0F").into_owned();
    text = text.replace("this.dropEnchantedGoldenApple();", "LegacyDrops.drop(this, \"minecraft:enchanted_golden_apple\", 1);");
    // new EntityItem(golden apple, damage 1) spawned by hand.
    let golden = Regex::new(r"EntityItem \w+ = null;\s*\w+ = new ItemStack\(Items\.field_151153_ao, 1, 1\);\s*\w+ = new EntityItem\([^;]*\);\s*if \(\w+ != null\) \{\s*this\.field_70170_p\.func_72838_d\(\w+\);\s*\}").ok()?;
    text = golden.replace_all(&text, "LegacyDrops.drop(this, \"minecraft:enchanted_golden_apple\", 1);").into_owned();
    // Equipment hand-backs of tamed companions: the port's own equipment drops cover these.
    for needle in ["if (this.func_70909_n()) {", "if (this.isTame()) {"] {
        let mut from = 0usize;
        while let Some(rel) = text[from..].find(needle) {
            let pos = from + rel;
            let open = pos + (needle.len() - 1);
            let Some(close) = matching_close(&text, open, '{', '}') else { break };
            if text[open..close].contains("getCurrentEquippedItem") {
                text.replace_range(pos..=close, "if (this.isTame()) { LegacyDrops.dropEquipment(this); }");
                from = pos + 1;
            } else {
                from = close;
            }
        }
    }
    // Random picks across the whole item and block registries.
    if let Some(pos) = text.find("Iterator ilist = Item.field_150901_e.iterator();") {
        text.truncate(pos);
        text.push_str("LegacyDrops.randomItems(this, 150, false);\nLegacyDrops.randomItems(this, 150, true);\n");
    }
    // Overridden drop-item getter: inline its return expression.
    if text.contains("this.func_146068_u()") {
        let getter = Regex::new(r"func_146068_u\(\)\s*\{\s*return ([^;]+);").ok()?;
        let expr = getter.captures(class_source)?[1].replace("this.field_70170_p.field_73012_v", "this.getRandom()");
        text = text.replace("this.func_146068_u()", &format!("({expr})"));
    }
    // Local variables that hold an item: carried as registry ids.
    let resolve_expr = |expr: &str| -> Option<String> {
        let expr = expr.trim().trim_start_matches('(').trim_end_matches(')').trim();
        if expr == "null" { return Some("null".to_owned()); }
        let resolve_one = |e: &str| -> Option<String> {
            let (id, _, tag) = resolver.resolve(e.trim().trim_start_matches('(').trim_end_matches(')'))?;
            if tag { None } else { Some(format!("\"{id}\"")) }
        };
        if let Some((cond, rest)) = expr.split_once(" ? ") {
            let (a, b) = rest.split_once(" : ")?;
            return Some(format!("({cond}) ? {} : {}", resolve_one(a)?, resolve_one(b)?));
        }
        resolve_one(expr)
    };
    let mut item_vars: Vec<String> = Vec::new();
    let decl = Regex::new(r"\b(?:Item|Block)\s+(\w+)\s*=\s*([^;]+);").ok()?;
    let mut declared = String::new();
    let mut last = 0usize;
    for c in decl.captures_iter(&text) {
        let whole = c.get(0)?;
        let Some(value) = resolve_expr(&c[2]) else {
            if std::env::var_os("MODPORT_DROP_DEBUG").is_some() { eprintln!("DROP-WHY unresolved item variable {}", &c[2]); }
            return None;
        };
        declared.push_str(&text[last..whole.start()]);
        declared.push_str(&format!("String {} = {};", &c[1], value));
        item_vars.push(c[1].to_owned());
        last = whole.end();
    }
    declared.push_str(&text[last..]);
    text = declared;
    for name in &item_vars {
        let assign = Regex::new(&format!(r"(?m)^(\s*){}\s*=\s*([^;=]+);", regex::escape(name))).ok()?;
        let mut failed = false;
        text = assign.replace_all(&text, |c: &regex::Captures| match resolve_expr(&c[2]) {
            Some(v) => format!("{}{} = {};", &c[1], name, v),
            None => { failed = true; String::new() }
        }).into_owned();
        if failed { return None; }
    }
    let super_call = Regex::new(r"super\.func_70628_a\([^)]*\)\s*;").ok()?;
    text = super_call.replace_all(&text, "").into_owned();
    for needle in ["this.dropItemRand(", "this.func_145779_a("] {
        while let Some(pos) = text.find(needle) {
            let open = pos + needle.len() - 1;
            let close = matching_close(&text, open, '(', ')')?;
            let args = split_args(&text[open + 1..close]);
            if args.len() != 2 { return None; }
            let replacement = if item_vars.contains(&args[0]) {
                format!("LegacyDrops.drop(this, {}, {})", args[0], args[1])
            } else {
                let Some((id, _, tag)) = resolver.resolve(&args[0]) else {
                    if std::env::var_os("MODPORT_DROP_DEBUG").is_some() { eprintln!("DROP-WHY unresolved item {}", args[0]); }
                    return None;
                };
                if tag { return None; }
                format!("LegacyDrops.drop(this, \"{id}\", {})", args[1])
            };
            text.replace_range(pos..=close, &replacement);
        }
    }
    let enchant = Regex::new(r"(\w+)\.func_77966_a\(Enchantment\.(field_\w+),").ok()?;
    let mut failed = false;
    text = enchant.replace_all(&text, |c: &regex::Captures| {
        match ENCHANTMENTS.iter().find(|(srg, _)| *srg == &c[2]) {
            Some((_, name)) => format!("LegacyDrops.enchant(this, {}, \"{name}\",", &c[1]),
            None => { failed = true; String::new() }
        }
    }).into_owned();
    if failed { return None; }
    text = Regex::new(r"\bItemStack\b").ok()?.replace_all(&text, "net.minecraft.world.item.ItemStack").into_owned();
    // Switch cases share one scope: give repeated local ItemStack declarations unique names.
    {
        let decl = Regex::new(r"net\.minecraft\.world\.item\.ItemStack (\w+) = ").ok()?;
        let mut seen: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
        let mut out = String::new();
        let mut last = 0usize;
        let mut current: Option<(String, String)> = None; // (old, new) name for the active segment
        let positions: Vec<(usize, usize, String)> = decl.captures_iter(&text).map(|c| (c.get(0).unwrap().start(), c.get(1).unwrap().end(), c[1].to_owned())).collect();
        for (start, name_end, name) in positions {
            let word = |segment: &str, cur: &Option<(String, String)>| match cur {
                Some((old, new)) => Regex::new(&format!(r"\b{}\b", regex::escape(old))).map(|re| re.replace_all(segment, new.as_str()).into_owned()).unwrap_or_else(|_| segment.to_owned()),
                None => segment.to_owned(),
            };
            out.push_str(&word(&text[last..start], &current));
            let count = seen.entry(name.clone()).or_insert(0);
            *count += 1;
            let new_name = if *count > 1 { format!("{name}{count}") } else { name.clone() };
            out.push_str(&format!("net.minecraft.world.item.ItemStack {new_name}"));
            current = Some((name, new_name));
            last = name_end;
        }
        let tail = match &current {
            Some((old, new)) => Regex::new(&format!(r"\b{}\b", regex::escape(old))).map(|re| re.replace_all(&text[last..], new.as_str()).into_owned()).unwrap_or_else(|_| text[last..].to_owned()),
            None => text[last..].to_owned(),
        };
        out.push_str(&tail);
        text = out;
    }
    let residue = Regex::new(r"\bEntity[A-Z]\w*|\bItem\b|\b(?:field|func)_\d+|OreSpawnMain|\bItems\.|\bBlocks\.|Enchantment\.|new ItemStack|this\.(?:[a-zA-Z]\w*)").ok()?;
    if let Some(m) = residue.find_iter(&text).find(|m| !matches!(m.as_str(), "this.getRandom" | "this.isTame" | "this.isBaby" | "this.getX" | "this.getY" | "this.getZ")) {
        if std::env::var_os("MODPORT_DROP_DEBUG").is_some() { eprintln!("DROP-WHY residue {}", m.as_str()); }
        return None;
    }
    Some(text)
}

fn compiled_integer_constant(class: &crate::bytecode::ClassFile, instruction: &crate::bytecode::Instruction) -> Option<i32> {
    use crate::bytecode::classfile::ConstantValue;
    match instruction.opcode {
        0x02 => Some(-1),
        0x03..=0x08 => Some((instruction.opcode - 0x03) as i32),
        0x10 => instruction.operands.first().map(|value| *value as i8 as i32),
        0x11 if instruction.operands.len() >= 2 => Some(i16::from_be_bytes([
            instruction.operands[0], instruction.operands[1]
        ]) as i32),
        0x12 => match class.constant(*instruction.operands.first()? as u16)? {
            ConstantValue::Integer(value) => Some(value),
            _ => None,
        },
        0x13 => {
            let index = u16::from_be_bytes([*instruction.operands.first()?, *instruction.operands.get(1)?]);
            match class.constant(index)? {
                ConstantValue::Integer(value) => Some(value),
                _ => None,
            }
        }
        _ => None,
    }
}

/// Conservative compiled-only mob drops: carry over unconditional literal vanilla
/// Item/Block rewards from simple dropFewItems bodies. Methods with branches,
/// random gates, dynamic counts, or unresolved item fields remain explicitly partial.
fn compiled_drop_rewards(
    class: &crate::bytecode::ClassFile,
    mod_id: &str,
    field_registry: &BTreeMap<String, String>,
) -> Option<Vec<(String, i32)>> {
    use crate::bytecode::decode_instructions;
    let method = class.methods.iter().find(|method| {
        matches!(method.name.as_str(), "func_70628_a" | "dropFewItems")
    })?;
    let code = method.code.as_ref()?;
    let instructions = decode_instructions(&code.code).ok()?;
    if instructions.iter().any(|instruction| {
        matches!(instruction.opcode, 0x99..=0xa8 | 0xaa | 0xab | 0xc6 | 0xc7)
    }) {
        return None;
    }

    let mut rewards = Vec::new();
    for (index, instruction) in instructions.iter().enumerate() {
        if !matches!(instruction.opcode, 0xb6..=0xb9) { continue; }
        let call_index = u16::from_be_bytes([*instruction.operands.first()?, *instruction.operands.get(1)?]);
        let Some((_, name, descriptor)) = class.member_reference(call_index) else { continue; };
        if !matches!(name.as_str(), "func_145779_a" | "dropItem")
            || !descriptor.contains("Lnet/minecraft/item/Item;")
            || !descriptor.contains("I)") {
            continue;
        }

        let start = index.saturating_sub(5);
        let window = &instructions[start..index];
        let item_field = window.iter().rev().find_map(|previous| {
            if previous.opcode != 0xb2 { return None; }
            let field_index = u16::from_be_bytes([*previous.operands.first()?, *previous.operands.get(1)?]);
            let (owner, field, _) = class.member_reference(field_index)?;
            Some(format!("{owner}#{field}"))
        });
        // The count must be a literal immediately before the call. Do not
        // mistake a nearby random bound or arithmetic operand for a fixed drop count.
        let quantity = index.checked_sub(1)
            .and_then(|previous| compiled_integer_constant(class, &instructions[previous]));
        let (Some(item_field), Some(quantity)) = (item_field, quantity) else { return None; };
        let (owner, field) = item_field.split_once('#')
            .map(|(owner, field)| (owner, field))
            .unwrap_or(("", item_field.as_str()));
        let item_id = if matches!(owner.rsplit('/').next().unwrap_or(owner), "Items" | "Blocks") {
            crate::legacy_recipes::vanilla_item_for_field(&format!("{}.{}", owner.rsplit('/').next().unwrap_or(owner), field))
        } else {
            field_registry.get(&item_field)
                .map(|registry| format!("{mod_id}:{registry}"))
        };
        let Some(item_id) = item_id else { return None; };
        if quantity <= 0 { continue; }
        rewards.push((item_id, quantity));
    }
    if rewards.is_empty() { None } else { Some(rewards) }
}

fn has_compiled_drop_method(class: &crate::bytecode::ClassFile) -> bool {
    class.methods.iter().any(|method| {
        matches!(method.name.as_str(), "func_70628_a" | "dropFewItems")
    })
}

/// Find the nearest inherited compiled drop body for a mob that does not
/// override dropFewItems itself.
fn inherited_compiled_drop_class(
    child: &crate::bytecode::ClassFile,
    class_files: &BTreeMap<String, PathBuf>,
) -> Option<crate::bytecode::ClassFile> {
    let mut parent = child.super_name()?.to_owned();
    let mut seen = std::collections::BTreeSet::new();
    for _ in 0..16 {
        let simple = parent.rsplit(['/', '.', '
/// Source-backed entities are handled by write() above to preserve their complete code.
pub fn write_compiled(
    output_root: &Path,
    package: &str,
    mod_id: &str,
    class_files: &BTreeMap<String, PathBuf>,
    field_registry: &BTreeMap<String, String>,
) -> Result<(usize, usize)> {
    let package_path = package.replace('.', "/");
    let entity_dir = output_root.join("src/main/java").join(&package_path).join("entity");
    let mut written = 0usize;
    let mut skipped = 0usize;
    for (class_name, class_path) in class_files {
        let Ok(bytes) = fs::read(class_path) else { continue; };
        let Ok(class) = crate::bytecode::ClassFile::parse(&bytes) else { continue; };
        let drop_class = if has_compiled_drop_method(&class) {
            class
        } else if let Some(parent) = inherited_compiled_drop_class(&class, class_files) {
            parent
        } else {
            continue;
        };
        let Some(rewards) = compiled_drop_rewards(&class, mod_id, field_registry) else {
            skipped += 1;
            continue;
        };
        let target = entity_dir.join(format!("Converted{class_name}.java"));
        let Ok(mut java) = fs::read_to_string(&target) else { continue; };
        if java.contains("dropCustomDeathLoot") {
            continue;
        }
        let body = rewards.iter().map(|(id, count)| format!(
            "        LegacyDrops.drop(this, \"{id}\", {count});\\n"
        )).collect::<String>();
        let method = format!(
            "\\n    @Override\\n    protected void dropCustomDeathLoot(net.minecraft.server.level.ServerLevel legacyLevel, net.minecraft.world.damagesource.DamageSource legacySource, boolean recentlyHit) {{\\n        super.dropCustomDeathLoot(legacyLevel, legacySource, recentlyHit);\\n        LegacyDrops.begin();\\n{body}        LegacyDrops.flush(this);\\n    }}\\n"
        ).replace("\\n", "\n");
        let Some(close) = java.rfind('}') else { continue; };
        java.insert_str(close, &method);
        let legacy_drops_import = format!("import {package}.registry.LegacyDrops;");
        if !java.contains(legacy_drops_import.as_str()) {
            java = java.replacen(
                "\npublic final class",
                &format!("\n{legacy_drops_import}\n\npublic final class"),
                1,
            );
        }
        fs::write(&target, java)?;
        written += 1;
    }
    if written > 0 {
        let registry = output_root.join("src/main/java").join(&package_path).join("registry");
        fs::create_dir_all(&registry)?;
        fs::write(registry.join("LegacyDrops.java"), helper_java(package, mod_id))?;
    }
    Ok((written, skipped))
}

pub fn write(output_root: &Path, package: &str, mod_id: &str, java_files: &BTreeMap<String, PathBuf>) -> Result<(usize, usize)> {
    let texts = registration_texts(java_files);
    let resolver = build_resolver(&texts, output_root, mod_id)?;
    let debug = std::env::var_os("MODPORT_DROP_DEBUG").is_some();
    let package_path = package.replace('.', "/");
    let entity_dir = output_root.join("src/main/java").join(&package_path).join("entity");
    let sig = Regex::new(r"void\s+func_70628_a\(boolean\s+(\w+),\s*int\s+(\w+)\)\s*\{")?;
    let (mut written, mut skipped) = (0usize, 0usize);
    for (class, path) in java_files {
        let target = entity_dir.join(format!("Converted{class}.java"));
        let (Ok(source), Ok(mut java)) = (fs::read_to_string(path), fs::read_to_string(&target)) else { continue };
        let Some(m) = sig.captures(&source) else { continue };
        if java.contains("dropCustomDeathLoot") { continue; }
        let start = m.get(0).unwrap().end() - 1;
        let Some(end) = matching_close(&source, start, '{', '}') else { continue };
        let Some(body) = convert(&source[start + 1..end], &resolver, java.contains("extends TamableAnimal"), &source) else {
            if debug { eprintln!("DROP-SKIP {class}"); }
            skipped += 1;
            continue;
        };
        let method = format!(
            "\n    @Override\n    protected void dropCustomDeathLoot(net.minecraft.server.level.ServerLevel legacyLevel, net.minecraft.world.damagesource.DamageSource legacySource, boolean recentlyHit) {{\n        super.dropCustomDeathLoot(legacyLevel, legacySource, recentlyHit);\n        final boolean {} = recentlyHit;\n        final int {} = 0;\n        LegacyDrops.begin();\n{}\n        LegacyDrops.flush(this);\n    }}\n",
            &m[1], &m[2], body
        );
        let Some(close) = java.rfind('}') else { continue };
        java.insert_str(close, &method);
        java = java.replacen("\npublic final class", &format!("\nimport {package}.registry.LegacyDrops;\n\npublic final class"), 1);
        fs::write(&target, java)?;
        written += 1;
    }
    if written > 0 {
        let registry = output_root.join("src/main/java").join(&package_path).join("registry");
        fs::create_dir_all(&registry)?;
        fs::write(registry.join("LegacyDrops.java"), helper_java(package, mod_id))?;
    }
    Ok((written, skipped))
}

fn helper_java(package: &str, mod_id: &str) -> String {
    format!(r#"package {package}.registry;

import java.util.ArrayList;
import java.util.List;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.ResourceKey;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.entity.Mob;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;

/** Runtime support for mob drops carried over from 1.7.10 `dropFewItems` code. */
public final class LegacyDrops {{
    private static final List<ItemStack> PENDING = new ArrayList<>();

    private LegacyDrops() {{}}

    public static void begin() {{
        PENDING.clear();
    }}

    public static ItemStack drop(Mob mob, String id, int count) {{
        Item item = BuiltInRegistries.ITEM.get(ResourceLocation.parse(id));
        ItemStack stack = new ItemStack(item, Math.max(count, 0));
        if (!stack.isEmpty()) PENDING.add(stack);
        return stack;
    }}

    public static void enchant(Mob mob, ItemStack stack, String id, int level) {{
        if (stack == null || stack.isEmpty()) return;
        mob.level().registryAccess().registryOrThrow(Registries.ENCHANTMENT)
            .getHolder(ResourceKey.create(Registries.ENCHANTMENT, ResourceLocation.withDefaultNamespace(id)))
            .ifPresent(holder -> stack.enchant(holder, Math.max(level, 1)));
    }}

    private static String norm(String text) {{
        return text.toLowerCase(java.util.Locale.ROOT).replaceAll("[^a-z0-9]", "");
    }}

    /** Spawns a mob the original code created by its legacy name (for example "The Prince"). */
    public static void spawn(Mob mob, String name, double x, double y, double z) {{
        if (!(mob.level() instanceof net.minecraft.server.level.ServerLevel server)) return;
        String want = norm(name);
        for (var entry : BuiltInRegistries.ENTITY_TYPE.entrySet()) {{
            ResourceLocation key = entry.getKey().location();
            if (!key.getNamespace().equals("{mod_id}")) continue;
            String have = norm(key.getPath());
            if (have.equals(want) || want.equals("the" + have) || have.equals("the" + want)) {{
                net.minecraft.world.entity.Entity entity = entry.getValue().create(server);
                if (entity != null) {{
                    entity.moveTo(x, y, z, mob.getRandom().nextFloat() * 360.0F, 0.0F);
                    server.addFreshEntity(entity);
                }}
                return;
            }}
        }}
    }}

    /** Drops {{@code count}} random entries of the item (or block) registry, one each. */
    /** A tamed companion hands back everything it carries or wears. */
    public static void dropEquipment(Mob mob) {{
        for (net.minecraft.world.entity.EquipmentSlot slot : net.minecraft.world.entity.EquipmentSlot.values()) {{
            ItemStack stack = mob.getItemBySlot(slot);
            if (!stack.isEmpty()) {{
                mob.spawnAtLocation(stack.copy());
                mob.setItemSlot(slot, ItemStack.EMPTY);
            }}
        }}
    }}

    public static void randomItems(Mob mob, int count, boolean blocks) {{
        List<Item> pool = new ArrayList<>();
        if (blocks) {{
            for (var block : BuiltInRegistries.BLOCK) {{
                Item item = block.asItem();
                if (item != net.minecraft.world.item.Items.AIR) pool.add(item);
            }}
        }} else {{
            for (Item item : BuiltInRegistries.ITEM) {{
                if (item != net.minecraft.world.item.Items.AIR) pool.add(item);
            }}
        }}
        if (pool.isEmpty()) return;
        for (int i = 0; i < count; i++) PENDING.add(new ItemStack(pool.get(mob.getRandom().nextInt(pool.size())), 1));
    }}

    /** Spawns the collected stacks after the body finished, so enchantments are applied before clients see them. */
    public static void flush(Mob mob) {{
        List<ItemStack> stacks = new ArrayList<>(PENDING);
        PENDING.clear();
        for (ItemStack stack : stacks) mob.spawnAtLocation(stack);
    }}
}}
"#)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bytecode::{ClassFile, CodeAttribute, MemberInfo};
    use crate::bytecode::classfile::ConstantPoolEntry as Cp;

    fn compiled_drop_fixture() -> ClassFile {
        ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 0,
            this_class: 2,
            super_class: 4,
            interfaces: Vec::new(),
            constant_pool: vec![
                None,
                Some(Cp::Utf8("demo/EntityDropper".into())), // 1
                Some(Cp::Class { name_index: 1 }), // 2
                Some(Cp::Utf8("java/lang/Object".into())), // 3
                Some(Cp::Class { name_index: 3 }), // 4
                Some(Cp::Utf8("net/minecraft/init/Items".into())), // 5
                Some(Cp::Class { name_index: 5 }), // 6
                Some(Cp::Utf8("wheat".into())), // 7
                Some(Cp::Utf8("Lnet/minecraft/item/Item;".into())), // 8
                Some(Cp::NameAndType { name_index: 7, descriptor_index: 8 }), // 9
                Some(Cp::Fieldref { class_index: 6, name_and_type_index: 9 }), // 10
                Some(Cp::Utf8("demo/EntityDropper".into())), // 11
                Some(Cp::Class { name_index: 11 }), // 12
                Some(Cp::Utf8("func_145779_a".into())), // 13
                Some(Cp::Utf8("(Lnet/minecraft/item/Item;I)Lnet/minecraft/entity/item/EntityItem;".into())), // 14
                Some(Cp::NameAndType { name_index: 13, descriptor_index: 14 }), // 15
                Some(Cp::Methodref { class_index: 12, name_and_type_index: 15 }), // 16
                Some(Cp::Utf8("func_70628_a".into())), // 17
                Some(Cp::Utf8("(ZI)V".into())), // 18
            ],
            fields: Vec::new(),
            methods: vec![MemberInfo {
                access_flags: 0,
                name: "func_70628_a".into(),
                descriptor: "(ZI)V".into(),
                attributes: Vec::new(),
                code: Some(CodeAttribute {
                    max_stack: 3,
                    max_locals: 3,
                    code: vec![
                        0x2a,             // ALOAD_0
                        0xb2, 0x00, 0x0a, // GETSTATIC Items.wheat
                        0x05,             // ICONST_2
                        0xb6, 0x00, 0x10, // dropItem(Items.wheat, 2)
                        0x57,             // POP
                        0xb1,             // RETURN
                    ],
                    ..Default::default()
                }),
            }],
            attributes: Vec::new(),
            bootstrap_methods: Vec::new(),
        }
    }

    #[test]
    fn recovers_simple_compiled_vanilla_mob_death_drops() {
        assert_eq!(
            compiled_drop_rewards(&compiled_drop_fixture(), "demo_mod", &BTreeMap::new()),
            Some(vec![("minecraft:wheat".to_owned(), 2)])
        );
    }

    #[test]
    fn rejects_compiled_drop_counts_built_from_expressions() {
        let mut class = compiled_drop_fixture();
        class.methods[0].code.as_mut().unwrap().code = vec![
            0x2a,
            0xb2, 0x00, 0x0a, // GETSTATIC Items.wheat
            0x04,             // ICONST_1
            0x05,             // ICONST_2
            0x60,             // IADD
            0xb6, 0x00, 0x10, // dropItem(Items.wheat, 1 + 2)
            0x57,
            0xb1,
        ];
        assert_eq!(compiled_drop_rewards(&class, "demo_mod", &BTreeMap::new()), None);
    }

    #[test]
    fn resolves_compiled_modded_item_drops_from_static_registry_fields() {
        let mut class = compiled_drop_fixture();
        if let Some(Cp::Utf8(owner)) = class.constant_pool[5].as_mut() {
            *owner = "demo/ItemInit".to_owned();
        }
        if let Some(Cp::Utf8(field)) = class.constant_pool[7].as_mut() {
            *field = "specialDrop".to_owned();
        }
        let field_registry = BTreeMap::from([
            ("demo/ItemInit#specialDrop".to_owned(), "special_drop".to_owned()),
        ]);
        assert_eq!(
            compiled_drop_rewards(&class, "lostinfinity", &field_registry),
            Some(vec![("lostinfinity:special_drop".to_owned(), 2)])
        );
    }

    #[test]
    fn leaves_compiled_random_or_branching_drop_tables_unsupported() {
        let mut class = compiled_drop_fixture();
        class.methods[0].code.as_mut().unwrap().code = vec![
            0x2a,
            0x03,             // ICONST_0
            0x99, 0x00, 0x0c, // IFEQ -> branch
            0x2a,
            0xb2, 0x00, 0x0a,
            0x05,
            0xb6, 0x00, 0x10,
            0x57,
            0xb1,
        ];
        assert_eq!(compiled_drop_rewards(&class, "demo_mod", &BTreeMap::new()), None);
    }
}

]).next().unwrap_or(&parent).to_owned();
        if simple.is_empty() || !seen.insert(simple.clone()) { return None; }
        let path = class_files.get(&simple)?;
        let bytes = fs::read(path).ok()?;
        let class = crate::bytecode::ClassFile::parse(&bytes).ok()?;
        if has_compiled_drop_method(&class) { return Some(class); }
        parent = class.super_name()?.to_owned();
    }
    None
}

/// Add a straight-line compiled-only death-drop body to its generated native entity.
/// Source-backed entities are handled by write() above to preserve their complete code.
pub fn write_compiled(
    output_root: &Path,
    package: &str,
    mod_id: &str,
    class_files: &BTreeMap<String, PathBuf>,
    field_registry: &BTreeMap<String, String>,
) -> Result<(usize, usize)> {
    let package_path = package.replace('.', "/");
    let entity_dir = output_root.join("src/main/java").join(&package_path).join("entity");
    let mut written = 0usize;
    let mut skipped = 0usize;
    for (class_name, class_path) in class_files {
        let Ok(bytes) = fs::read(class_path) else { continue; };
        let Ok(class) = crate::bytecode::ClassFile::parse(&bytes) else { continue; };
        if !class.methods.iter().any(|method| {
            matches!(method.name.as_str(), "func_70628_a" | "dropFewItems")
        }) {
            continue;
        }
        let Some(rewards) = compiled_drop_rewards(&class, mod_id, field_registry) else {
            skipped += 1;
            continue;
        };
        let target = entity_dir.join(format!("Converted{class_name}.java"));
        let Ok(mut java) = fs::read_to_string(&target) else { continue; };
        if java.contains("dropCustomDeathLoot") {
            continue;
        }
        let body = rewards.iter().map(|(id, count)| format!(
            "        LegacyDrops.drop(this, \"{id}\", {count});\\n"
        )).collect::<String>();
        let method = format!(
            "\\n    @Override\\n    protected void dropCustomDeathLoot(net.minecraft.server.level.ServerLevel legacyLevel, net.minecraft.world.damagesource.DamageSource legacySource, boolean recentlyHit) {{\\n        super.dropCustomDeathLoot(legacyLevel, legacySource, recentlyHit);\\n        LegacyDrops.begin();\\n{body}        LegacyDrops.flush(this);\\n    }}\\n"
        ).replace("\\n", "\n");
        let Some(close) = java.rfind('}') else { continue; };
        java.insert_str(close, &method);
        let legacy_drops_import = format!("import {package}.registry.LegacyDrops;");
        if !java.contains(legacy_drops_import.as_str()) {
            java = java.replacen(
                "\npublic final class",
                &format!("\n{legacy_drops_import}\n\npublic final class"),
                1,
            );
        }
        fs::write(&target, java)?;
        written += 1;
    }
    if written > 0 {
        let registry = output_root.join("src/main/java").join(&package_path).join("registry");
        fs::create_dir_all(&registry)?;
        fs::write(registry.join("LegacyDrops.java"), helper_java(package, mod_id))?;
    }
    Ok((written, skipped))
}

pub fn write(output_root: &Path, package: &str, mod_id: &str, java_files: &BTreeMap<String, PathBuf>) -> Result<(usize, usize)> {
    let texts = registration_texts(java_files);
    let resolver = build_resolver(&texts, output_root, mod_id)?;
    let debug = std::env::var_os("MODPORT_DROP_DEBUG").is_some();
    let package_path = package.replace('.', "/");
    let entity_dir = output_root.join("src/main/java").join(&package_path).join("entity");
    let sig = Regex::new(r"void\s+func_70628_a\(boolean\s+(\w+),\s*int\s+(\w+)\)\s*\{")?;
    let (mut written, mut skipped) = (0usize, 0usize);
    for (class, path) in java_files {
        let target = entity_dir.join(format!("Converted{class}.java"));
        let (Ok(source), Ok(mut java)) = (fs::read_to_string(path), fs::read_to_string(&target)) else { continue };
        let Some(m) = sig.captures(&source) else { continue };
        if java.contains("dropCustomDeathLoot") { continue; }
        let start = m.get(0).unwrap().end() - 1;
        let Some(end) = matching_close(&source, start, '{', '}') else { continue };
        let Some(body) = convert(&source[start + 1..end], &resolver, java.contains("extends TamableAnimal"), &source) else {
            if debug { eprintln!("DROP-SKIP {class}"); }
            skipped += 1;
            continue;
        };
        let method = format!(
            "\n    @Override\n    protected void dropCustomDeathLoot(net.minecraft.server.level.ServerLevel legacyLevel, net.minecraft.world.damagesource.DamageSource legacySource, boolean recentlyHit) {{\n        super.dropCustomDeathLoot(legacyLevel, legacySource, recentlyHit);\n        final boolean {} = recentlyHit;\n        final int {} = 0;\n        LegacyDrops.begin();\n{}\n        LegacyDrops.flush(this);\n    }}\n",
            &m[1], &m[2], body
        );
        let Some(close) = java.rfind('}') else { continue };
        java.insert_str(close, &method);
        java = java.replacen("\npublic final class", &format!("\nimport {package}.registry.LegacyDrops;\n\npublic final class"), 1);
        fs::write(&target, java)?;
        written += 1;
    }
    if written > 0 {
        let registry = output_root.join("src/main/java").join(&package_path).join("registry");
        fs::create_dir_all(&registry)?;
        fs::write(registry.join("LegacyDrops.java"), helper_java(package, mod_id))?;
    }
    Ok((written, skipped))
}

fn helper_java(package: &str, mod_id: &str) -> String {
    format!(r#"package {package}.registry;

import java.util.ArrayList;
import java.util.List;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.ResourceKey;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.entity.Mob;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;

/** Runtime support for mob drops carried over from 1.7.10 `dropFewItems` code. */
public final class LegacyDrops {{
    private static final List<ItemStack> PENDING = new ArrayList<>();

    private LegacyDrops() {{}}

    public static void begin() {{
        PENDING.clear();
    }}

    public static ItemStack drop(Mob mob, String id, int count) {{
        Item item = BuiltInRegistries.ITEM.get(ResourceLocation.parse(id));
        ItemStack stack = new ItemStack(item, Math.max(count, 0));
        if (!stack.isEmpty()) PENDING.add(stack);
        return stack;
    }}

    public static void enchant(Mob mob, ItemStack stack, String id, int level) {{
        if (stack == null || stack.isEmpty()) return;
        mob.level().registryAccess().registryOrThrow(Registries.ENCHANTMENT)
            .getHolder(ResourceKey.create(Registries.ENCHANTMENT, ResourceLocation.withDefaultNamespace(id)))
            .ifPresent(holder -> stack.enchant(holder, Math.max(level, 1)));
    }}

    private static String norm(String text) {{
        return text.toLowerCase(java.util.Locale.ROOT).replaceAll("[^a-z0-9]", "");
    }}

    /** Spawns a mob the original code created by its legacy name (for example "The Prince"). */
    public static void spawn(Mob mob, String name, double x, double y, double z) {{
        if (!(mob.level() instanceof net.minecraft.server.level.ServerLevel server)) return;
        String want = norm(name);
        for (var entry : BuiltInRegistries.ENTITY_TYPE.entrySet()) {{
            ResourceLocation key = entry.getKey().location();
            if (!key.getNamespace().equals("{mod_id}")) continue;
            String have = norm(key.getPath());
            if (have.equals(want) || want.equals("the" + have) || have.equals("the" + want)) {{
                net.minecraft.world.entity.Entity entity = entry.getValue().create(server);
                if (entity != null) {{
                    entity.moveTo(x, y, z, mob.getRandom().nextFloat() * 360.0F, 0.0F);
                    server.addFreshEntity(entity);
                }}
                return;
            }}
        }}
    }}

    /** Drops {{@code count}} random entries of the item (or block) registry, one each. */
    /** A tamed companion hands back everything it carries or wears. */
    public static void dropEquipment(Mob mob) {{
        for (net.minecraft.world.entity.EquipmentSlot slot : net.minecraft.world.entity.EquipmentSlot.values()) {{
            ItemStack stack = mob.getItemBySlot(slot);
            if (!stack.isEmpty()) {{
                mob.spawnAtLocation(stack.copy());
                mob.setItemSlot(slot, ItemStack.EMPTY);
            }}
        }}
    }}

    public static void randomItems(Mob mob, int count, boolean blocks) {{
        List<Item> pool = new ArrayList<>();
        if (blocks) {{
            for (var block : BuiltInRegistries.BLOCK) {{
                Item item = block.asItem();
                if (item != net.minecraft.world.item.Items.AIR) pool.add(item);
            }}
        }} else {{
            for (Item item : BuiltInRegistries.ITEM) {{
                if (item != net.minecraft.world.item.Items.AIR) pool.add(item);
            }}
        }}
        if (pool.isEmpty()) return;
        for (int i = 0; i < count; i++) PENDING.add(new ItemStack(pool.get(mob.getRandom().nextInt(pool.size())), 1));
    }}

    /** Spawns the collected stacks after the body finished, so enchantments are applied before clients see them. */
    public static void flush(Mob mob) {{
        List<ItemStack> stacks = new ArrayList<>(PENDING);
        PENDING.clear();
        for (ItemStack stack : stacks) mob.spawnAtLocation(stack);
    }}
}}
"#)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bytecode::{ClassFile, CodeAttribute, MemberInfo};
    use crate::bytecode::classfile::ConstantPoolEntry as Cp;

    fn compiled_drop_fixture() -> ClassFile {
        ClassFile {
            minor_version: 0,
            major_version: 52,
            access_flags: 0,
            this_class: 2,
            super_class: 4,
            interfaces: Vec::new(),
            constant_pool: vec![
                None,
                Some(Cp::Utf8("demo/EntityDropper".into())), // 1
                Some(Cp::Class { name_index: 1 }), // 2
                Some(Cp::Utf8("java/lang/Object".into())), // 3
                Some(Cp::Class { name_index: 3 }), // 4
                Some(Cp::Utf8("net/minecraft/init/Items".into())), // 5
                Some(Cp::Class { name_index: 5 }), // 6
                Some(Cp::Utf8("wheat".into())), // 7
                Some(Cp::Utf8("Lnet/minecraft/item/Item;".into())), // 8
                Some(Cp::NameAndType { name_index: 7, descriptor_index: 8 }), // 9
                Some(Cp::Fieldref { class_index: 6, name_and_type_index: 9 }), // 10
                Some(Cp::Utf8("demo/EntityDropper".into())), // 11
                Some(Cp::Class { name_index: 11 }), // 12
                Some(Cp::Utf8("func_145779_a".into())), // 13
                Some(Cp::Utf8("(Lnet/minecraft/item/Item;I)Lnet/minecraft/entity/item/EntityItem;".into())), // 14
                Some(Cp::NameAndType { name_index: 13, descriptor_index: 14 }), // 15
                Some(Cp::Methodref { class_index: 12, name_and_type_index: 15 }), // 16
                Some(Cp::Utf8("func_70628_a".into())), // 17
                Some(Cp::Utf8("(ZI)V".into())), // 18
            ],
            fields: Vec::new(),
            methods: vec![MemberInfo {
                access_flags: 0,
                name: "func_70628_a".into(),
                descriptor: "(ZI)V".into(),
                attributes: Vec::new(),
                code: Some(CodeAttribute {
                    max_stack: 3,
                    max_locals: 3,
                    code: vec![
                        0x2a,             // ALOAD_0
                        0xb2, 0x00, 0x0a, // GETSTATIC Items.wheat
                        0x05,             // ICONST_2
                        0xb6, 0x00, 0x10, // dropItem(Items.wheat, 2)
                        0x57,             // POP
                        0xb1,             // RETURN
                    ],
                    ..Default::default()
                }),
            }],
            attributes: Vec::new(),
            bootstrap_methods: Vec::new(),
        }
    }

    #[test]
    fn recovers_simple_compiled_vanilla_mob_death_drops() {
        assert_eq!(
            compiled_drop_rewards(&compiled_drop_fixture(), "demo_mod", &BTreeMap::new()),
            Some(vec![("minecraft:wheat".to_owned(), 2)])
        );
    }

    #[test]
    fn rejects_compiled_drop_counts_built_from_expressions() {
        let mut class = compiled_drop_fixture();
        class.methods[0].code.as_mut().unwrap().code = vec![
            0x2a,
            0xb2, 0x00, 0x0a, // GETSTATIC Items.wheat
            0x04,             // ICONST_1
            0x05,             // ICONST_2
            0x60,             // IADD
            0xb6, 0x00, 0x10, // dropItem(Items.wheat, 1 + 2)
            0x57,
            0xb1,
        ];
        assert_eq!(compiled_drop_rewards(&class, "demo_mod", &BTreeMap::new()), None);
    }

    #[test]
    fn resolves_compiled_modded_item_drops_from_static_registry_fields() {
        let mut class = compiled_drop_fixture();
        if let Some(Cp::Utf8(owner)) = class.constant_pool[5].as_mut() {
            *owner = "demo/ItemInit".to_owned();
        }
        if let Some(Cp::Utf8(field)) = class.constant_pool[7].as_mut() {
            *field = "specialDrop".to_owned();
        }
        let field_registry = BTreeMap::from([
            ("demo/ItemInit#specialDrop".to_owned(), "special_drop".to_owned()),
        ]);
        assert_eq!(
            compiled_drop_rewards(&class, "lostinfinity", &field_registry),
            Some(vec![("lostinfinity:special_drop".to_owned(), 2)])
        );
    }

    #[test]
    fn leaves_compiled_random_or_branching_drop_tables_unsupported() {
        let mut class = compiled_drop_fixture();
        class.methods[0].code.as_mut().unwrap().code = vec![
            0x2a,
            0x03,             // ICONST_0
            0x99, 0x00, 0x0c, // IFEQ -> branch
            0x2a,
            0xb2, 0x00, 0x0a,
            0x05,
            0xb6, 0x00, 0x10,
            0x57,
            0xb1,
        ];
        assert_eq!(compiled_drop_rewards(&class, "demo_mod", &BTreeMap::new()), None);
    }
}

