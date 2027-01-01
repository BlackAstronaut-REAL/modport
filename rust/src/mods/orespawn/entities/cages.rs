//! OreSpawn-style critter cages.
//!
//! An empty cage is thrown (`EntityCage`) and, on hitting a mob, turns into the matching "caged" item.
//! Using a caged item on a block (`CritterCage.onItemUse`) releases the mob again. Both directions are
//! big instanceof / switch ladders in the source, so the tables are read from the decompiled text and
//! replayed from two NeoForge events. Entity and item names are resolved at runtime by compact name.

use std::{collections::BTreeMap, fs, path::Path};

use anyhow::{Context, Result};

fn read(files: &BTreeMap<String, std::path::PathBuf>, class: &str) -> Option<String> {
    let path = files.get(class)?;
    fs::read_to_string(path).ok()
}

#[derive(Debug, Default)]
pub struct CageTables {
    /// (class simple name, caged item id, count, failure chance out of 10)
    pub capture: Vec<(String, String, u32, u32)>,
    /// (caged item id, entity name, vanilla numeric entity id)
    pub release: Vec<(String, Option<String>, u32)>,
}

pub fn scan(files: &BTreeMap<String, std::path::PathBuf>, mod_id: &str) -> Option<CageTables> {
    let main = read(files, "OreSpawnMain")?;
    let cage = read(files, "CritterCage")?;
    let entity = read(files, "EntityCage")?;
    let re = |p: &str| crate::parsing::regex_cache::cached_regex(p).ok();

    let id_re = re(r"(\w+)\s*=\s*\(new CritterCage\([^,]+,\s*(\d+)\)\)")?;
    let reg_re = re(r#"registerItem\((\w+),\s*"([^"]+)"\)"#)?;
    let mut field_id = BTreeMap::<String, u32>::new();
    for c in id_re.captures_iter(&main) { field_id.insert(c[1].to_owned(), c[2].parse().ok()?); }
    let mut field_item = BTreeMap::<String, String>::new();
    for c in reg_re.captures_iter(&main) {
        if field_id.contains_key(&c[1]) {
            let name = c[2].to_ascii_lowercase();
            let name = if name.starts_with(&format!("{mod_id}_")) { name } else { format!("{mod_id}_{name}") };
            field_item.insert(c[1].to_owned(), format!("{mod_id}:{name}"));
        }
    }
    let item_for_id: BTreeMap<u32, String> = field_id.iter()
        .filter_map(|(f, id)| field_item.get(f).map(|item| (*id, item.clone()))).collect();

    // CritterCage.onItemUse: switch (cage_id) { case N: name = "X"; break; ... }
    let mut out = CageTables::default();
    let token = re(r#"case\s+(\d+)\s*:|name\s*=\s*"([^"]+)"\s*;|entityID\s*=\s*(\d+)\s*;|break\s*;"#)?;
    let start = cage.find("switch (this.cage_id)")?;
    let end = cage[start..].find("if (entityID == 0 && name == null)").map(|i| start + i)?;
    let mut pending = Vec::<u32>::new();
    let mut name: Option<String> = None;
    let mut vanilla = 0u32;
    for t in token.captures_iter(&cage[start..end]) {
        if let Some(n) = t.get(1) {
            pending.push(n.as_str().parse().ok()?);
        } else if t.get(2).is_some() || t.get(3).is_some() {
            if let Some(n) = t.get(2) { name = Some(n.as_str().to_owned()); }
            if let Some(n) = t.get(3) { vanilla = n.as_str().parse().ok()?; }
            // Only the labels seen so far enter at this body; later fall-through labels start fresh.
            for id in pending.drain(..) {
                if let Some(item) = item_for_id.get(&id) { out.release.push((item.clone(), name.clone(), vanilla)); }
            }
        } else {
            pending.clear();
            name = None;
            vanilla = 0;
        }
    }

    // EntityCage.onImpact: `... instanceof X) { [nextInt(10) < N -> empty cage] ... func_145779_a(OreSpawnMain.CagedY, n) }`
    let marker = "field_72308_g instanceof ";
    let drop_re = re(r"func_145779_a\(OreSpawnMain\.(\w+),\s*(\d+)\)")?;
    let fail_re = re(r"nextInt\(10\)\s*<\s*(\d+)")?;
    let pieces: Vec<&str> = entity.split(marker).collect();
    let mut rules: Vec<(String, Vec<(String, u32)>, u32)> = Vec::new();
    for piece in pieces.iter().skip(1) {
        let class: String = piece.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
        if class == "EntityPlayer" { continue; }
        let drops: Vec<(String, u32)> = drop_re.captures_iter(piece)
            .filter(|c| &c[1] != "CageEmpty")
            .map(|c| (c[1].to_owned(), c[2].parse().unwrap_or(1))).collect();
        let first_drop = drop_re.find(piece).map(|m| m.start()).unwrap_or(piece.len());
        let fail = fail_re.captures(&piece[..first_drop]).and_then(|c| c[1].parse().ok()).unwrap_or(0);
        rules.push((class, drops, fail));
    }
    for (i, (class, drops, fail)) in rules.iter().enumerate() {
        let mut drops = drops.clone();
        if drops.is_empty() {
            // `EntitySpider` wraps `EntityCaveSpider`: the plain case is the last drop of the nested block.
            if let Some((_, next, _)) = rules.get(i + 1) { if let Some(last) = next.last() { drops.push(last.clone()); } }
        }
        if class == "EntitySkeleton" && drops.len() >= 2 {
            // wither skeleton variant drops first, plain skeleton second
            if let Some(w) = field_item.get(&drops[0].0) { out.capture.push(("EntityWitherSkeleton".to_owned(), w.clone(), drops[0].1, *fail)); }
            if let Some(s) = field_item.get(&drops[1].0) { out.capture.push(("EntitySkeleton".to_owned(), s.clone(), drops[1].1, *fail)); }
            continue;
        }
        let Some((field, count)) = drops.first() else { continue };
        // nested blocks (CaveSpider, PigZombie, MagmaCube) list the specific drop first, so the first drop is right
        let field = if drops.len() >= 2 && !class.starts_with("Entity") { drops.last().map(|d| &d.0).unwrap_or(field) } else { field };
        if let Some(item) = field_item.get(field) { out.capture.push((class.clone(), item.clone(), *count, *fail)); }
    }
    if out.capture.is_empty() && out.release.is_empty() { return None; }
    Some(out)
}

fn quote(value: &str) -> String { format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\"")) }

