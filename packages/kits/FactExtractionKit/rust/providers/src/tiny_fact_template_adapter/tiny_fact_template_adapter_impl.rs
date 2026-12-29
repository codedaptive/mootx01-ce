use fact_extraction_kit::{FactExtractionError, FactExtractorModelSpec, FactShapeCatalog, FactWorkBudget, ShapedFactRequest};
use std::{collections::{BTreeMap, BTreeSet}, sync::Arc};

use super::native_fields::native_fields;

pub(super) type Generate = dyn Fn(&str, &FactWorkBudget) -> Result<String, FactExtractionError> + Send + Sync;

pub struct TinyFactTemplateAdapter {
    pub(super) spec: FactExtractorModelSpec,
    pub(super) generate: Arc<Generate>,
}

impl TinyFactTemplateAdapter {
    pub fn new(spec: FactExtractorModelSpec,
        generate: impl Fn(&str, &FactWorkBudget) -> Result<String, FactExtractionError> + Send + Sync + 'static) -> Self {
        Self { spec, generate: Arc::new(generate) }
    }

    /// Stable pure renderer. Empty shape_ids explicitly requests extract-all.
    pub fn render(request: &ShapedFactRequest) -> Result<String, FactExtractionError> {
        crate::specialized_fact_templates::validate(request)?;
        if request.catalog_id != FactShapeCatalog::CATALOG_ID {
            return Err(FactExtractionError::InvalidRequest("unknown fact shape catalog".into()));
        }
        let ids = if request.shape_ids.is_empty() {
            FactShapeCatalog::SHAPES.iter().map(|shape| shape.id.to_owned()).collect::<Vec<_>>()
        } else { request.shape_ids.clone() };
        let unique = ids.iter().collect::<BTreeSet<_>>();
        if ids.len() != unique.len() || ids.iter().any(|id| FactShapeCatalog::shape(id).is_none()) {
            return Err(FactExtractionError::InvalidRequest("requested shape is absent or duplicated".into()));
        }
        let predicates = crate::specialized_fact_templates::authorized_predicates(request)?;
        let mut schema = BTreeMap::<String, serde_json::Value>::new();
        for predicate in predicates {
            let predicate=predicate.as_str();
            let (_, subject, value) = native_fields(predicate);
            schema.insert(crate::specialized_fact_templates::tiny_topic(request,predicate), serde_json::json!([{(subject):"", (value):""}]));
        }
        let output = serde_json::to_string_pretty(&schema)
            .map_err(|error| FactExtractionError::InvalidRequest(error.to_string()))?;
        let context=[request.attribution.as_deref().map(|value|format!("Attribution: {value}")),
            request.source_context.as_deref().map(|value|format!("Context: {value}"))]
            .into_iter().flatten().collect::<Vec<_>>().join("\n");
        // Preserve the trained NuExtract 1.5 skeleton boundary.
        let body = if context.is_empty() { request.request.source_text.clone() }
            else { format!("{context}\n{}", request.request.source_text) };
        Ok(format!("<|input|>\n### Template:\n{output}\n### Text:\n{body}\n\n<|output|>"))
    }
}
