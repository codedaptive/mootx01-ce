use super::FactQualificationLabel;
use crate::{FactShapeCatalog, ShapedFactRequest};
use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactQualificationRequest {
    pub source: ShapedFactRequest,
    pub package_id: String,
    pub provider_recipe_id: String,
    pub task_recipe_id: String,
    pub catalog_version: u32,
    pub catalog_digest: String,
}

impl FactQualificationRequest {
    pub fn new(source: ShapedFactRequest, package_id: impl Into<String>,
        provider_recipe_id: impl Into<String>, task_recipe_id: impl Into<String>) -> Self {
        Self { source, package_id: package_id.into(), provider_recipe_id: provider_recipe_id.into(),
            task_recipe_id: task_recipe_id.into(), catalog_version: FactShapeCatalog::VERSION,
            catalog_digest: FactShapeCatalog::DIGEST.into() }
    }
    pub fn labels(&self) -> Vec<FactQualificationLabel> {
        let wanted: BTreeSet<_> = self.source.shape_ids.iter().map(String::as_str).collect();
        FactShapeCatalog::SHAPES.iter().filter(|shape| wanted.contains(shape.id)).map(|shape|
            FactQualificationLabel { id: shape.id.into(), text: shape.criterion.into() }).collect()
    }
    pub fn input_identity(&self) -> String {
        let mut bytes = Vec::new();
        fn append(bytes: &mut Vec<u8>, value: &str) {
            bytes.extend(value.len().to_string().as_bytes());
            bytes.push(b':'); bytes.extend(value.as_bytes());
        }
        for value in [&self.source.source_revision.estate_id,
            &self.source.source_revision.source_id,
            &self.source.source_revision.content_digest,
            &self.source.source_revision.context_revision,
            &self.source.request.source_id, &self.source.request.source_digest,
            &self.source.request.source_text, &self.source.catalog_id] {
            append(&mut bytes, value);
        }
        append(&mut bytes, self.source.language_hint.as_deref().unwrap_or(""));
        append(&mut bytes, self.source.attribution.as_deref().unwrap_or(""));
        append(&mut bytes, self.source.source_context.as_deref().unwrap_or(""));
        append(&mut bytes, &self.source.request.maximum_facts.to_string());
        append(&mut bytes, &self.source.work_budget.maximum_input_tokens.to_string());
        append(&mut bytes, &self.source.work_budget.maximum_chunks.to_string());
        append(&mut bytes, &self.source.work_budget.maximum_facts.to_string());
        append(&mut bytes, &self.source.work_budget.deadline_unix_milliseconds.map(|value| value.to_string()).unwrap_or_default());
        for value in [&self.package_id, &self.provider_recipe_id, &self.task_recipe_id] {
            append(&mut bytes, value);
        }
        append(&mut bytes, &self.catalog_version.to_string());
        append(&mut bytes, &self.catalog_digest);
        for label in self.labels() {
            append(&mut bytes, &label.id); append(&mut bytes, &label.text);
        }
        for span in &self.source.request.eligible_source_spans {
            append(&mut bytes, &format!("{}:{}:{}:{}", span.start, span.end,
                span.start_utf8_byte, span.end_utf8_byte));
        }
        let mut hash: u64 = 0xcbf29ce484222325;
        for byte in bytes { hash = (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3); }
        format!("{hash:016x}")
    }
}