pub fn write_cages(output_root: &Path, package: &str, mod_id: &str, tables: &CageTables, entities: &[(String, String)]) -> Result<Vec<String>> {
    let mut capture = String::new();
    for (class, item, count, fail) in &tables.capture {
        capture.push_str(&format!("        RULES.add(new Rule({}, {}, {count}, {fail}));\n", quote(class), quote(item)));
    }
    let mut release = String::new();
    for (item, name, vanilla) in &tables.release {
        release.push_str(&format!("        RELEASE.put({}, new Release({}, {vanilla}));\n", quote(item), quote(name.as_deref().unwrap_or(""))));
    }
    let mut classes = String::new();
    for (class, registry) in entities {
        classes.push_str(&format!("        CLASS_ENTITY.put({}, {});\n", quote(&class.rsplit(['.', '/', '$']).next().unwrap_or(class).to_ascii_lowercase().chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>()), quote(registry)));
    }
    let empty = format!("{mod_id}:{mod_id}_cageempty");
    let java = format!(r#"package {package}.registry;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import net.minecraft.core.BlockPos;
import net.minecraft.core.component.DataComponents;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.world.InteractionResult;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.Mob;
import net.minecraft.world.entity.MobSpawnType;
import net.minecraft.world.entity.item.ItemEntity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.entity.projectile.Projectile;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.level.Level;
import net.minecraft.world.phys.EntityHitResult;
import net.minecraft.world.phys.HitResult;
import net.neoforged.neoforge.common.NeoForge;
import net.neoforged.neoforge.event.entity.ProjectileImpactEvent;
import net.neoforged.neoforge.event.entity.player.PlayerInteractEvent;

/** Thrown empty cages capture mobs; caged items release them again when used on a block. */
public final class LegacyCages {{
    private record Rule(String entityClass, String item, int count, int failTenths) {{}}
    private record Release(String name, int vanillaId) {{}}

    private static final String EMPTY = {empty_q};
    private static final List<Rule> RULES = new ArrayList<>();
    private static final Map<String, Release> RELEASE = new HashMap<>();
    private static final Map<String, String> CLASS_ENTITY = new HashMap<>();

    static {{
{classes}{capture}{release}    }}

    private LegacyCages() {{}}

    public static void register() {{
        NeoForge.EVENT_BUS.addListener(LegacyCages::onImpact);
        NeoForge.EVENT_BUS.addListener(LegacyCages::onUse);
    }}

    private static String compact(String value) {{
        StringBuilder out = new StringBuilder();
        for (char c : value.toCharArray()) if (Character.isLetterOrDigit(c)) out.append(Character.toLowerCase(c));
        return out.toString();
    }}

    private static EntityType<?> byCompact(String namespace, String wanted) {{
        String key = compact(wanted);
        if (namespace.equals("{mod_id}")) {{
            String path = CLASS_ENTITY.get(key);
            if (path != null) {{
                var type = BuiltInRegistries.ENTITY_TYPE.getOptional(ResourceLocation.fromNamespaceAndPath(namespace, path));
                if (type.isPresent()) return type.get();
            }}
        }}
        for (var entry : BuiltInRegistries.ENTITY_TYPE.entrySet()) {{
            ResourceLocation id = entry.getKey().location();
            if (id.getNamespace().equals(namespace) && compact(id.getPath()).equals(key)) return entry.getValue();
        }}
        return null;
    }}

    private static EntityType<?> ruleType(String entityClass) {{
        if (!entityClass.startsWith("Entity")) return byCompact("{mod_id}", entityClass);
        String base = entityClass.substring("Entity".length());
        switch (base) {{
            case "PigZombie": return EntityType.ZOMBIFIED_PIGLIN;
            case "Snowman": return EntityType.SNOW_GOLEM;
            case "Dragon": return EntityType.ENDER_DRAGON;
            case "WitherSkeleton": return EntityType.WITHER_SKELETON;
            default: return byCompact("minecraft", base);
        }}
    }}

    private static EntityType<?> vanillaId(int id) {{
        switch (id) {{
            case 50: return EntityType.CREEPER; case 51: return EntityType.SKELETON; case 52: return EntityType.SPIDER;
            case 54: return EntityType.ZOMBIE; case 55: return EntityType.SLIME; case 56: return EntityType.GHAST;
            case 57: return EntityType.ZOMBIFIED_PIGLIN; case 58: return EntityType.ENDERMAN; case 59: return EntityType.CAVE_SPIDER;
            case 60: return EntityType.SILVERFISH; case 61: return EntityType.BLAZE; case 62: return EntityType.MAGMA_CUBE;
            case 63: return EntityType.ENDER_DRAGON; case 64: return EntityType.WITHER; case 65: return EntityType.BAT;
            case 66: return EntityType.WITCH; case 90: return EntityType.PIG; case 91: return EntityType.SHEEP;
            case 92: return EntityType.COW; case 93: return EntityType.CHICKEN; case 94: return EntityType.SQUID;
            case 95: return EntityType.WOLF; case 96: return EntityType.MOOSHROOM; case 97: return EntityType.SNOW_GOLEM;
            case 98: return EntityType.OCELOT; case 99: return EntityType.IRON_GOLEM; case 100: return EntityType.HORSE;
            case 120: return EntityType.VILLAGER;
            default: return null;
        }}
    }}

    private static void drop(Level level, double x, double y, double z, String itemId, int count) {{
        Item item = BuiltInRegistries.ITEM.getOptional(ResourceLocation.parse(itemId)).orElse(null);
        if (item == null) return;
        level.addFreshEntity(new ItemEntity(level, x, y, z, new ItemStack(item, count)));
    }}

    private static void onImpact(ProjectileImpactEvent event) {{
        Projectile projectile = event.getProjectile();
        if (!projectile.getClass().getSimpleName().equals("ConvertedProjectileEntityCage")) return;
        Level level = projectile.level();
        if (level.isClientSide) return;
        HitResult hit = event.getRayTraceResult();
        double x = hit.getLocation().x, y = hit.getLocation().y, z = hit.getLocation().z;
        if (hit instanceof EntityHitResult entityHit) {{
            Entity target = entityHit.getEntity();
            if (target == projectile.getOwner()) return;
            Rule rule = null;
            if (!(target instanceof Player)) {{
                for (Rule candidate : RULES) {{
                    if (ruleType(candidate.entityClass()) == target.getType()) {{ rule = candidate; break; }}
                }}
            }}
            if (rule != null && level.random.nextInt(10) >= rule.failTenths()) {{
                target.discard();
                drop(level, x, y + 0.25, z, rule.item(), rule.count());
            }} else {{
                drop(level, x, y, z, EMPTY, 1);
            }}
        }} else {{
            drop(level, x, y, z, EMPTY, 1);
        }}
        projectile.discard();
        event.setCanceled(true);
    }}

    private static void onUse(PlayerInteractEvent.RightClickBlock event) {{
        ItemStack held = event.getItemStack();
        Release release = RELEASE.get(BuiltInRegistries.ITEM.getKey(held.getItem()).toString());
        if (release == null) return;
        Level level = event.getLevel();
        if (level.isClientSide) {{
            event.setCancellationResult(InteractionResult.SUCCESS);
            event.setCanceled(true);
            return;
        }}
        EntityType<?> type = release.name().isEmpty() ? vanillaId(release.vanillaId()) : byCompact("{mod_id}", release.name());
        if (type == null && !release.name().isEmpty()) type = vanillaByName(release.name());
        if (type == null) return;
        BlockPos pos = event.getPos();
        Entity entity = type.create(level);
        if (entity == null) return;
        entity.moveTo(pos.getX() + 0.5, pos.getY() + 1.1, pos.getZ() + 0.5, level.random.nextFloat() * 360.0F, 0.0F);
        if (entity instanceof Mob mob && level instanceof ServerLevel server) {{
            mob.finalizeSpawn(server, server.getCurrentDifficultyAt(pos), MobSpawnType.MOB_SUMMONED, null);
            if (held.has(DataComponents.CUSTOM_NAME)) mob.setCustomName(held.get(DataComponents.CUSTOM_NAME));
        }}
        level.addFreshEntity(entity);
        drop(level, entity.getX(), entity.getY(), entity.getZ(), EMPTY, 1);
        if (!event.getEntity().getAbilities().instabuild) held.shrink(1);
        event.setCancellationResult(InteractionResult.SUCCESS);
        event.setCanceled(true);
    }}

    private static EntityType<?> vanillaByName(String name) {{
        return byCompact("minecraft", name);
    }}
}}
"#, empty_q = quote(&empty));
    let root = output_root.join("src/main/java").join(package.replace('.', "/"));
    fs::write(root.join("registry/LegacyCages.java"), java).context("writing LegacyCages.java")?;
    let entry_path = root.join("NeoForgeMod.java");
    let mut entry = fs::read_to_string(&entry_path)?;
    let constructor = "public NeoForgeMod(IEventBus modEventBus) {";
    if !entry.contains("LegacyCages.register();") && entry.contains(constructor) {
        entry = entry.replacen(constructor, &format!("{constructor}\n        {package}.registry.LegacyCages.register();"), 1);
        fs::write(&entry_path, entry)?;
    }
    let rel = package.replace('.', "/");
    Ok(vec![format!("src/main/java/{rel}/registry/LegacyCages.java"), format!("src/main/java/{rel}/NeoForgeMod.java")])
}
