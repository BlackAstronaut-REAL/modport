//! Dispatches narrowly scoped known-mod adapters after generic conversion.
//!
//! Generic scanners must not inspect a mod ID to select behavior. Explicit
//! adapters live under `mods/<id>` and are selected here from recovered project
//! metadata before writing target-specific compatibility code.

use anyhow::Result;
use std::path::Path;

type AdapterWriter = fn(&Path, &str, &str) -> Result<usize>;

struct ModAdapter {
    matches: fn(&str, &str) -> bool,
    write: AdapterWriter,
    success_message: &'static str,
    error_message: &'static str,
}

fn is_orespawn(mod_id: &str, package: &str) -> bool {
    mod_id.eq_ignore_ascii_case("orespawn") || package.to_ascii_lowercase().contains("orespawn")
}

const ADAPTERS: &[ModAdapter] = &[ModAdapter {
    matches: is_orespawn,
    write: crate::mods::orespan::miners_dream::write,
    success_message: "Mod-specific: OreSpawn /minersdream command to choose which blocks Miner's Dream destroys.",
    error_message: "Could not add mod-specific extras",
}];

/// Runs only adapters whose project identity matches the detected mod metadata.
/// Each adapter retains responsibility for checking whether its specific feature
/// is present in the recovered project before it writes any output.
pub fn write_registered_adapters(output_root: &Path, package: &str, mod_id: &str) -> Vec<String> {
    let mut warnings = Vec::new();
    for adapter in ADAPTERS {
        if !(adapter.matches)(mod_id, package) {
            continue;
        }
        match (adapter.write)(output_root, package, mod_id) {
            Ok(0) => {}
            Ok(_) => warnings.push(adapter.success_message.to_owned()),
            Err(error) => warnings.push(format!("{}: {error:#}", adapter.error_message)),
        }
    }
    warnings
}

#[cfg(test)]
mod tests {
    use super::is_orespawn;

    #[test]
    fn recognizes_orespawn_by_mod_id_or_package() {
        assert!(is_orespawn("OreSpawn", "com.example.mod"));
        assert!(is_orespawn("example", "com.orespawn.mod"));
    }

    #[test]
    fn does_not_activate_for_lost_infinity_or_unrelated_mods() {
        assert!(!is_orespawn("lostinfinity", "com.lostinfinity"));
        assert!(!is_orespawn("example", "com.example.mod"));
    }
}
