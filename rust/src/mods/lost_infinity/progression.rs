//! Registry-backed Lost Infinity progression discovery.

use serde::Serialize;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct NativeAncientMapRule {
    pub map_item: String,
    pub biome_type: String,
    pub required_item: String,
    pub boss_token: Option<String>,
    pub spawns_elara: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct NativeBossSummonRule {
    pub token_item: String,
    pub boss_entity: String,
    pub boss_name: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct NativeTrialRule {
    pub trial_item: String,
    pub event_type: u8,
    pub mob_name: String,
    pub basic_entity: String,
    pub deviant_entity: Option<String>,
    pub titan_entity: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct NativeLostInfinityProgressionPlan {
    pub ancient_maps: Vec<NativeAncientMapRule>,
    pub complex_maps: Vec<String>,
    pub element_stone_unpowered: Option<String>,
    pub element_stone_powered: Option<String>,
    pub arena_block: Option<String>,
    pub arena_card: Option<String>,
    pub boss_summons: Vec<NativeBossSummonRule>,
    pub trial_gate: Option<String>,
    pub trial_observer: Option<String>,
    pub trial_items: Vec<NativeTrialRule>,
    pub alignment_dial: Option<String>,
    pub alignment_tile: Option<String>,
    pub maze_token: Option<String>,
    pub elara_entity: Option<String>,
    pub complex_creature_entities: Vec<Option<String>>,
    pub celest_headguard: Option<String>,
    pub armor_sets: Vec<Vec<String>>,
}

fn path(id: &str) -> &str {
    id.rsplit_once(':').map(|(_, value)| value).unwrap_or(id)
}

fn remap(id: &str, target_mod_id: &str) -> String {
    let (namespace, resource) = id.split_once(':').unwrap_or((target_mod_id, id));
    if namespace == "minecraft" { id.to_owned() } else { format!("{target_mod_id}:{resource}") }
}

fn item(ids: &[String], name: &str, target: &str) -> Option<String> {
    ids.iter().find(|id| path(id) == name).map(|id| remap(id, target))
}

fn block(ids: &[String], name: &str, target: &str) -> Option<String> {
    ids.iter().find(|id| path(id) == name).map(|id| remap(id, target))
}

fn simple_class(class: &str) -> &str {
    class.rsplit(['.', '/', '$']).next().unwrap_or(class)
}

fn entity(entities: &[(String, String)], class: &str, target: &str) -> Option<String> {
    entities.iter().find(|(name, _)| simple_class(name) == class)
        .map(|(_, id)| remap(id, target))
}

/// Discover the original LIS progression graph from recovered item, block,
/// armor, and entity registrations. Unsupported/missing registrations are
/// omitted from the plan rather than assigned guessed registry names.
pub fn discover_lost_infinity_progression_plan(
    item_ids: &[String],
    block_ids: &[String],
    armor_set_ids: &[Vec<String>],
    entities: &[(String, String)],
    target_mod_id: &str,
) -> Option<NativeLostInfinityProgressionPlan> {
    let mut ancient_maps = Vec::new();
    let map_specs = [
        ("map_corruption", "MESA", "jeweledskulltrophy", Some("token_urogo"), false),
        ("map_duality", "OCEAN", "elarasnecklace", None, true),
        ("map_aspiration", "MOUNTAIN", "elarasnecklace", None, true),
        ("map_ingenuity", "VOID", "makeshifttrinket", Some("token_velo"), false),
        ("map_misdirection", "MUSHROOM", "etherealmirror", Some("token_rikarus"), false),
        ("map_vengeance", "END", "twinned_jewel", Some("token_nuxuro"), false),
        ("map_dread", "HOT", "engulfed_eye", Some("token_dario"), false),
        ("map_imposition", "SWAMP", "mounted_crystal", Some("token_atlasspire"), false),
        ("map_anxiety", "SNOWY", "frosted_star", Some("token_alestria"), false),
        ("map_retrospection", "SAVANNA", "mix_of_dominance", Some("token_arash"), false),
    ];
    for (map, biome, required, token, elara) in map_specs {
        let (Some(map_item), Some(required_item)) = (
            item(item_ids, map, target_mod_id),
            item(item_ids, required, target_mod_id),
        ) else { continue; };
        let boss_token = token.and_then(|token| item(item_ids, token, target_mod_id));
        if !elara && boss_token.is_none() { continue; }
        ancient_maps.push(NativeAncientMapRule {
            map_item, biome_type: biome.to_owned(), required_item, boss_token, spawns_elara: elara,
        });
    }

    let complex_maps = [
        "map_ambition", "map_perception", "map_anticipation", "map_cruelty", "map_resolve",
    ].iter().filter_map(|name| item(item_ids, name, target_mod_id)).collect::<Vec<_>>();

    let boss_specs = [
        ("token_urogo", "EntityUrogo", "Urogo"),
        ("token_velo", "EntityVelo", "Velo"),
        ("token_rikarus", "EntityRikarus", "Rikarus"),
        ("token_nuxuro", "EntityNuxuro", "Nuxuro"),
        ("token_dario", "EntityDarrio", "Darrio"),
        ("token_atlasspire", "EntityAtlasSpire", "The Atlas Spire"),
        ("token_alestria", "EntityAlestria", "Alestria"),
        ("token_arash", "EntityArash", "Arash"),
        ("token_vycellia", "EntityVycellia", "Vycellia"),
        ("token_ozor", "EntityOzor", "Ozor"),
        ("token_thundyron", "EntityThundyron", "Thundyron"),
        ("token_barul", "EntityBarul", "Barul"),
        ("token_cryonus", "EntityCryonus", "Cryonus"),
    ];
    let boss_summons = boss_specs.iter().filter_map(|(token, class, name)| Some(
        NativeBossSummonRule {
            token_item: item(item_ids, token, target_mod_id)?,
            boss_entity: entity(entities, class, target_mod_id)?,
            boss_name: (*name).to_owned(),
        }
    )).collect::<Vec<_>>();

    let trial_specs = [
        ("trialblaze", "Blaze", "minecraft:blaze", "EntityDeviantBlaze", "EntityTitanBlaze"),
        ("trialskeleton", "Skeleton", "minecraft:skeleton", "EntityDeviantSkeleton", "EntityTitanSkeleton"),
        ("trialspider", "Spider", "minecraft:spider", "EntityDeviantSpider", "EntityTitanSpider"),
        ("trialcreeper", "Creeper", "minecraft:creeper", "EntityDeviantCreeper", "EntityTitanCreeper"),
        ("trialenderman", "Enderman", "minecraft:enderman", "EntityDeviantEnderman", "EntityTitanEnderman"),
        ("trialllama", "Llama", "minecraft:llama", "EntityDeviantLlama", "EntityTitanLlama"),
        ("trialmagmacube", "Magma Cube", "minecraft:magma_cube", "EntityDeviantMagmacube", "EntityTitanMagmacube"),
        ("trialpigman", "Pigman", "minecraft:zombified_piglin", "EntityDeviantPiglin", "EntityTitanPiglin"),
        ("trialstray", "Stray", "minecraft:stray", "EntityDeviantStray", "EntityTitanStray"),
        ("trialvex", "Vex", "minecraft:vex", "EntityDeviantVex", "EntityTitanVex"),
        ("trialzombie", "Zombie", "minecraft:zombie", "EntityDeviantZombie", "EntityTitanZombie"),
        ("trialshulker", "Shulker", "minecraft:shulker", "EntityDeviantShulker", "EntityTitanShulker"),
    ];
    let trial_items = trial_specs.iter().enumerate().filter_map(|(index, (item_name, name, basic, deviant, titan))| Some(
        NativeTrialRule {
            trial_item: item(item_ids, item_name, target_mod_id)?,
            event_type: index as u8,
            mob_name: (*name).to_owned(),
            basic_entity: (*basic).to_owned(),
            deviant_entity: entity(entities, deviant, target_mod_id),
            titan_entity: entity(entities, titan, target_mod_id),
        }
    )).collect::<Vec<_>>();

    let element_stone_unpowered = item(item_ids, "element_stone_unpowered", target_mod_id);
    let element_stone_powered = item(item_ids, "element_stone", target_mod_id);
    let arena_block = block(block_ids, "arena_summoner", target_mod_id);
    let arena_card = item(item_ids, "arenacard", target_mod_id);
    let trial_gate = block(block_ids, "trialgate", target_mod_id);
    let trial_observer = entity(entities, "EntityTrialObserver", target_mod_id);
    let alignment_dial = block(block_ids, "alignment_dial_game", target_mod_id);
    let alignment_tile = block(block_ids, "alignment_tile", target_mod_id);
    let maze_token = item(item_ids, "maze_token", target_mod_id);
    let elara_entity = entity(entities, "EntityElara", target_mod_id);
    let complex_creature_entities = [
        "EntityGrappler", "EntityShimmer", "EntityHurler", "EntityEssenceDweller",
        "EntityCrawker", "EntityHypnosaur", "EntityGravhead", "EntityRavager", "EntityFlutterfyre",
    ].iter().map(|class| entity(entities, class, target_mod_id)).collect::<Vec<_>>();
    let celest_headguard = item(item_ids, "celestialheadguard", target_mod_id);
    let armor_sets = armor_set_ids.iter()
        .filter(|set| set.len() >= 4)
        .map(|set| set.iter().map(|id| remap(id, target_mod_id)).collect())
        .collect::<Vec<Vec<String>>>();

    let has_stone = element_stone_unpowered.is_some() && element_stone_powered.is_some();
    let has_trial = trial_gate.is_some() && trial_observer.is_some() && !trial_items.is_empty();
    let has_boss_arena = arena_block.is_some() && !boss_summons.is_empty();
    let has_maps = !ancient_maps.is_empty() || !complex_maps.is_empty();
    let has_alignment = alignment_dial.is_some() && alignment_tile.is_some()
        && maze_token.is_some() && !complex_maps.is_empty();

    if !(has_stone || has_trial || has_boss_arena || has_maps || has_alignment) {
        return None;
    }
    Some(NativeLostInfinityProgressionPlan {
        ancient_maps, complex_maps, element_stone_unpowered, element_stone_powered,
        arena_block, arena_card, boss_summons, trial_gate, trial_observer, trial_items,
        alignment_dial, alignment_tile, maze_token, elara_entity, complex_creature_entities,
        celest_headguard, armor_sets,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ids(values: &[&str]) -> Vec<String> { values.iter().map(|v| (*v).to_owned()).collect() }

    #[test]
    fn maps_and_bosses_are_remapped_to_the_target_namespace() {
        let items = ids(&[
            "lostinfinity:map_corruption", "lostinfinity:jeweledskulltrophy", "lostinfinity:token_urogo",
            "lostinfinity:map_duality", "lostinfinity:elarasnecklace",
        ]);
        let entities = vec![
            ("EntityUrogo".into(), "lostinfinity:urogo".into()),
            ("EntityElara".into(), "lostinfinity:elara".into()),
        ];
        let plan = discover_lost_infinity_progression_plan(&items, &[], &[], &entities, "lis").unwrap();
        assert_eq!(plan.ancient_maps.len(), 2);
        assert_eq!(plan.ancient_maps[0].boss_token.as_deref(), Some("lis:token_urogo"));
        assert_eq!(plan.ancient_maps[1].spawns_elara, true);
        assert_eq!(plan.boss_summons[0].boss_entity, "lis:urogo");
    }

    #[test]
    fn discovers_all_ten_ancient_maps_and_thirteen_token_bosses() {
        let items = ids(&[
            "lostinfinity:map_corruption", "lostinfinity:map_duality",
            "lostinfinity:map_aspiration", "lostinfinity:map_ingenuity",
            "lostinfinity:map_misdirection", "lostinfinity:map_vengeance",
            "lostinfinity:map_dread", "lostinfinity:map_imposition",
            "lostinfinity:map_anxiety", "lostinfinity:map_retrospection",
            "lostinfinity:jeweledskulltrophy", "lostinfinity:elarasnecklace",
            "lostinfinity:makeshifttrinket", "lostinfinity:etherealmirror",
            "lostinfinity:twinned_jewel", "lostinfinity:engulfed_eye",
            "lostinfinity:mounted_crystal", "lostinfinity:frosted_star",
            "lostinfinity:mix_of_dominance", "lostinfinity:token_urogo",
            "lostinfinity:token_velo", "lostinfinity:token_rikarus",
            "lostinfinity:token_nuxuro", "lostinfinity:token_dario",
            "lostinfinity:token_atlasspire", "lostinfinity:token_alestria",
            "lostinfinity:token_arash", "lostinfinity:token_vycellia",
            "lostinfinity:token_ozor", "lostinfinity:token_thundyron",
            "lostinfinity:token_barul", "lostinfinity:token_cryonus",
        ]);
        let classes = [
            "EntityUrogo", "EntityVelo", "EntityRikarus", "EntityNuxuro",
            "EntityDarrio", "EntityAtlasSpire", "EntityAlestria", "EntityArash",
            "EntityVycellia", "EntityOzor", "EntityThundyron", "EntityBarul",
            "EntityCryonus",
        ];
        let entities = classes.iter().map(|class| {
            ((*class).to_owned(), format!("lostinfinity:{}", class.trim_start_matches("Entity").to_lowercase()))
        }).collect::<Vec<_>>();
        let plan = discover_lost_infinity_progression_plan(&items, &[], &[], &entities, "lis").unwrap();
        assert_eq!(plan.ancient_maps.len(), 10);
        assert_eq!(plan.ancient_maps.iter().filter(|map| map.spawns_elara).count(), 2);
        assert_eq!(plan.boss_summons.len(), 13);
    }

    #[test]
    fn trial_item_event_types_keep_the_original_twelve_entry_order() {
        let trial_names = [
            "trialblaze", "trialskeleton", "trialspider", "trialcreeper",
            "trialenderman", "trialllama", "trialmagmacube", "trialpigman",
            "trialstray", "trialvex", "trialzombie", "trialshulker",
        ];
        let items = trial_names.iter().map(|name| format!("lostinfinity:{name}")).collect::<Vec<_>>();
        let blocks = ids(&["lostinfinity:trialgate"]);
        let entities = vec![("EntityTrialObserver".to_owned(), "lostinfinity:trialobserver".to_owned())];
        let plan = discover_lost_infinity_progression_plan(&items, &blocks, &[], &entities, "lis").unwrap();
        assert_eq!(plan.trial_items.len(), 12);
        assert_eq!(plan.trial_items[3].event_type, 3);
        assert_eq!(plan.trial_items[3].basic_entity, "minecraft:creeper");
        assert_eq!(plan.trial_items[7].mob_name, "Pigman");
        assert_eq!(plan.trial_items[11].event_type, 11);
    }

    #[test]
    fn discovers_element_stone_trials_alignment_and_boss_arena() {
        let items = ids(&[
            "lostinfinity:element_stone_unpowered", "lostinfinity:element_stone",
            "lostinfinity:trialblaze", "lostinfinity:arenacard",
            "lostinfinity:map_ambition", "lostinfinity:maze_token", "lostinfinity:token_urogo",
        ]);
        let blocks = ids(&[
            "lostinfinity:arena_summoner", "lostinfinity:trialgate",
            "lostinfinity:alignment_dial_game", "lostinfinity:alignment_tile",
        ]);
        let entities = vec![
            ("EntityTrialObserver".into(), "lostinfinity:trial_observer".into()),
            ("EntityDeviantBlaze".into(), "lostinfinity:deviant_blaze".into()),
            ("EntityTitanBlaze".into(), "lostinfinity:titan_blaze".into()),
            ("EntityUrogo".into(), "lostinfinity:urogo".into()),
        ];
        let plan = discover_lost_infinity_progression_plan(&items, &blocks, &[], &entities, "lis").unwrap();
        assert_eq!(plan.element_stone_unpowered.as_deref(), Some("lis:element_stone_unpowered"));
        assert_eq!(plan.trial_items.len(), 1);
        assert_eq!(plan.trial_observer.as_deref(), Some("lis:trial_observer"));
        assert_eq!(plan.alignment_dial.as_deref(), Some("lis:alignment_dial_game"));
        assert_eq!(plan.boss_summons.len(), 1);
    }

    #[test]
    fn all_five_complex_maps_are_recognized() {
        let items = ids(&[
            "lostinfinity:map_ambition", "lostinfinity:map_perception",
            "lostinfinity:map_anticipation", "lostinfinity:map_cruelty", "lostinfinity:map_resolve",
        ]);
        let plan = discover_lost_infinity_progression_plan(&items, &[], &[], &[], "lis").unwrap();
        assert_eq!(plan.complex_maps.len(), 5);
    }
}
