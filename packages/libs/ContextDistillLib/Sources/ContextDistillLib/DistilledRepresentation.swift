// The full output row of one converter candidate.

import Foundation

// MARK: - DistilledRepresentation

/// Full output row produced by either converter candidate for one estate record.
///
/// Field names use snake_case matching the oracle JSONL keys exactly so that
/// canonical-JSON comparison against oracle rows is field-by-field exact.
///
/// ``@unchecked Sendable`` covers the dynamically typed collection fields;
/// their contents must be safe to share across concurrency domains.
/// ``Equatable`` compares optional sorted-key JSON serializations of the fields;
/// two serialization failures therefore compare equal.
///
/// Represents either the intent-span or complete-form candidate.
public struct DistilledRepresentation: @unchecked Sendable, Equatable {

    // MARK: Identity fields

    /// Schema version integer. Mirrors ``schema_version: 1``.
    public let schemaVersion: Int

    /// Converter ruleset label. Mirrors ``converter_version``.
    public let converterVersion: String

    /// Ruleset version string for this candidate. Mirrors ``ruleset_version``:
    /// the converter's ruleset, ``complete-form-visible-v6`` for the complete
    /// form or ``intent-span-v23.2-attributed-prose`` for the attributed intent span.
    public let rulesetVersion: String

    /// Fully-qualified converter identifier.
    /// Mirrors ``converter_id: f"{candidate}@{candidate_ruleset}"``.
    public let converterID: String

    /// SHA-256 hex digest of the original source text encoded as UTF-8.
    /// Mirrors ``source_sha256: source_digest(record.content)``.
    public let sourceSHA256: String

    // MARK: Content fields

    /// Structural shape classification for the source text.
    /// Mirrors ``shape: decision.as_dict()``.
    public let shape: [String: Any]

    /// Offset unit label for selected_source_spans start/end fields.
    /// Always "unicode-code-point". Mirrors ``span_offset_unit``.
    public let spanOffsetUnit: String

    /// Offset unit label for start_utf8_byte/end_utf8_byte fields.
    /// Always "byte". Mirrors ``span_utf8_offset_unit``.
    public let spanUTF8OffsetUnit: String

    /// Intent-span atom metadata in source order, including code-point and byte offsets;
    /// the selection-budget fallback instead reports a complete-source span.
    /// Complete form reports one complete-source span with start, end, start_utf8_byte,
    /// end_utf8_byte and kind, or no spans for an empty source.
    public let selectedSourceSpans: [[String: Any]]

    /// Core text before the trailer: selected and possibly rendered intent-span text,
    /// or complete-form reducer text (the original source on reducer fallback).
    public let compactCore: String

    /// Trailer actually applied: projected for intent-span, unprojected for complete form.
    public let appliedEnrichmentTrailer: String

    /// Core and applied trailer combined with a space when both are nonempty.
    public let aiText: String

    /// Same combined text as ai_text.
    public let miningBody: String

    // MARK: Metrics

    /// Eight integer metrics for size and compression accounting.
    /// Keys: original_bytes, original_tokens_est, core_bytes, trailer_bytes,
    ///       applied_trailer_bytes, distilled_bytes, distilled_tokens_est,
    ///       compression_ratio_ppm.
    /// Mirrors ``metrics`` dict in candidate_rows().
    public let metrics: [String: Any]

    // MARK: Selection details

    /// Candidate-specific metadata: intent-span selection and trailer projection,
    /// or complete-form mode, rendering and fallback details.
    public let selectionDetails: [String: Any]

    // MARK: - asDict

    /// Produces the [String: Any] representation with exact oracle key names.
    ///
    /// The result can be passed to JSONSerialization for canonical-JSON comparison
    /// against oracle rows.
    public func asDict() -> [String: Any] {
        [
            "schema_version": schemaVersion,
            "converter_version": converterVersion,
            "ruleset_version": rulesetVersion,
            "converter_id": converterID,
            "source_sha256": sourceSHA256,
            "shape": shape,
            "span_offset_unit": spanOffsetUnit,
            "span_utf8_offset_unit": spanUTF8OffsetUnit,
            "selected_source_spans": selectedSourceSpans,
            "compact_core": compactCore,
            "applied_enrichment_trailer": appliedEnrichmentTrailer,
            "ai_text": aiText,
            "mining_body": miningBody,
            "metrics": metrics,
            "selection_details": selectionDetails,
        ]
    }

    // MARK: - Equatable

    /// Compares optional sorted-key JSON serializations, including nested fields.
    public static func == (lhs: DistilledRepresentation, rhs: DistilledRepresentation) -> Bool {
        let lData = try? JSONSerialization.data(
            withJSONObject: lhs.asDict(), options: [.sortedKeys])
        let rData = try? JSONSerialization.data(
            withJSONObject: rhs.asDict(), options: [.sortedKeys])
        return lData == rData
    }
}
