//! `ContextDistiller::distill_with_selection_budget`: the intent-span branch, and dispatch to
//! the complete form.
//! Over 150 lines: one method, kept whole: splitting it would change its logic.

use serde_json::{json, Value};
use crate::atoms::intent_atoms_with_peer_dialogue;
use crate::converter::ContextDistillConverter;
use crate::digest::{estimate_tokens, source_digest};
use crate::input::DistillationInput;
use crate::selection::intent_span_selection_with_budget;
use crate::shape::classify_record;
use super::context_distiller::ContextDistiller;
use super::distilled_representation::DistilledRepresentation;
use super::combine::combine;
use super::project_intent_trailer::project_intent_trailer;
use super::render_peer_attributed_prose::render_peer_attributed_prose;

impl ContextDistiller {
    /// Recall admits whole documents with at most 1,500 atoms. More fragmented
    /// inputs remain intact; there is no byte-size or selector-work cutoff.
    pub fn distill_with_selection_budget(
        &self,
        input: &DistillationInput,
        converter: ContextDistillConverter,
        bounded: bool,
    ) -> DistilledRepresentation {
        let source = &input.original;
        let trailer = &input.enrichment_trailer;
        if converter == ContextDistillConverter::CompleteFormV6 {
            return self.complete_representation(input, converter);
        }
        let peer_dialogue = matches!(
            converter, ContextDistillConverter::IntentSpanV23Attributed);

        // Step 1: Shape classification.
        // Mirrors Python: decision = classify_record(record.content)
        let shape_decision = classify_record(source);
        let shape_value: Value = serde_json::to_value(&shape_decision)
            .expect("ShapeDecision must be serialisable");

        // Step 2: Build projection source: the derived answer span is blanked out.
        let source_chars: Vec<char> = source.chars().collect();
        let atoms_result = intent_atoms_with_peer_dialogue(source, peer_dialogue);
        let mode_details = &atoms_result.mode_details;

        let mut excluded_projection_spans: Vec<Value> = Vec::new();
        let projection_chars: Vec<char> = if let Some(omitted) = mode_details.get("derived_answer_omitted") {
            if let (Some(start_v), Some(end_v)) = (omitted.get("start"), omitted.get("end")) {
                if let (Some(start), Some(end)) = (start_v.as_u64(), end_v.as_u64()) {
                    let start = start as usize;
                    let end = end as usize;
                    if start <= end && end <= source_chars.len() {
                        excluded_projection_spans.push(json!({
                            "start": start,
                            "end": end,
                            "reason": "generated-transform-not-source-evidence",
                        }));
                        // Replace [start, end) with spaces (same code-point count).
                        let mut chars = source_chars.clone();
                        for ch in &mut chars[start..end] {
                            *ch = ' ';
                        }
                        chars
                    } else {
                        source_chars.clone()
                    }
                } else {
                    source_chars.clone()
                }
            } else {
                source_chars.clone()
            }
        } else {
            source_chars.clone()
        };

        // Step 3: Project the enrichment trailer; `excluded_source_spans` is attached afterwards.
        let (projected_trailer, mut projection) =
            project_intent_trailer(&projection_chars, trailer);
        projection.insert(
            "excluded_source_spans".into(),
            Value::Array(excluded_projection_spans),
        );

        // Step 4: Run intent-span selection; the projected trailer's UTF-8 length reduces the core budget.
        let applied_trailer_bytes = projected_trailer.len(); // UTF-8 bytes (str::len())
        let selection_result = intent_span_selection_with_budget(
            source, applied_trailer_bytes, peer_dialogue, bounded);

        // Step 5: Add trailer_projection to selection_details.
        // Mirrors Python: details["trailer_projection"] = projection
        let mut selection_details_map = selection_result.selection_details;
        let peer_mode = selection_details_map.get("mode")
            .and_then(Value::as_str) == Some("peer-dialogue");
        if peer_dialogue {
            selection_details_map.insert(
                "rendering".into(),
                json!(if peer_mode { "inline-attributed-prose" }
                      else { "source-exact" }),
            );
        }
        selection_details_map.insert(
            "trailer_projection".into(),
            Value::Object(projection),
        );
        let selection_details_value = Value::Object(selection_details_map);

        // Step 6: _combine.
        // Mirrors Python: combined = _combine(intent_text, intent_trailer)
        let rendered_core = if peer_dialogue && peer_mode {
            render_peer_attributed_prose(&selection_result.compact_core)
        } else {
            selection_result.compact_core
        };
        let combined = combine(&rendered_core, &projected_trailer);

        // Step 7: Metrics.
        // Mirrors Python: metrics dict inside candidate_rows().
        let original_bytes = source.len() as u64; // str::len() = UTF-8 bytes
        let core_bytes = rendered_core.len() as u64;
        let trailer_bytes = trailer.len() as u64;
        let applied_trailer_bytes_u64 = projected_trailer.len() as u64;
        let distilled_bytes = combined.len() as u64;
        let compression_ratio_ppm: u64 = if original_bytes > 0 {
            distilled_bytes * 1_000_000 / original_bytes
        } else {
            0
        };
        let metrics_value = json!({
            "original_bytes":        original_bytes,
            "original_tokens_est":   estimate_tokens(source),
            "core_bytes":            core_bytes,
            "trailer_bytes":         trailer_bytes,
            "applied_trailer_bytes": applied_trailer_bytes_u64,
            "distilled_bytes":       distilled_bytes,
            "distilled_tokens_est":  estimate_tokens(&combined),
            "compression_ratio_ppm": compression_ratio_ppm,
        });

        // Step 8: Source SHA-256.
        // Mirrors Python: digest = source_digest(record.content)
        let sha256 = source_digest(source);

        // Step 9: Converter identity fields.
        // Mirrors Python:
        //   candidate_ruleset = "intent-span-v23.2-attributed-prose"  # v23.2 attributed intent-span
        //   converter_id = f"{candidate}@{candidate_ruleset}"
        let converter_id = converter.id();
        let ruleset_version = converter.ruleset_version();

        // Step 10: Assemble DistilledRepresentation.
        DistilledRepresentation {
            schema_version:             converter.schema_version(),
            converter_version:          converter.converter_version().to_string(),
            ruleset_version:            ruleset_version.to_string(),
            converter_id:               converter_id.to_string(),
            source_sha256:              sha256,
            shape:                      shape_value,
            span_offset_unit:           "unicode-code-point".to_string(),
            span_utf8_offset_unit:      "byte".to_string(),
            selected_source_spans:      Value::Array(selection_result.selected_source_spans),
            compact_core:               rendered_core,
            applied_enrichment_trailer: projected_trailer,
            ai_text:                    combined.clone(),
            mining_body:                combined,
            metrics:                    metrics_value,
            selection_details:          selection_details_value,
        }
    }
}
