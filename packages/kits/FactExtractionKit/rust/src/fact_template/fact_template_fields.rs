use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use super::FactTemplateSelection;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FactTemplateFields {
    pub fields: Vec<String>,
    pub field_types: BTreeMap<String, String>,
    pub required_fields: Vec<String>,
    #[serde(default)]
    pub required_any_of: Vec<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model_list_alias: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub model_field_aliases: BTreeMap<String, String>,
}
impl FactTemplateFields {
    pub fn model_field<'a>(&'a self, canonical: &'a str) -> &'a str {
        self.model_field_aliases
            .get(canonical)
            .map(String::as_str)
            .unwrap_or(canonical)
    }
    pub fn model_key(&self, selection: &FactTemplateSelection) -> String {
        self.model_list_alias
            .clone()
            .unwrap_or_else(|| selection.key())
    }
}
