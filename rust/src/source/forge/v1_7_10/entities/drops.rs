//! Adapts Forge 1.7.10 source mob drops to the shared drop-body converter.

use std::{collections::BTreeMap, path::{Path, PathBuf}};

use anyhow::Result;

use crate::source::forge::v1_7_10::recipes::{build_resolver, registration_texts};

/// Convert decompiled 1.7.10 `dropFewItems` bodies using the versioned item resolver.
pub fn write(
    output_root: &Path,
    package: &str,
    mod_id: &str,
    java_files: &BTreeMap<String, PathBuf>,
) -> Result<(usize, usize)> {
    let texts = registration_texts(java_files);
    let resolver = build_resolver(&texts, output_root, mod_id)?;
    crate::source::forge::common::entities::drops::write_with_resolver(
        output_root,
        package,
        mod_id,
        java_files,
        &resolver,
    )
}
