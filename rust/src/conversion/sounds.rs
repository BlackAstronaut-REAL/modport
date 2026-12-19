//! Shared normalization of legacy sound event identifiers.

/// Normalize a legacy sound identifier into a resource path, omitting known
/// vanilla legacy sound names that should resolve to Minecraft's sound events.
pub fn normalize_legacy_sound_id(raw: &str) -> Option<String> {
    if crate::source::forge::v1_12_2::audio::sound_events::vanilla_sound_constant(raw).is_some() {
        return None;
    }
    let name = raw.rsplit_once(':').map(|(_, name)| name).unwrap_or(raw).trim();
    if name.is_empty()
        || name.starts_with("mob.")
        || name.starts_with("random.")
        || name.starts_with("step.")
    {
        return None;
    }
    let cleaned: String = name
        .to_ascii_lowercase()
        .chars()
        .map(|ch| if ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-' | '.' | '/') { ch } else { '_' })
        .collect();
    Some(cleaned)
}
