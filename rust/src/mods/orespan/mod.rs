//! Confirmed OreSpawn-specific handlers. legacy_code_structures includes a
//! reusable interpreter that must be extracted before its final move.

pub mod blocks {
    pub use crate::{legacy_block_tints, legacy_vanilla_machines};
}

pub mod entities {
    pub use crate::{legacy_mob_stats, legacy_spawn_eggs, legacy_spawn_rules};
}

pub mod items {
    pub use crate::{legacy_food_effects, legacy_item_uses, legacy_sword_hits, legacy_ultimate_bow};
}

pub mod worldgen {
    pub use crate::{
        legacy_beaver_chop, legacy_cages, legacy_chaos_dimension, legacy_chest_loot,
        legacy_code_structures, legacy_crystal_dungeon, legacy_ore_gen, legacy_skylands,
        legacy_veggies,
    };
}

pub use crate::mod_specific as miners_dream;
