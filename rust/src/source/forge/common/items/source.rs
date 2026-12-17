//! Source-level equipment record shared by legacy scanners and exporters.

use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct EquipmentSource {
    pub class_name: String,
    pub superclass: String,
    pub registry_name: String,
    pub element_type: String,
    pub tool_type: Option<String>,
    pub source_path: String,
    #[serde(skip)]
    pub source_text: String,
}
