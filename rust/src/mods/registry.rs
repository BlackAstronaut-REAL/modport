//! Dispatches narrowly scoped known-mod adapters after generic conversion.
//!
//! Generic scanners must not inspect a mod ID to select behavior. Explicit
//! adapters live under `mods/<id>` and are selected here from recovered project
//! metadata before writing target-specific compatibility code.

use anyhow::Result;
use std::path::Path;

type AdapterWriter = fn(&Path, &str, &str) -> Result<usize>;
type AdapterMatcher = fn(&str, &str) -> bool;

struct ModAdapter {
    id: &'static str,
    matches: AdapterMatcher,
    write: Option<AdapterWriter>,
    success_message: &'static str,
    error_message: &'static str,
}

fn is_orespawn(mod_id: &str, package: &str) -> bool {
    mod_id.eq_ignore_ascii_case("orespawn") || package.to_ascii_lowercase().contains("orespawn")
}

fn is_lost_infinity(mod_id: &str, package: &str) -> bool {
    mod_id.to_ascii_lowercase().replace('_', "") == "lostinfinity"
        || package.to_ascii_lowercase().contains("lostinfinity")
}

const ADAPTERS: &[ModAdapter] = &[ModAdapter {
    id: "orespawn",
    matches: is_orespawn,
    write: Some(crate::mods::orespan::miners_dream::write),
    success_message: "Mod-specific: OreSpawn /minersdream command to choose which blocks Miner's Dream destroys.",
    error_message: "Could not add mod-specific extras",
}, ModAdapter {
    id: "lost_infinity",
    matches: is_lost_infinity,
    write: None,
    success_message: "",
    error_message: "",
}];

/// Returns whether a known-mod adapter is active for this project identity.
pub fn is_adapter_active(adapter_id: &str, mod_id: &str, package: &str) -> bool {
    ADAPTERS.iter().find(|adapter| adapter.id == adapter_id)
        .is_some_and(|adapter| (adapter.matches)(mod_id, package))
}

/// Runs only adapters whose project identity matches the detected mod metadata.
/// Each adapter retains responsibility for checking whether its specific feature
/// is present in the recovered project before it writes any output.
pub fn write_registered_adapters(output_root: &Path, package: &str, mod_id: &str) -> Vec<String> {
    let mut warnings = Vec::new();
    for adapter in ADAPTERS {
        let Some(writer) = adapter.write else { continue; };
        if !(adapter.matches)(mod_id, package) {
            continue;
        }
        match writer(output_root, package, mod_id) {
            Ok(0) => {}
            Ok(_) => warnings.push(adapter.success_message.to_owned()),
            Err(error) => warnings.push(format!("{}: {error:#}", adapter.error_message)),
        }
    }
    warnings
}

#[cfg(test)]
mod tests {
    use super::{is_lost_infinity, is_orespawn};

    #[test]
    fn recognizes_orespawn_by_mod_id_or_package() {
        assert!(is_orespawn("OreSpawn", "com.example.mod"));
        assert!(is_orespawn("example", "com.orespawn.mod"));
    }

    #[test]
    fn recognizes_lost_infinity_only_by_its_identity() {
        assert!(is_lost_infinity("lostinfinity", "com.example.mod"));
        assert!(is_lost_infinity("example", "xol.lostinfinity.mod"));
        assert!(is_lost_infinity("lost_infinity", "com.example.mod"));
        assert!(!is_lost_infinity("example", "com.example.mod"));
    }

    #[test]
    fn does_not_select_the_orespawn_writer_for_lost_infinity() {
        assert!(!is_orespawn("lostinfinity", "com.lostinfinity"));
    }
}
