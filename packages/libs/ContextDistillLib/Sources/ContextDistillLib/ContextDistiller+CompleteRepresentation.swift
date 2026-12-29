// Complete-form row assembly for ContextDistiller.

import Foundation

extension ContextDistiller {
    /// Complete-form compaction never selects away source passages. Any error
    /// the reducer throws (for example an invalid reserved representation, such
    /// as a duplicate definition, or a failed reconstruction check) returns the
    /// record unchanged, flagged ``fallback_unchanged``. The reducer's validation
    /// still runs; this only decides the outcome when it rejects.
    func completeRepresentation(
        _ input: DistillationInput, converter: ContextDistillConverter
    ) -> DistilledRepresentation {
        let source = input.original
        let reduced = try? CompleteContentReducer.distill(source, limits: referenceExpansionLimits)
        let core = reduced?.text ?? source
        let trailer = input.enrichmentTrailer
        let combined = combine(core, trailer: trailer)
        let bytes = source.utf8.count
        return DistilledRepresentation(
            schemaVersion: converter.schemaVersion,
            converterVersion: converter.converterVersion,
            rulesetVersion: "complete-form-visible-v6",
            converterID: converter.id, sourceSHA256: sourceDigest(source),
            shape: ContextShape.classify(source).asDict(),
            spanOffsetUnit: "unicode-code-point", spanUTF8OffsetUnit: "byte",
            selectedSourceSpans: source.isEmpty ? [] : [[
                "start": 0, "end": source.unicodeScalars.count,
                "start_utf8_byte": 0, "end_utf8_byte": bytes,
                "kind": "complete-source"
            ]],
            compactCore: core, appliedEnrichmentTrailer: trailer,
            aiText: combined, miningBody: combined,
            metrics: ["original_bytes": bytes, "original_tokens_est": estimateTokens(source),
                      "core_bytes": core.utf8.count, "trailer_bytes": trailer.utf8.count,
                      "applied_trailer_bytes": trailer.utf8.count,
                      "distilled_bytes": combined.utf8.count,
                      "distilled_tokens_est": estimateTokens(combined),
                      "compression_ratio_ppm": bytes == 0 ? 0 : combined.utf8.count * 1_000_000 / bytes],
            selectionDetails: ["mode": "complete-form", "complete": true,
                               "rendering": "complete-form-visible-v6",
                               "count_unit": "tokens_estimate", "model_assistance": false,
                               "fallback_unchanged": reduced == nil])
    }
}
