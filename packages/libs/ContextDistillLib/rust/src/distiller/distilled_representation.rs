//! `DistilledRepresentation`: the full output row for one estate record.

use serde::Serialize;
use serde_json::Value;

/// Full output row produced by either converter candidate for one estate record.
///
/// Field names use snake_case with `serde(rename)` so that JSON serialisation
/// uses the exact oracle key names.
#[derive(Debug, Serialize)]
pub struct DistilledRepresentation {
    // --- Identity fields ---

    /// Schema version.  Mirrors `"schema_version": 1`.
    #[serde(rename = "schema_version")]
    pub schema_version: u32,

    /// Converter ruleset label.  Mirrors `"converter_version": "distill-plus-v1"`.
    #[serde(rename = "converter_version")]
    pub converter_version: String,

    /// Ruleset version.  Mirrors `"ruleset_version"`: the converter's ruleset,
    /// `"complete-form-visible-v6"` or `"intent-span-v23.2-attributed-prose"`.
    #[serde(rename = "ruleset_version")]
    pub ruleset_version: String,

    /// Fully-qualified converter identifier.
    /// Mirrors `"converter_id": f"{candidate}@{candidate_ruleset}"`.
    #[serde(rename = "converter_id")]
    pub converter_id: String,

    /// SHA-256 hex digest of the source text.
    /// Mirrors `"source_sha256": source_digest(record.content)`.
    #[serde(rename = "source_sha256")]
    pub source_sha256: String,

    // --- Content fields ---

    /// Structural shape classification.
    /// Mirrors `"shape": decision.as_dict()`.
    pub shape: Value,

    /// Span offset unit label.  Always `"unicode-code-point"`.
    #[serde(rename = "span_offset_unit")]
    pub span_offset_unit: String,

    /// UTF-8 span offset unit label.  Always `"byte"`.
    #[serde(rename = "span_utf8_offset_unit")]
    pub span_utf8_offset_unit: String,

    /// Intent-span atom metadata in source order, including code-point and byte offsets;
    /// the selection-budget fallback instead reports a complete-source span.
    /// Complete form reports one complete-source span with start, end, start_utf8_byte,
    /// end_utf8_byte and kind, or no spans for an empty source.
    #[serde(rename = "selected_source_spans")]
    pub selected_source_spans: Value,

    /// Core text before the trailer: selected and possibly rendered intent-span text,
    /// or complete-form reducer text (the original source on reducer fallback).
    #[serde(rename = "compact_core")]
    pub compact_core: String,

    /// Trailer actually applied: projected for intent-span, unprojected for complete form.
    #[serde(rename = "applied_enrichment_trailer")]
    pub applied_enrichment_trailer: String,

    /// Core and applied trailer combined with a space when both are nonempty.
    #[serde(rename = "ai_text")]
    pub ai_text: String,

    /// Same combined text as ai_text.
    #[serde(rename = "mining_body")]
    pub mining_body: String,

    // --- Metrics ---

    /// Size and compression metrics dict.
    /// Mirrors `"metrics"` in `candidate_rows()`.
    pub metrics: Value,

    // --- Selection details ---

    /// Candidate-specific metadata: intent-span selection and trailer projection,
    /// or complete-form mode, rendering and fallback details.
    #[serde(rename = "selection_details")]
    pub selection_details: Value,
}
