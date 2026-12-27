//! Source-level block record shared by legacy scanners and exporters.

use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct BlockSource {
    pub class_name: String,
    pub superclass: String,
    pub registry_name: String,
    pub source_path: String,
    #[serde(skip)]
    pub source_text: String,
}
