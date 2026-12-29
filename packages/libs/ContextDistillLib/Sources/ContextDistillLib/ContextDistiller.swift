// ContextDistiller.swift
// Full-row assembly for the intent-span candidate.
//
// Ports the intent-span branch of candidate_rows() from distill_plus_converter.py,
// plus the _combine() helper (combine.swift) and the DistilledRepresentation output type
// (DistilledRepresentation.swift).
//
// Public entry points:
//   DistilledRepresentation — Encodable output value (exact oracle key names)
//   ContextDistiller.distill(_:converter:boundedSelection:) — assembles the full output row
//   combine(_:trailer:) — mirrors Python's _combine(core, trailer)
//
// Design rules:
//   - Pattern matching is hand-written in the scanner files (finditer.swift and its
//     *REFinditer.swift scanners); this file does none.
//   - Index unit: unicodeScalars (code points).
//   - Integer division: Swift `/` matches Python `//` (floor division) on these non-negative values.
//   - No Date(), no randomness. Pure functions.

import Foundation

// MARK: - ContextDistiller

/// Assembles the full intent-span output row for one estate record.
///
/// Mirrors the intent-span branch of ``candidate_rows()`` in distill_plus_converter.py.
/// All computation is deterministic from source and supplied limits: no wall-clock reads, randomness, or I/O.
///
/// ``Sendable`` because the struct has no mutable state.
public struct ContextDistiller: Sendable {

    let referenceExpansionLimits: ReferenceExpansionLimits

    /// Creates a distiller with caller-supplied bounds for complete-form reference expansion.
    public init(referenceExpansionLimits: ReferenceExpansionLimits) {
        self.referenceExpansionLimits = referenceExpansionLimits
    }

    /// Distils one estate record into the full intent-span representation.
    ///
    /// - Parameters:
    ///   - input: Source text and raw enrichment trailer (split before this call).
    ///   - converter: The converter variant to apply. Pass
    ///     ``ContextDistillConverter/completeFormV6`` for complete compaction,
    ///     or ``ContextDistillConverter/intentSpanV23Attributed`` for
    ///     the v23.2 attributed peer-dialogue converter.
    /// - Returns: A ``DistilledRepresentation`` whose fields match the oracle
    ///   JSONL schema for the chosen converter.
    ///
    /// Mirrors the oracle's intent_span() and _combine() in distill_plus_converter.py.
    /// `boundedSelection` enables recall's structural-complexity gate.
    /// More than 1,500 atoms preserves the complete source; admitted text uses
    /// the unchanged whole-document recipe without byte or work cutoffs.
    /// Offline callers keep the oracle recipe by leaving this false.
    public func distill(
        _ input: DistillationInput,
        converter: ContextDistillConverter,
        boundedSelection: Bool = false
    ) -> DistilledRepresentation {
        let source = input.original
        let trailer = input.enrichmentTrailer
        if converter == .completeFormV6 {
            return completeRepresentation(input, converter: converter)
        }

        // --- Shape classification (oracle: classify_record) ---
        let shape = ContextShape.classify(source)

        // --- Intent-span selection (oracle: intent_span) ---
        let useAttributedPeerDialogue = converter == .intentSpanV23Attributed
        let spanResult = intentSpan(
            source,
            trailer: trailer,
            peerDialogue: useAttributedPeerDialogue,
            bounded: boundedSelection
        )
        var intentText    = spanResult.core
        let intentSpans   = spanResult.selectedSpans
        var intentDetails = spanResult.selectionDetails
        let intentTrailer = spanResult.projectedTrailer

        if useAttributedPeerDialogue {
            if intentDetails["mode"] as? String == "peer-dialogue" {
                intentText = renderPeerAttributedProse(intentText)
                intentDetails["rendering"] = "inline-attributed-prose"
            } else {
                intentDetails["rendering"] = "source-exact"
            }
        }

        // --- _combine ---
        let combined = combine(intentText, trailer: intentTrailer)

        // --- metrics (oracle: candidate_rows) ---
        // trailer_bytes is the raw input trailer; applied_trailer_bytes is the projected trailer.
        let originalBytes       = source.utf8.count
        let coreBytes           = intentText.utf8.count
        let trailerBytes        = trailer.utf8.count
        let appliedTrailerBytes = intentTrailer.utf8.count
        let distilledBytes      = combined.utf8.count
        // compression_ratio_ppm: combined_bytes * 1_000_000 // original_bytes (Python //), 0 when original_bytes is 0.
        let compressionRatioPPM = originalBytes > 0
            ? distilledBytes * 1_000_000 / originalBytes
            : 0

        let metrics: [String: Any] = [
            "original_bytes":        originalBytes,
            "original_tokens_est":   estimateTokens(source),
            "core_bytes":            coreBytes,
            "trailer_bytes":         trailerBytes,
            "applied_trailer_bytes": appliedTrailerBytes,
            "distilled_bytes":       distilledBytes,
            "distilled_tokens_est":  estimateTokens(combined),
            "compression_ratio_ppm": compressionRatioPPM,
        ]

        // --- source_sha256 (oracle: source_digest) ---
        let digest = sourceDigest(source)

        // --- converter identity fields ---
        // converter_id is "<candidate>@<ruleset>"; rulesetVersion is the part after "@".
        let parts = converter.id.split(separator: "@", maxSplits: 1)
        let candidateRuleset = parts.count == 2 ? String(parts[1]) : converter.id

        return DistilledRepresentation(
            schemaVersion:             converter.schemaVersion,
            converterVersion:          converter.converterVersion,
            rulesetVersion:            candidateRuleset,
            converterID:               converter.id,
            sourceSHA256:              digest,
            shape:                     shape.asDict(),
            spanOffsetUnit:            "unicode-code-point",
            spanUTF8OffsetUnit:        "byte",
            selectedSourceSpans:       intentSpans,
            compactCore:               intentText,
            appliedEnrichmentTrailer:  intentTrailer,
            aiText:                    combined,
            miningBody:                combined,
            metrics:                   metrics,
            selectionDetails:          intentDetails
        )
    }
}
