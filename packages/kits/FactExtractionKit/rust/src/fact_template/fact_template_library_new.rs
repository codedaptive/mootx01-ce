use std::collections::{BTreeMap, BTreeSet};

use super::invalid_library::invalid_library;
use super::{FactTemplateDefinition, FactTemplateFields, FactTemplateLibrary, FactTemplateLibraryError};

impl FactTemplateLibrary {
    /// Validates, first refusal wins: a non-empty library and digest; one
    /// schema version, and it is `SCHEMA_VERSION` (`version_refusal`);
    /// structure; bits: every bit in 0..=62 (checked in template-name order)
    /// and no bit shared (checked in bit order); each template's shape in
    /// template-name order (`shape_refusal`); each template's projection block
    /// in template-name order (`projection_refusal`).
    pub fn new(
        definitions: Vec<FactTemplateDefinition>,
        digest: String,
    ) -> Result<Self, FactTemplateLibraryError> {
        fn id(s: &str) -> bool {
            !s.is_empty()
                && s.bytes()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_')
        }
        fn valid(l: &FactTemplateFields) -> bool {
            let fields: BTreeSet<_> = l.fields.iter().collect();
            !fields.is_empty()
                && l.model_list_alias
                    .as_ref()
                    .map_or(true, |v| !v.trim().is_empty())
                && l.model_field_aliases.keys().all(|k| fields.contains(k))
                && l.model_field_aliases.values().all(|v| !v.trim().is_empty())
                && l.fields
                    .iter()
                    .map(|f| l.model_field(f))
                    .collect::<BTreeSet<_>>()
                    .len()
                    == fields.len()
                && fields.len() == l.fields.len()
                && l.fields.iter().all(|f| id(f))
                && l.field_types.keys().collect::<BTreeSet<_>>() == fields
                && l.field_types.values().all(|v| v == "string")
                && !l.required_fields.is_empty()
                && l.required_fields.iter().all(|f| fields.contains(f))
                && l.required_any_of
                    .iter()
                    .all(|g| !g.is_empty() && g.iter().all(|f| fields.contains(f)))
        }
        if definitions.is_empty() || digest.is_empty() {
            return Err(invalid_library("empty template library"));
        }
        if let Some(refusal) =
            Self::version_refusal(definitions.iter().map(|d| (d.template.as_str(), d.schema_version)))
        {
            return Err(refusal);
        }
        let mut templates = BTreeMap::new();
        for d in definitions {
            let base = FactTemplateFields {
                fields: d.fields.clone(),
                field_types: d.field_types.clone(),
                required_fields: d.required_fields.clone(),
                required_any_of: d.required_any_of.clone(),
                model_list_alias: d.model_list_alias.clone(),
                model_field_aliases: d.model_field_aliases.clone(),
            };
            if !id(&d.template)
                || d.parent.is_empty()
                || !valid(&base)
                || !d.variants.iter().all(|(k, v)| id(k) && valid(v))
                || templates.contains_key(&d.template)
            {
                return Err(invalid_library("invalid template library"));
            }
            templates.insert(d.template.clone(), d);
        }
        // `templates` is a BTreeMap, so this walk is in template-name order.
        if let Some(bad) = templates.values().find(|d| !(0..=Self::MAXIMUM_BIT).contains(&d.bit)) {
            return Err(FactTemplateLibraryError::InvalidBit { template: bad.template.clone(), bit: bad.bit });
        }
        let mut holders: BTreeMap<i64, Vec<String>> = BTreeMap::new();
        for d in templates.values() {
            holders.entry(d.bit).or_default().push(d.template.clone());
        }
        if let Some((bit, names)) = holders.into_iter().find(|(_, names)| names.len() > 1) {
            return Err(FactTemplateLibraryError::DuplicateBit { bit, templates: names });
        }
        if let Some(refusal) = templates.values().find_map(Self::shape_refusal) {
            return Err(refusal);
        }
        if let Some(refusal) = templates.values().find_map(Self::projection_refusal) {
            return Err(refusal);
        }
        Ok(Self { templates, digest })
    }
}
