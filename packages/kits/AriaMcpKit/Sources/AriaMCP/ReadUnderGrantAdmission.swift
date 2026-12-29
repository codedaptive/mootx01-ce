import Foundation

/// What a read under a live sensitivity grant may serve, once every
/// restricted or secret candidate's audit write has run.
struct ReadUnderGrantAdmission: Sendable, Equatable {
    /// The candidates to serve, in input order: every normal and elevated
    /// candidate, and each restricted or secret one whose audit write returned.
    let admitted: [ReadUnderGrantCandidate]
    /// The ids whose audit write threw, in the order they were audited. Each
    /// is left out of `admitted` exactly as if the grant had not lifted it.
    let failedIDs: [String]
    /// One `ReadUnderGrantAudit.diagnosticLine` per entry in `failedIDs`,
    /// then one rerun-failed line when a rerun threw.
    let lines: [String]

    /// The restricted and secret ids in `admitted`: the ones whose audit passed.
    var passedRestrictedIDs: Set<String> {
        Set(admitted.filter(\.needsAudit).map(\.id))
    }
}
