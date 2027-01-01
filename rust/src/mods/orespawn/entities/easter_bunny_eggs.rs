//! Easter Bunny: `LayAnEgg` runs once in ~600 AI ticks and drops 1-3 of a random spawn egg picked from a big
//! `switch (nextInt(115))` (gaps in the switch mean no egg). Rebuilt as a server-side tick on the converted bunny.

use anyhow::Result;
use regex::Regex;
use std::{collections::BTreeMap, fs, path::{Path, PathBuf}};

pub fn write(output_root: &Path, package: &str, mod_id: &str, java_files: &BTreeMap<String, PathBuf>) -> Result<usize> {
    let (Some(bunny_path), Some(main_path)) = (java_files.get("EasterBunny"), java_files.get("OreSpawnMain")) else { return Ok(0) };
    let (Ok(bunny), Ok(main)) = (fs::read_to_string(bunny_path), fs::read_to_string(main_path)) else { return Ok(0) };
    let Some(start) = bunny.find("LayAnEgg(int") else { return Ok(0) };
    let body = &bunny[start..];
    let Some(range) = crate::parsing::regex_cache::cached_regex(r"i = [\w.$]+\.nextInt\((\d+)\);")?.captures(body).and_then(|c| c[1].parse::<u32>().ok()) else { return Ok(0) };

    let registered = crate::parsing::regex_cache::cached_regex(r#"GameRegistry\.registerItem\((\w+),\s*"([^"]+)""#)?;
    let mut item_path = BTreeMap::new();
    for capture in registered.captures_iter(&main) {
        let name = capture[2].to_ascii_lowercase();
        item_path.insert(capture[1].to_owned(), if name.starts_with(&format!("{mod_id}_")) { name } else { format!("{mod_id}_{name}") });
    }

    let items_java = fs::read_to_string(output_root.join("src/main/java").join(package.replace('.', "/")).join("registry/ModItems.java")).unwrap_or_default();
    let mut table: Vec<(u32, String)> = Vec::new();
    let mut pending: Vec<u32> = Vec::new();
    let case = crate::parsing::regex_cache::cached_regex(r"^case (\d+):$")?;
    let index = crate::parsing::regex_cache::cached_regex(r"^index = (?:OreSpawnMain\.)?(\w+);$")?;
    for line in body.lines().map(str::trim) {
        if line.starts_with("default:") { break; }
        if let Some(c) = case.captures(line) { if let Ok(n) = c[1].parse() { pending.push(n); } }
        else if let Some(c) = index.captures(line) {
            let field = &c[1];
            let Some(path) = item_path.get(field) else { pending.clear(); continue };
            if items_java.contains(&format!("\"{path}\"")) {
                for n in pending.drain(..) { table.push((n, path.clone())); }
            }
            pending.clear();
        }
    }
    if table.is_empty() { return Ok(0) }

    let bunny_java = output_root.join("src/main/java").join(package.replace('.', "/")).join("entity/ConvertedEasterBunny.java");
    let Ok(source) = fs::read_to_string(&bunny_java) else { return Ok(0) };
    if source.contains("layAnEgg") { return Ok(0) }
    let entries = table.iter().map(|(n, path)| format!("        case {n} -> \"{path}\";")).collect::<Vec<_>>().join("\n");
    let method = format!(r#"
    @Override
    protected void customServerAiStep() {{
        super.customServerAiStep();
        if (this.random.nextInt(600) == 1) {{
            this.layAnEgg(1 + this.random.nextInt(3));
        }}
    }}

    private void layAnEgg(int count) {{
        String path = switch (this.random.nextInt({range})) {{
{entries}
        default -> null;
        }};
        if (path == null) return;
        net.minecraft.world.item.Item item = net.minecraft.core.registries.BuiltInRegistries.ITEM
            .getOptional(net.minecraft.resources.ResourceLocation.fromNamespaceAndPath("{mod_id}", path)).orElse(null);
        if (item == null) return;
        net.minecraft.world.entity.item.ItemEntity drop = new net.minecraft.world.entity.item.ItemEntity(this.level(),
            this.getX() + this.random.nextInt(2) - this.random.nextInt(2), this.getY() + 1.0D,
            this.getZ() + this.random.nextInt(2) - this.random.nextInt(2), new net.minecraft.world.item.ItemStack(item, count));
        this.level().addFreshEntity(drop);
    }}
"#);
    let Some(end) = source.rfind('}') else { return Ok(0) };
    let mut patched = source.clone();
    patched.insert_str(end, &method);
    fs::write(&bunny_java, patched)?;
    Ok(table.len())
}
