use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use super::{template_normalized, FactTemplateProjectionAlternative};

/// A template's `projection` block (CONTRACT C15): the data that turns a filled
/// template into the stored fact's searchable subject, predicate and object.
/// Swift: `FactTemplateProjectionRule`; shared vector
/// `Tests/Conformance/template_projection_v2.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FactTemplateProjectionRule {
    /// Field names in preference order; the first non-empty one is the subject.
    pub subject: Vec<String>,
    /// Alternatives in order; the first whose object field is non-empty and
    /// whose `when` holds gives the predicate and object.
    pub predicates: Vec<FactTemplateProjectionAlternative>,
}
impl FactTemplateProjectionRule {
    /// The raw (unnormalised) triple for `fields`. "Non-empty" is untrimmed, the
    /// rule the storage guard uses. Empty strings when no subject
    /// field or no alternative qualifies; the predicate is empty exactly when
    /// the object is. Swift: `FactTemplateProjectionRule.project`.
    pub fn project(&self, fields: &BTreeMap<String, String>) -> (String, String, String) {
        let filled = |f: &str| fields.get(f).filter(|v| !v.is_empty()).cloned();
        let subject = self.subject.iter().find_map(|f| filled(f)).unwrap_or_default();
        for alternative in &self.predicates {
            let Some(object) = filled(&alternative.object) else { continue };
            if let Some(when) = &alternative.when {
                let value = template_normalized(fields.get(&when.field).map(String::as_str).unwrap_or(""));
                if !when.values.contains(&value) {
                    continue;
                }
            }
            return (subject, alternative.predicate.clone(), object);
        }
        (subject, String::new(), String::new())
    }
}
