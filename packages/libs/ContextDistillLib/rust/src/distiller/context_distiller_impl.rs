//! `ContextDistiller`: construction, `distill`, and the complete-form branch.

use serde_json::json;
use crate::complete_content::ReferenceExpansionLimits;
use crate::converter::ContextDistillConverter;
use crate::digest::{estimate_tokens, source_digest};
use crate::input::DistillationInput;
use crate::shape::classify_record;
use super::context_distiller::ContextDistiller;
use super::distilled_representation::DistilledRepresentation;
use super::combine::combine;

impl ContextDistiller {
    pub(super) fn complete_representation(&self, input: &DistillationInput, converter: ContextDistillConverter) -> DistilledRepresentation {
        let source = &input.original;
        let reduced = crate::complete_content::CompleteContentReducer::distill(
            source, self.reference_expansion_limits, estimate_tokens,
        ).ok();
        let core = reduced.as_ref().map(|r| r.text.as_str()).unwrap_or(source);
        let trailer = &input.enrichment_trailer;
        let combined = combine(core, trailer);
        let bytes = source.len();
        DistilledRepresentation {
            schema_version: converter.schema_version(), converter_version: converter.converter_version().into(),
            ruleset_version: "complete-form-visible-v6".into(), converter_id: converter.id().into(),
            source_sha256: source_digest(source),
            shape: serde_json::to_value(classify_record(source)).expect("shape serializes"),
            span_offset_unit: "unicode-code-point".into(), span_utf8_offset_unit: "byte".into(),
            selected_source_spans: if source.is_empty() { json!([]) } else { json!([{
                "start": 0, "end": source.chars().count(), "start_utf8_byte": 0,
                "end_utf8_byte": bytes, "kind": "complete-source"
            }]) },
            compact_core: core.into(), applied_enrichment_trailer: trailer.clone(),
            ai_text: combined.clone(), mining_body: combined.clone(),
            metrics: json!({"original_bytes": bytes, "original_tokens_est": estimate_tokens(source),
                "core_bytes": core.len(), "trailer_bytes": trailer.len(), "applied_trailer_bytes": trailer.len(),
                "distilled_bytes": combined.len(), "distilled_tokens_est": estimate_tokens(&combined),
                "compression_ratio_ppm": if bytes == 0 { 0 } else { combined.len() * 1_000_000 / bytes }}),
            selection_details: json!({"mode": "complete-form", "complete": true,
                "rendering": "complete-form-visible-v6", "count_unit": "tokens_estimate",
                "model_assistance": false, "fallback_unchanged": reduced.is_none()}),
        }
    }
    /// Creates a distiller with the caller's complete-form expansion limits.
    pub fn new(limits: ReferenceExpansionLimits) -> Self {
        Self { reference_expansion_limits: limits }
    }

    /// Distils one estate record through the converter's candidate branch.
    ///
    /// # Parameters
    ///
    /// - `input`: Source text (`original`) and raw enrichment trailer.
    /// - `converter`: Explicit converter variant: `CompleteFormV6` for the
    ///   complete form, or `IntentSpanV23Attributed` for the v23.2 attributed
    ///   intent span.
    ///
    /// # Returns
    ///
    /// A `DistilledRepresentation` whose fields match the oracle JSONL schema
    /// for the selected candidate.
    ///
    /// For `IntentSpanV23Attributed`, mirrors the oracle's
    /// `intent-span-v23-attributed` candidate: selection uses `peer_dialogue=True`;
    /// peer-dialogue output is rendered as attributed prose before `_combine`.
    pub fn distill(
        &self,
        input: &DistillationInput,
        converter: ContextDistillConverter,
    ) -> DistilledRepresentation {
        self.distill_with_selection_budget(input, converter, false)
    }
}
