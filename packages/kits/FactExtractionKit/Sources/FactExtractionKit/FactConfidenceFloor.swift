import Foundation

/// The estate-wide confidence floor (contract 2.0.0 C17). The user sets it
/// from the moot command line; a candidate whose confidence is below it is
/// not stored and is never shown for review. The floor is applied when a
/// source's facts are staged, so raising it later never deletes a stored
/// fact. The default is 0, which keeps every candidate.
/// Rust twin: `fact_extraction_kit::fact_confidence_floor`.
public enum FactConfidenceFloor {
    /// The floor an estate holds before the user sets one.
    public static let defaultValue: Double = 0
    /// The reason suffix of a candidate the floor dropped. A template
    /// candidate is reported as `<template>:below_floor`; an untyped
    /// candidate, which has no template, as `below_floor`.
    public static let reason = "below_floor"

    /// `value` when it is a usable floor: finite and in [0, 1], both ends
    /// included. A floor of 1 keeps only candidates of confidence exactly 1.
    ///
    /// - Throws: `FactExtractionError.invalidRequest` for anything else.
    public static func validated(_ value: Double) throws -> Double {
        guard value.isFinite, (0...1).contains(value) else {
            throw FactExtractionError.invalidRequest("confidence floor must be a number in [0, 1]")
        }
        return value
    }

    /// `result` without its candidates whose confidence is below `floor`.
    /// Each dropped canonical candidate appends `<template>:below_floor` (its
    /// payload's template, else its shape id) to the rejected reasons, in
    /// candidate order. A result whose every candidate was dropped becomes
    /// `.rejected`; a partial or other outcome is kept. A candidate at the
    /// floor is kept. A candidate the Jev judge decided (`judgeSource ==
    /// .jev`) already passed its group's cut and is kept whatever the floor.
    /// The response's candidates parallel the canonical ones and are kept or
    /// dropped with them.
    public static func apply(_ floor: Double, to result: ShapedFactResult) -> ShapedFactResult {
        let keep = result.canonicalCandidates.map { $0.judgeSource == .jev || $0.candidate.confidence >= floor }
        guard keep.contains(false) else { return result }
        let kept = zip(result.canonicalCandidates, keep).filter(\.1).map(\.0)
        let dropped = zip(result.canonicalCandidates, keep).filter { !$0.1 }.map {
            ($0.0.canonicalValue.templatePayload?.template ?? $0.0.canonicalValue.shapeID) + ":" + reason
        }
        // A shaped result's response lists the same candidates in the same order;
        // should a producer ever list them otherwise, the response keeps its own
        // confidence rule.
        let responseCandidates = result.response.candidates.count == keep.count
            ? zip(result.response.candidates, keep).filter(\.1).map(\.0)
            : result.response.candidates.filter { $0.confidence >= floor }
        let response = FactExtractionResponse(
            sourceDigest: result.response.sourceDigest, providerID: result.response.providerID,
            modelID: result.response.modelID, modelVersion: result.response.modelVersion,
            schemaVersion: result.response.schemaVersion,
            candidates: responseCandidates)
        let outcome: ShapedFactOutcome = kept.isEmpty && result.outcome == .completeWithResults ? .rejected : result.outcome
        return ShapedFactResult(response: response, canonicalCandidates: kept, coverage: result.coverage,
                                rejectedReasons: result.rejectedReasons + dropped, outcome: outcome,
                                stopReason: result.stopReason)
    }

    /// `response` without its candidates whose confidence is below `floor`,
    /// with one `below_floor` reason per dropped candidate.
    public static func apply(_ floor: Double, to response: FactExtractionResponse) -> (response: FactExtractionResponse, rejected: [String]) {
        let kept = response.candidates.filter { $0.confidence >= floor }
        return (FactExtractionResponse(sourceDigest: response.sourceDigest, providerID: response.providerID,
                                       modelID: response.modelID, modelVersion: response.modelVersion,
                                       schemaVersion: response.schemaVersion, candidates: kept),
                Array(repeating: reason, count: response.candidates.count - kept.count))
    }
}
