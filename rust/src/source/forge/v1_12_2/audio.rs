//! Forge 1.12.2 SoundEvents mappings and legacy sound-name aliases.

pub mod sound_events;

/// Historical nested path retained for consumers of the source namespace.
pub mod legacy_sounds {
    pub use super::sound_events::*;
}

pub use self::sound_events::{legacy_sounds_java, vanilla_sound_constant};
