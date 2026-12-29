use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use super::{integral_i64, FactTemplateFields, FactTemplateProjectionRule, FactTemplateShape};

/// One template of a schema_version 2 library (contract 2.0.0 C1, C1b). The
/// wire form is the `shared/templates-v4/*.json` set the model lab's reference
/// implementation emits.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FactTemplateDefinition {
    /// The library schema this definition was written for; a loaded
    /// library's definitions all carry `FactTemplateLibrary::SCHEMA_VERSION`.
    /// `i64`, as Swift's `Int`, and read by `integral_i64`.
    #[serde(deserialize_with = "integral_i64")]
    pub schema_version: i64,
    pub template: String,
    pub parent: String,
    /// Factoid or fact; `fields` begins with its slots.
    pub shape: FactTemplateShape,
    /// The template's permanent bit in `kg_facts.template_bitmap` (ADR-037).
    /// Required: a definition without it does not decode. A template keeps
    /// its bit for life and a retired template's bit is never reassigned, so
    /// stored masks stay readable across library versions. `i64` so an
    /// out-of-range value reaches validation instead of failing to parse,
    /// matching Swift's `Int`. Read by `integral_i64`.
    #[serde(deserialize_with = "integral_i64")]
    pub bit: i64,
    pub fields: Vec<String>,
    pub field_types: BTreeMap<String, String>,
    pub required_fields: Vec<String>,
    #[serde(default)]
    pub required_any_of: Vec<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model_list_alias: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub model_field_aliases: BTreeMap<String, String>,
    pub variants: BTreeMap<String, FactTemplateFields>,
    /// How a filled template becomes the stored fact's searchable subject,
    /// predicate and object (CONTRACT C15). Optional only so a definition
    /// without it decodes and the library can refuse it by name
    /// (`FactTemplateLibraryError::ProjectionMissing`); a loaded library's
    /// definitions always carry one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub projection: Option<FactTemplateProjectionRule>,
    /// Slot → word for a slot the template fixes (purchase: `action` →
    /// "bought"). A fixed field is never in the extractor's prompt schema; the
    /// parser sets it from this map, and grounding skips it (the word need not
    /// appear in the text).
    pub fixed: BTreeMap<String, String>,
    /// The template's fields that fit no slot, in order: ordinary payload
    /// fields the extractor fills, never part of the triple.
    pub extras: Vec<String>,
    /// Slot → the v3 field names that feed it, in preference order. Read only
    /// to convert a stored v3 payload (`converted_fields`).
    pub slot_map: BTreeMap<String, Vec<String>>,
}
impl FactTemplateDefinition {
    /// The v4 fields of a stored payload whose fields are v3 names; `None`
    /// when every key is already one of this template's fields, so the
    /// payload is v4 and stays as it is (converting it again would lose
    /// values). Contract 2.0.0 C1b, run by `mootx01 upgrade`: each `slot_map`
    /// slot takes the first source field whose value is non-empty after
    /// trimming whitespace (a field may feed two slots), each `fixed` slot
    /// takes its word, each extra is copied when non-empty after trimming,
    /// every other key is dropped, and values are copied untrimmed. Equal to
    /// the model lab's reference implementation, `shared/common/shapes.py` `to_v4`; shared vector
    /// `Tests/Conformance/template_v4_conversion_v1.json`. Swift:
    /// `FactTemplateDefinition.convertedFields`.
    pub fn converted_fields(&self, stored: &BTreeMap<String, String>) -> Option<BTreeMap<String, String>> {
        if stored.keys().all(|key| self.fields.contains(key)) {
            return None;
        }
        let filled = |key: &String| stored.get(key).filter(|v| !v.trim().is_empty()).cloned();
        let mut converted = self.fixed.clone();
        for (slot, sources) in &self.slot_map {
            if let Some(value) = sources.iter().find_map(filled) {
                converted.insert(slot.clone(), value);
            }
        }
        for extra in &self.extras {
            if let Some(value) = filled(extra) {
                converted.insert(extra.clone(), value);
            }
        }
        Some(converted)
    }
    pub fn layout(&self, variant: Option<&str>) -> Option<FactTemplateFields> {
        match variant {
            Some(v) => self.variants.get(v).cloned(),
            None if self.variants.is_empty() => Some(FactTemplateFields {
                fields: self.fields.clone(),
                field_types: self.field_types.clone(),
                required_fields: self.required_fields.clone(),
                required_any_of: self.required_any_of.clone(),
                model_list_alias: self.model_list_alias.clone(),
                model_field_aliases: self.model_field_aliases.clone(),
            }),
            _ => None,
        }
    }
}
