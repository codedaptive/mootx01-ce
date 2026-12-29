//! `TemplateChoice`: one template a question group offers, with its predicates.
use serde::{Deserialize,Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct TemplateChoice {
    pub id: String,
    pub label: String,
    pub template_id: String,
    pub shape_id: String,
    #[serde(default)]
    pub predicate_ids: Vec<String>,
    #[serde(default)]
    pub extraction_instruction: String,
    #[serde(default)]
    pub fallback_predicate_ids: Vec<String>,
}
impl TemplateChoice {
    /// Call validate before consuming untrusted catalog metadata. Empty primary
    /// metadata preserves the original bank's full canonical-family recipe.
    pub fn primary_predicate_ids(&self) -> Vec<String> {
        if self.predicate_ids.is_empty() {
            fact_extraction_kit::FactShapeCatalog::shape(&self.shape_id)
                .map(|s| s.predicates.iter().map(|p| (*p).to_owned()).collect())
                .unwrap_or_default()
        } else {
            self.predicate_ids
                .iter()
                .cloned()
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect()
        }
    }
    pub fn authorized_predicate_ids(&self) -> Vec<String> {
        self.primary_predicate_ids()
            .into_iter()
            .chain(self.fallback_predicate_ids.iter().cloned())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect()
    }
    pub fn authorized_shape_ids(&self) -> Vec<String> {
        self.authorized_predicate_ids()
            .iter()
            .filter_map(|p| {
                fact_extraction_kit::FactShapeCatalog::shape_for_predicate(p)
                    .map(|s| s.id.to_owned())
            })
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect()
    }
    pub fn validate(&self) -> Result<(), String> {
        use fact_extraction_kit::FactShapeCatalog;
        if self.id.trim().is_empty()
            || self.template_id.trim().is_empty()
            || self.label.trim().is_empty()
            || FactShapeCatalog::shape(&self.shape_id).is_none()
        {
            return Err("invalid template choice identity or shape".into());
        }
        let has_metadata = !self.predicate_ids.is_empty()
            || !self.extraction_instruction.is_empty()
            || !self.fallback_predicate_ids.is_empty();
        if has_metadata
            && (self.predicate_ids.is_empty() || self.extraction_instruction.trim().is_empty())
        {
            return Err("template predicate metadata requires primary predicates and extraction instruction".into());
        }
        let mut primary = BTreeSet::new();
        for p in &self.predicate_ids {
            if !primary.insert(p) || !FactShapeCatalog::contains(&self.shape_id, p) {
                return Err(format!(
                    "invalid primary predicate {p} for {}",
                    self.template_id
                ));
            }
        }
        let mut fallback = BTreeSet::new();
        for p in &self.fallback_predicate_ids {
            if p != "other_fact"
                || primary.contains(p)
                || !fallback.insert(p)
                || FactShapeCatalog::shape_for_predicate(p).is_none()
            {
                return Err(format!(
                    "invalid fallback predicate {p} for {}",
                    self.template_id
                ));
            }
        }
        Ok(())
    }
}
